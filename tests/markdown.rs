//! Tests for markdown block and frontmatter extraction.

mod common;

use common::constant::MARKDOWN_SAMPLE;
use pudu::markdown::{BlockKind, normalize_text, parse_blocks, parse_frontmatter};

#[test]
fn skips_frontmatter_and_headings_and_keeps_lines() {
    let blocks = parse_blocks(MARKDOWN_SAMPLE);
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
    let blocks = parse_blocks(MARKDOWN_SAMPLE);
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
    let frontmatter = parse_frontmatter(MARKDOWN_SAMPLE).expect("frontmatter");
    assert_eq!(frontmatter.name.as_deref(), Some("Sample"));
    assert_eq!(frontmatter.description.as_deref(), Some("Sample skill."));
}

#[test]
fn normalizes_case_and_markup() {
    assert_eq!(normalize_text("Don't  use `pudu`!"), "don t use pudu");
}
