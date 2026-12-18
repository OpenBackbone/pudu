//! Extracts comparable text blocks and frontmatter from markdown files.

use crate::constant::{ELLIPSIS, EXCERPT_MAX_CHARS, FRONTMATTER_DELIMITER, SPACE};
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
    /// Heading titles from the document root to the block's enclosing section;
    /// empty when the block is before any heading.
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
        NodeValue::Code(code) => out.push_str(&code.literal),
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
            headings: Vec::new(),
        });
    }
    blocks
}

/// Splits block text into sentences at terminal punctuation.
pub fn split_sentences(_text: &str) -> Vec<String> {
    todo!()
}
