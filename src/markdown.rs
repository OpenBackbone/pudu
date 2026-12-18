//! Extracts comparable text blocks and frontmatter from markdown files.

use crate::constant::{
    BACKTICK, DOT, ELLIPSIS, EXCERPT_MAX_CHARS, FRONTMATTER_DELIMITER, NON_TERMINAL_ABBREVIATIONS,
    SENTENCE_TERMINATORS, SPACE,
};
use comrak::nodes::{AstNode, NodeValue};
use comrak::{Arena, Options, parse_document};
use serde::Deserialize;

/// The kind of a markdown block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockKind {
    /// A paragraph, including paragraphs inside list items and quotes.
    Paragraph,
    /// One row of a GFM table.
    TableRow,
    /// A fenced or indented code block; exact-match checks only.
    Code,
}

/// A comparable block of text with its source line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// One-based line of the block start in the original file.
    pub line: usize,
    /// Kind of block.
    pub kind: BlockKind,
    /// Text with markup removed and whitespace collapsed, keeping backticks
    /// around inline code.
    pub text: String,
    /// Normalised text used for matching, hashing and embedding.
    pub normalized: String,
    /// Number of whitespace-separated words in the normalised text.
    pub word_count: usize,
    /// Normalised heading titles from the document root to the block's enclosing
    /// section; empty when the block is before any heading.
    pub headings: Vec<String>,
}

/// Frontmatter fields of a `SKILL.md` that pudu reads.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SkillFrontmatter {
    /// Short title of the skill.
    pub name: Option<String>,
    /// Description of when to load the skill.
    pub description: Option<String>,
}

fn find_frontmatter_end(source: &str) -> Option<usize> {
    let mut lines = source.split_inclusive('\n');
    let first = lines.next()?;
    if first.trim() != FRONTMATTER_DELIMITER {
        return None;
    }
    let mut offset = first.len();
    for line in lines {
        offset += line.len();
        if line.trim() == FRONTMATTER_DELIMITER {
            return Some(offset);
        }
    }
    None
}

/// Blanks out a leading frontmatter block while keeping every line number.
pub fn mask_frontmatter(source: &str) -> String {
    let Some(end) = find_frontmatter_end(source) else {
        return source.to_string();
    };
    let mut bytes = source.as_bytes().to_vec();
    for byte in &mut bytes[..end] {
        if !matches!(*byte, b'\n' | b'\r') {
            *byte = b' ';
        }
    }
    String::from_utf8(bytes).unwrap_or_else(|_| source.to_string())
}

/// Parses the YAML frontmatter of a `SKILL.md`, if present and valid.
pub fn parse_frontmatter(source: &str) -> Option<SkillFrontmatter> {
    let mut lines = source.lines();
    if lines.next()?.trim() != FRONTMATTER_DELIMITER {
        return None;
    }
    let mut yaml = String::new();
    for line in lines {
        if line.trim() == FRONTMATTER_DELIMITER {
            return serde_saphyr::from_str::<SkillFrontmatter>(&yaml).ok();
        }
        yaml.push_str(line);
        yaml.push('\n');
    }
    None
}

/// Collapses whitespace runs into single spaces.
pub fn collapse_whitespace(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(SPACE)
}

/// Lowercases and reduces text to alphanumeric words separated by single spaces.
pub fn normalize_text(text: &str) -> String {
    let mut normalized = String::with_capacity(text.len());
    let mut pending_space = false;
    for character in text.chars().flat_map(char::to_lowercase) {
        if character.is_alphanumeric() {
            if pending_space && !normalized.is_empty() {
                normalized.push_str(SPACE);
            }
            pending_space = false;
            normalized.push(character);
        } else {
            pending_space = true;
        }
    }
    normalized
}

/// Shortens text to the configured excerpt length.
pub fn build_excerpt(text: &str) -> String {
    let collapsed = collapse_whitespace(text);
    if collapsed.chars().count() <= EXCERPT_MAX_CHARS {
        return collapsed;
    }
    let mut short: String = collapsed.chars().take(EXCERPT_MAX_CHARS).collect();
    short.push_str(ELLIPSIS);
    short
}

fn append_text<'a>(node: &'a AstNode<'a>, out: &mut String) {
    match &node.data().value {
        NodeValue::Text(text) => out.push_str(text),
        NodeValue::Code(code) => {
            out.push_str(BACKTICK);
            out.push_str(&code.literal);
            out.push_str(BACKTICK);
        }
        NodeValue::SoftBreak | NodeValue::LineBreak => out.push_str(SPACE),
        _ => {
            for child in node.children() {
                append_text(child, out);
            }
        }
    }
}

fn collect_text<'a>(node: &'a AstNode<'a>) -> String {
    let mut out = String::new();
    let is_table_row = matches!(node.data().value, NodeValue::TableRow(_));
    for child in node.children() {
        if is_table_row && !out.is_empty() {
            out.push_str(SPACE);
        }
        append_text(child, &mut out);
    }
    out
}

fn append_block(
    kind: BlockKind,
    text: String,
    line: usize,
    headings: &[(u8, String)],
    blocks: &mut Vec<Block>,
) {
    let normalized = normalize_text(&text);
    if normalized.is_empty() {
        return;
    }
    blocks.push(Block {
        line,
        kind,
        text: collapse_whitespace(&text),
        word_count: normalized.split_whitespace().count(),
        headings: headings.iter().map(|(_, title)| title.clone()).collect(),
        normalized,
    });
}

fn walk_blocks<'a>(
    node: &'a AstNode<'a>,
    headings: &mut Vec<(u8, String)>,
    blocks: &mut Vec<Block>,
) {
    for child in node.children() {
        let data = child.data();
        match &data.value {
            NodeValue::Heading(heading) => {
                let title = normalize_text(&collect_text(child));
                headings.retain(|(level, _)| *level < heading.level);
                if !title.is_empty() {
                    headings.push((heading.level, title));
                }
            }
            NodeValue::Paragraph => append_block(
                BlockKind::Paragraph,
                collect_text(child),
                data.sourcepos.start.line,
                headings,
                blocks,
            ),
            NodeValue::TableRow(_) => append_block(
                BlockKind::TableRow,
                collect_text(child),
                data.sourcepos.start.line,
                headings,
                blocks,
            ),
            NodeValue::CodeBlock(code) => append_block(
                BlockKind::Code,
                code.literal.clone(),
                data.sourcepos.start.line,
                headings,
                blocks,
            ),
            _ => {
                let mut child_headings = headings.clone();
                walk_blocks(child, &mut child_headings, blocks);
            }
        }
    }
}

/// Parses markdown into blocks with source lines. Headings are skipped.
pub fn parse_blocks(source: &str) -> Vec<Block> {
    let masked = mask_frontmatter(source);
    let arena = Arena::new();
    let mut options = Options::default();
    options.extension.table = true;
    options.extension.tasklist = true;
    options.extension.strikethrough = true;
    let root = parse_document(&arena, &masked, &options);

    let mut blocks = Vec::new();
    let mut headings = Vec::new();
    walk_blocks(root, &mut headings, &mut blocks);
    blocks
}

fn is_sentence_boundary(text: &str, terminator_index: usize, terminator: char) -> bool {
    let rest = &text[terminator_index + terminator.len_utf8()..];
    if !rest.starts_with(char::is_whitespace) {
        return false;
    }
    let Some(next) = rest.trim_start().chars().next() else {
        return false;
    };
    next.is_uppercase() || next.is_ascii_digit() || BACKTICK.starts_with(next)
}

fn is_dotted_initialism(token: &str) -> bool {
    let mut characters = token.chars();
    let mut has_initial = false;
    while let Some(letter) = characters.next() {
        if !letter.is_ascii_alphabetic() {
            return false;
        }
        if characters.next() != Some(DOT) {
            return false;
        }
        has_initial = true;
    }
    has_initial
}

fn trim_abbreviation_candidate(token: &str) -> &str {
    token.trim_start_matches(|character: char| !character.is_ascii_alphabetic() && character != DOT)
}

fn is_single_letter_initialism(token: &str) -> bool {
    let mut characters = token.chars();
    matches!(characters.next(), Some(letter) if letter.is_ascii_alphabetic())
        && characters.next() == Some(DOT)
        && characters.next().is_none()
}

fn starts_sentence_or_follows_dotted_initial(sentence_fragment: &str) -> bool {
    let mut tokens = sentence_fragment.split_whitespace().rev().skip(1);
    let Some(previous) = tokens.next() else {
        return true;
    };
    is_dotted_initialism(trim_abbreviation_candidate(previous))
}

fn ends_with_abbreviation(text: &str, sentence_start: usize, terminator_index: usize) -> bool {
    let prefix = &text[..=terminator_index];
    let token = prefix.split_whitespace().next_back().unwrap_or(prefix);
    let candidate = trim_abbreviation_candidate(token);
    if NON_TERMINAL_ABBREVIATIONS
        .iter()
        .any(|abbreviation| candidate.eq_ignore_ascii_case(abbreviation))
    {
        return true;
    }
    if !is_dotted_initialism(candidate) {
        return false;
    }
    if !is_single_letter_initialism(candidate) {
        return true;
    }
    starts_sentence_or_follows_dotted_initial(&text[sentence_start..=terminator_index])
}

/// Splits whitespace-collapsed block text into trimmed sentences, keeping
/// abbreviations, dotted initials and internal dots intact.
pub fn split_sentences(text: &str) -> Vec<String> {
    let mut sentences = Vec::new();
    let mut sentence_start = 0;
    for (index, character) in text.char_indices() {
        if character != DOT && !SENTENCE_TERMINATORS.contains(&character) {
            continue;
        }
        if !is_sentence_boundary(text, index, character) {
            continue;
        }
        if character == DOT && ends_with_abbreviation(text, sentence_start, index) {
            continue;
        }
        let sentence = text[sentence_start..=index].trim();
        if !sentence.is_empty() {
            sentences.push(sentence.to_string());
        }
        sentence_start = index + character.len_utf8();
    }
    let remainder = text[sentence_start..].trim();
    if !remainder.is_empty() {
        sentences.push(remainder.to_string());
    }
    sentences
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heading_breadcrumbs_follow_nesting_and_pop_levels() {
        let blocks = parse_blocks(
            "Intro text.\n\n# Top\n\n## A\n\n### B\n\nNested text.\n\n## C\n\nFinal text.\n",
        );
        let intro = blocks
            .iter()
            .find(|block| block.normalized == "intro text")
            .expect("preamble block");
        assert!(intro.headings.is_empty());
        let nested = blocks
            .iter()
            .find(|block| block.normalized == "nested text")
            .expect("nested block");
        assert_eq!(nested.headings, ["top", "a", "b"]);
        let final_block = blocks
            .iter()
            .find(|block| block.normalized == "final text")
            .expect("popped block");
        assert_eq!(final_block.headings, ["top", "c"]);
        assert!(blocks.iter().all(|block| block.normalized != "top"));
    }

    #[test]
    fn list_item_paragraphs_inherit_the_section_heading() {
        let blocks = parse_blocks("## Guide\n\n- Item one text.\n");
        let item = blocks
            .iter()
            .find(|block| block.normalized == "item one text")
            .expect("list item block");
        assert_eq!(item.headings, ["guide"]);
    }

    #[test]
    fn table_rows_and_code_blocks_inherit_the_section_heading() {
        let blocks = parse_blocks(
            "## Data\n\n| cell one | cell two |\n| --- | --- |\n| cell three | cell four |\n\n### Code\n\n```\ncode block line\n```\n",
        );
        let header = blocks
            .iter()
            .find(|block| block.normalized == "cell one cell two")
            .expect("header row");
        assert_eq!(header.headings, ["data"]);
        let row = blocks
            .iter()
            .find(|block| block.normalized == "cell three cell four")
            .expect("body row");
        assert_eq!(row.headings, ["data"]);
        let code = blocks
            .iter()
            .find(|block| block.kind == BlockKind::Code)
            .expect("code block");
        assert_eq!(code.headings, ["data", "code"]);
    }

    #[test]
    fn blockquote_heading_does_not_leak_to_following_blocks() {
        let blocks = parse_blocks("# Top\n\n> ## Quoted\n>\n> Quote text.\n\nOutside text.\n");
        let quote = blocks
            .iter()
            .find(|block| block.normalized == "quote text")
            .expect("quote block");
        assert_eq!(quote.headings, ["top", "quoted"]);
        let outside = blocks
            .iter()
            .find(|block| block.normalized == "outside text")
            .expect("outside block");
        assert_eq!(outside.headings, ["top"]);
    }

    #[test]
    fn splits_two_sentences() {
        assert_eq!(
            split_sentences("First sentence. Second sentence."),
            ["First sentence.", "Second sentence."]
        );
    }

    #[test]
    fn parse_blocks_keeps_inline_code_backticks_and_splits_sentence() {
        let blocks = parse_blocks("Done here now. `cargo fmt` must pass before commit.\n");
        let block = blocks.first().expect("paragraph block");
        assert_eq!(
            block.text,
            "Done here now. `cargo fmt` must pass before commit."
        );
        assert_eq!(
            split_sentences(&block.text),
            ["Done here now.", "`cargo fmt` must pass before commit."]
        );
    }

    #[test]
    fn keeps_abbreviations_and_initials_inside_sentences() {
        assert_eq!(
            split_sentences("Use a tool e.g. This one works."),
            ["Use a tool e.g. This one works."]
        );
        assert_eq!(
            split_sentences("Use the first i.e. This one works."),
            ["Use the first i.e. This one works."]
        );
        assert_eq!(
            split_sentences("J. Smith wrote the U.S. report."),
            ["J. Smith wrote the U.S. report."]
        );
        assert_eq!(
            split_sentences("Ask Dr. Smith about it."),
            ["Ask Dr. Smith about it."]
        );
    }

    #[test]
    fn keeps_chained_initials_but_splits_after_single_letter_words() {
        assert_eq!(
            split_sentences("J. K. Rowling wrote the books."),
            ["J. K. Rowling wrote the books."]
        );
        assert_eq!(
            split_sentences("Use plan B. Then continue."),
            ["Use plan B.", "Then continue."]
        );
    }

    #[test]
    fn splits_after_etc() {
        assert_eq!(
            split_sentences("Collect fixes etc. Look for more."),
            ["Collect fixes etc.", "Look for more."]
        );
    }

    #[test]
    fn keeps_internal_dots_in_file_names_versions_and_paths() {
        assert_eq!(
            split_sentences("Edit pudu.toml. Then run it."),
            ["Edit pudu.toml.", "Then run it."]
        );
        assert_eq!(
            split_sentences("Release v0.2.10. Next release."),
            ["Release v0.2.10.", "Next release."]
        );
        assert_eq!(
            split_sentences("Open https://example.com/src/main.rs now."),
            ["Open https://example.com/src/main.rs now."]
        );
    }

    #[test]
    fn splits_after_question_and_exclamation_marks() {
        assert_eq!(
            split_sentences("Is it ready? Run it now! Go."),
            ["Is it ready?", "Run it now!", "Go."]
        );
        assert_eq!(
            split_sentences("Done. `pudu` works. 2 checks remain."),
            ["Done.", "`pudu` works.", "2 checks remain."]
        );
    }

    #[test]
    fn keeps_short_list_numbers_as_sentences() {
        assert_eq!(split_sentences("6. Do the thing."), ["6.", "Do the thing."]);
    }
}
