//! Tests for markdown block and frontmatter extraction.

use crate::common::constant::{
    MARKDOWN_BLOCKQUOTE, MARKDOWN_HEADING_NESTING, MARKDOWN_INLINE_CODE, MARKDOWN_LIST_ITEM,
    MARKDOWN_SAMPLE, MARKDOWN_TABLE_AND_CODE,
};
use pudu::markdown::{BlockKind, normalize_text, parse_blocks, parse_frontmatter, split_sentences};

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

#[test]
fn heading_breadcrumbs_follow_nesting_and_pop_levels() {
    let blocks = parse_blocks(MARKDOWN_HEADING_NESTING);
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
    let blocks = parse_blocks(MARKDOWN_LIST_ITEM);
    let item = blocks
        .iter()
        .find(|block| block.normalized == "item one text")
        .expect("list item block");
    assert_eq!(item.headings, ["guide"]);
}

#[test]
fn table_rows_and_code_blocks_inherit_the_section_heading() {
    let blocks = parse_blocks(MARKDOWN_TABLE_AND_CODE);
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
    let blocks = parse_blocks(MARKDOWN_BLOCKQUOTE);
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
    let blocks = parse_blocks(MARKDOWN_INLINE_CODE);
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
