//! Extracts comparable text blocks and frontmatter from markdown files.

use crate::constant::{ELLIPSIS, EXCERPT_MAX_CHARS, FRONTMATTER_DELIMITER};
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
    /// Plain text with markup removed and whitespace collapsed.
    pub text: String,
    /// Normalised text used for matching, hashing and embedding.
    pub normalized: String,
    /// Number of whitespace-separated words in the normalised text.
    pub word_count: usize,
}

/// Frontmatter fields of a `SKILL.md` that pudu reads.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SkillFrontmatter {
    /// Short title of the skill.
    pub name: Option<String>,
    /// Description of when to load the skill.
    pub description: Option<String>,
}

fn frontmatter_end_offset(source: &str) -> Option<usize> {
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
    let Some(end) = frontmatter_end_offset(source) else {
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
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Lowercases and reduces text to alphanumeric words separated by single spaces.
pub fn normalize_text(text: &str) -> String {
    let mut normalized = String::with_capacity(text.len());
    let mut pending_space = false;
    for character in text.chars().flat_map(char::to_lowercase) {
        if character.is_alphanumeric() {
            if pending_space && !normalized.is_empty() {
                normalized.push(' ');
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
pub fn excerpt(text: &str) -> String {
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
        NodeValue::Code(code) => out.push_str(&code.literal),
        NodeValue::SoftBreak | NodeValue::LineBreak => out.push(' '),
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
            out.push(' ');
        }
        append_text(child, &mut out);
    }
    out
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
    for node in root.descendants() {
        let data = node.data();
        let (kind, text) = match &data.value {
            NodeValue::Paragraph => (BlockKind::Paragraph, collect_text(node)),
            NodeValue::TableRow(_) => (BlockKind::TableRow, collect_text(node)),
            NodeValue::CodeBlock(code) => (BlockKind::Code, code.literal.clone()),
            _ => continue,
        };
        let normalized = normalize_text(&text);
        if normalized.is_empty() {
            continue;
        }
        blocks.push(Block {
            line: data.sourcepos.start.line,
            kind,
            text: collapse_whitespace(&text),
            word_count: normalized.split_whitespace().count(),
            normalized,
        });
    }
    blocks
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "---\nname: Sample\ndescription: Sample skill.\n---\n# Heading\n\nFirst paragraph line.\n\n- item one text\n- item two text\n\n| a | b |\n| - | - |\n| cell one | cell two |\n\n```\ncode block line\n```\n";

    #[test]
    fn skips_frontmatter_and_headings_and_keeps_lines() {
        let blocks = parse_blocks(SAMPLE);
        assert!(
            blocks
                .iter()
                .all(|block| !block.normalized.contains("heading"))
        );
        let paragraph = blocks
            .iter()
            .find(|block| block.normalized == "first paragraph line")
            .expect("paragraph block");
        assert_eq!(paragraph.line, 7);
        assert_eq!(paragraph.kind, BlockKind::Paragraph);
    }

    #[test]
    fn parses_list_items_tables_and_code_with_lines() {
        let blocks = parse_blocks(SAMPLE);
        let item = blocks
            .iter()
            .find(|block| block.normalized == "item one text")
            .expect("list item block");
        assert_eq!(item.line, 9);
        let cell = blocks
            .iter()
            .find(|block| block.normalized == "cell one cell two")
            .expect("table row block");
        assert_eq!(cell.kind, BlockKind::TableRow);
        assert_eq!(cell.line, 14);
        let code = blocks
            .iter()
            .find(|block| block.kind == BlockKind::Code)
            .expect("code block");
        assert_eq!(code.normalized, "code block line");
        assert_eq!(code.line, 16);
    }

    #[test]
    fn reads_frontmatter_fields() {
        let frontmatter = parse_frontmatter(SAMPLE).expect("frontmatter");
        assert_eq!(frontmatter.name.as_deref(), Some("Sample"));
        assert_eq!(frontmatter.description.as_deref(), Some("Sample skill."));
    }

    #[test]
    fn normalizes_case_and_markup() {
        assert_eq!(normalize_text("Don't  use `pudu`!"), "don t use pudu");
    }
}
