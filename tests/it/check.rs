//! Tests for the lexical and semantic embedding checks through fixtures.

use crate::common::build_config_with_globs;
use crate::common::build_fixture_path;
use crate::common::constant::{
    AGENTS_SOURCE, CARRIER_PREFIX_BLOCK, CHECK_DUPLICATE_SKILL_ID_THREE_PATH,
    CHECK_HYPHENATED_SKILL_ID, CHECK_LONG_TEXT_PATH, CHECK_MULTI_GLOB_PATH,
    CHECK_NEAR_DUPLICATE_CHANGED_WORD_PATH, CHECK_NEAR_DUPLICATE_CROSS_DOCUMENT_SIBLINGS_PATH,
    CHECK_NEAR_DUPLICATE_EQUAL_PATH, CHECK_NEAR_DUPLICATE_SHORT_PATH,
    CHECK_NEAR_DUPLICATE_SIBLING_PATH, CHECK_PARAGRAPH_COLLECTION_PATH,
    CHECK_REPEATED_SENTENCE_BELOW_MIN_WORDS_PATH, CHECK_REPEATED_SENTENCE_CARRIER_PATH,
    CHECK_REPEATED_SENTENCE_EQUAL_PATH, CHECK_REPEATED_SENTENCE_INLINE_CODE_PATH,
    CHECK_REPEATED_SENTENCE_PAIR_PATH, CHECK_SIBLING_HEADINGS_EMPTY_EMPTY_PATH,
    CHECK_SIBLING_HEADINGS_EMPTY_GUIDE_PATH, CHECK_SIBLING_HEADINGS_PARENT_CHILD_PATH,
    CHECK_SIBLING_HEADINGS_SAME_LEAF_PATH, CHECK_SIBLING_HEADINGS_SIBLING_PATH,
    CHECK_SINGLE_WORD_PATH, CHECK_SINGLE_WORD_SKILL_ID, CHECK_SKILL_PHRASE_MENTION_PATH,
    CHECK_SKILL_PHRASE_NON_MENTION_PATH, DOCUMENT_ONE_PATH, DOCUMENT_TWO_PATH,
    DUPLICATE_SKILL_FIRST_PATH, DUPLICATE_SKILL_ID, DUPLICATE_SKILL_SECOND_PATH,
    DUPLICATE_SKILL_THIRD_PATH, INLINE_CODE_SECOND_BLOCK, INLINE_CODE_SENTENCE, LONG_TEXT_BLOCK,
    MULTI_GLOB_FIRST, MULTI_GLOB_SECOND, NEAR_DUPLICATE_BLOCK, NEAR_DUPLICATE_CHANGED_BLOCK,
    PARAGRAPH_CODE_NORMALIZED, PARAGRAPH_SKILL_NORMALIZED, PARAGRAPH_TABLE_ROW_NORMALIZED,
    REPEATED_SENTENCE, REPEATED_SENTENCE_NORMALIZED, REPEATED_SENTENCE_OTHER_BLOCK, SKILL_SOURCE,
    SYMLINK_ESCAPE_DIRECTORY, SYMLINK_EXCLUDED_GLOB, SYMLINK_ROOT_DIRECTORY, SYMLINK_SELF_LINK,
    SYMLINK_SELF_SKILL_DIRECTORY, SYMLINK_SELF_SKILL_PATH, SYMLINK_SELF_TARGET, THIRD_SKILL_GLOB,
};
use crate::common::embedding::FixedEmbedder;
use pudu::check::{Analysis, analyze};
use pudu::config::Config;
use pudu::constant::{
    AGENTS_FILE_NAME, BACKTICK, DEFAULT_NEAR_DUPLICATE_THRESHOLD, FIRST_LINE, NAMES_SKILL_LABEL,
    ROOT_DISPLAY, RULE_AGENTS_RESTATES_SKILL, RULE_DUPLICATE, RULE_DUPLICATE_SKILL_ID,
    RULE_NAMES_OWN_SKILL, RULE_NEAR_DUPLICATE, RULE_REPEATED_IN_FILE, RULE_REPEATED_SENTENCE,
    SKILL_FILE_NAME, SPACE,
};
use pudu::embedding::Embed;
use pudu::markdown::normalize_text;
use pudu::report::{Finding, Severity, build_pair_id};
#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::symlink;

fn analyze_fixture(relative: &str) -> Analysis {
    analyze_fixture_with_config(relative, &Config::default())
}

fn analyze_fixture_with_embedder(relative: &str, embedder: &mut dyn Embed) -> Analysis {
    analyze(
        &build_fixture_path(relative),
        &Config::default(),
        Some(embedder),
    )
    .expect("analyze fixture")
}

fn analyze_fixture_with_config(relative: &str, config: &Config) -> Analysis {
    analyze(&build_fixture_path(relative), config, None).expect("analyze fixture")
}

fn get_findings_for_rule<'a>(findings: &'a [Finding], rule: &str) -> Vec<&'a Finding> {
    findings
        .iter()
        .filter(|finding| finding.rule == rule)
        .collect()
}

fn assert_repeated_sentence_count(relative: &str, expected: usize) {
    let analysis = analyze_fixture(relative);
    assert_eq!(analysis.blocks, 2, "fixture {relative}");
    let findings = get_findings_for_rule(&analysis.findings, RULE_REPEATED_SENTENCE);
    assert_eq!(findings.len(), expected, "fixture {relative}");
}

#[test]
fn hyphenated_skill_id_matches_as_phrase() {
    let mention = analyze_fixture(CHECK_SKILL_PHRASE_MENTION_PATH);
    assert_eq!(mention.blocks, 1);
    let findings = get_findings_for_rule(&mention.findings, RULE_NAMES_OWN_SKILL);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].right_text,
        format!("{NAMES_SKILL_LABEL}{SPACE}{BACKTICK}{CHECK_HYPHENATED_SKILL_ID}{BACKTICK}")
    );

    let non_mention = analyze_fixture(CHECK_SKILL_PHRASE_NON_MENTION_PATH);
    assert_eq!(non_mention.blocks, 1);
    assert!(get_findings_for_rule(&non_mention.findings, RULE_NAMES_OWN_SKILL).is_empty());
}

#[test]
fn single_word_skill_id_needs_the_word_skill() {
    let analysis = analyze_fixture(CHECK_SINGLE_WORD_PATH);
    assert_eq!(analysis.blocks, 3);
    let findings = get_findings_for_rule(&analysis.findings, RULE_NAMES_OWN_SKILL);
    assert_eq!(findings.len(), 2);
    assert_eq!(findings[0].left.line, 3);
    assert_eq!(findings[1].left.line, 5);
    let expected_text =
        format!("{NAMES_SKILL_LABEL}{SPACE}{BACKTICK}{CHECK_SINGLE_WORD_SKILL_ID}{BACKTICK}");
    assert!(
        findings
            .iter()
            .all(|finding| finding.right_text == expected_text)
    );
}

#[test]
fn sibling_headings_share_parent_and_differ_at_leaf() {
    assert_repeated_sentence_count(CHECK_SIBLING_HEADINGS_SIBLING_PATH, 0);
    assert_repeated_sentence_count(CHECK_SIBLING_HEADINGS_SAME_LEAF_PATH, 1);
    assert_repeated_sentence_count(CHECK_SIBLING_HEADINGS_PARENT_CHILD_PATH, 1);
    assert_repeated_sentence_count(CHECK_SIBLING_HEADINGS_EMPTY_EMPTY_PATH, 1);
    assert_repeated_sentence_count(CHECK_SIBLING_HEADINGS_EMPTY_GUIDE_PATH, 1);
}

#[test]
fn repeated_sentence_reports_once_per_unordered_pair() {
    let analysis = analyze_fixture(CHECK_REPEATED_SENTENCE_PAIR_PATH);
    assert_eq!(analysis.blocks, 2);
    let findings = get_findings_for_rule(&analysis.findings, RULE_REPEATED_SENTENCE);
    assert_eq!(findings.len(), 1);
    let finding = findings[0];
    assert_eq!(finding.severity, Severity::Warning);
    assert_eq!(finding.score, None);
    assert_eq!(finding.left.path, DOCUMENT_ONE_PATH);
    assert_eq!(finding.left.line, 3);
    assert_eq!(finding.right.line, 9);
    assert_eq!(finding.left_text, REPEATED_SENTENCE);
    assert_eq!(finding.right_text, REPEATED_SENTENCE_OTHER_BLOCK);
    assert_eq!(
        finding.id,
        build_pair_id(
            REPEATED_SENTENCE_NORMALIZED,
            &normalize_text(REPEATED_SENTENCE_OTHER_BLOCK)
        )
    );
}

#[test]
fn repeated_sentence_ignores_sentences_below_min_words() {
    let analysis = analyze_fixture(CHECK_REPEATED_SENTENCE_BELOW_MIN_WORDS_PATH);
    assert_eq!(analysis.blocks, 2);
    assert!(get_findings_for_rule(&analysis.findings, RULE_REPEATED_SENTENCE).is_empty());
}

#[test]
fn repeated_sentence_reports_sentence_starting_with_inline_code() {
    let analysis = analyze_fixture(CHECK_REPEATED_SENTENCE_INLINE_CODE_PATH);
    assert_eq!(analysis.blocks, 2);
    let findings = get_findings_for_rule(&analysis.findings, RULE_REPEATED_SENTENCE);
    assert_eq!(findings.len(), 1);
    let finding = findings[0];
    assert_eq!(finding.left_text, INLINE_CODE_SENTENCE);
    assert_eq!(
        finding.id,
        build_pair_id(
            &normalize_text(INLINE_CODE_SENTENCE),
            &normalize_text(INLINE_CODE_SECOND_BLOCK)
        )
    );
}

#[test]
fn repeated_sentence_skips_equal_blocks_and_sibling_sections() {
    let equal = analyze_fixture(CHECK_REPEATED_SENTENCE_EQUAL_PATH);
    assert_eq!(equal.blocks, 2);
    assert_eq!(
        get_findings_for_rule(&equal.findings, RULE_DUPLICATE).len(),
        1
    );
    assert!(get_findings_for_rule(&equal.findings, RULE_REPEATED_SENTENCE).is_empty());
    assert_repeated_sentence_count(CHECK_SIBLING_HEADINGS_SIBLING_PATH, 0);
}

#[test]
fn repeated_sentence_matches_across_documents_and_marks_carrier() {
    let analysis = analyze_fixture(CHECK_REPEATED_SENTENCE_CARRIER_PATH);
    assert_eq!(analysis.blocks, 2);
    let findings = get_findings_for_rule(&analysis.findings, RULE_REPEATED_SENTENCE);
    assert_eq!(findings.len(), 1);
    let finding = findings[0];
    assert_eq!(finding.left.path, DOCUMENT_TWO_PATH);
    assert_eq!(finding.right.path, DOCUMENT_ONE_PATH);
    assert_eq!(finding.left_text, REPEATED_SENTENCE);
    assert_eq!(
        finding.id,
        build_pair_id(
            &normalize_text(REPEATED_SENTENCE),
            &normalize_text(CARRIER_PREFIX_BLOCK)
        )
    );
}

#[test]
fn near_duplicate_reports_long_blocks_with_one_changed_word() {
    let analysis = analyze_fixture(CHECK_NEAR_DUPLICATE_CHANGED_WORD_PATH);
    assert_eq!(analysis.blocks, 2);
    let findings = get_findings_for_rule(&analysis.findings, RULE_NEAR_DUPLICATE);
    assert_eq!(findings.len(), 1);
    let finding = findings[0];
    assert_eq!(finding.severity, Severity::Warning);
    let score = finding.score.expect("near duplicate carries a score");
    assert!(score >= DEFAULT_NEAR_DUPLICATE_THRESHOLD);
    assert_eq!(finding.left.path, DOCUMENT_ONE_PATH);
    assert_eq!(finding.left.line, 5);
    assert_eq!(finding.right.path, DOCUMENT_TWO_PATH);
    assert_eq!(finding.right.line, 7);
    assert_eq!(finding.left_text, NEAR_DUPLICATE_BLOCK);
    assert_eq!(finding.right_text, NEAR_DUPLICATE_CHANGED_BLOCK);
    assert_eq!(
        finding.id,
        build_pair_id(
            &normalize_text(NEAR_DUPLICATE_BLOCK),
            &normalize_text(NEAR_DUPLICATE_CHANGED_BLOCK)
        )
    );
}

#[test]
fn long_text_is_reported_in_full_with_collapsed_whitespace() {
    let analysis = analyze_fixture(CHECK_LONG_TEXT_PATH);
    assert_eq!(analysis.blocks, 2);
    let findings = get_findings_for_rule(&analysis.findings, RULE_DUPLICATE);
    assert_eq!(findings.len(), 1);
    assert!(LONG_TEXT_BLOCK.chars().count() > 96);
    assert_eq!(findings[0].left_text, LONG_TEXT_BLOCK);
    assert_eq!(findings[0].right_text, LONG_TEXT_BLOCK);
}

#[test]
fn near_duplicate_skips_short_equal_and_sibling_pairs() {
    let short = analyze_fixture(CHECK_NEAR_DUPLICATE_SHORT_PATH);
    assert_eq!(short.blocks, 2);
    assert!(get_findings_for_rule(&short.findings, RULE_NEAR_DUPLICATE).is_empty());

    let equal = analyze_fixture(CHECK_NEAR_DUPLICATE_EQUAL_PATH);
    assert_eq!(equal.blocks, 2);
    assert_eq!(
        get_findings_for_rule(&equal.findings, RULE_DUPLICATE).len(),
        1
    );
    assert!(get_findings_for_rule(&equal.findings, RULE_NEAR_DUPLICATE).is_empty());

    let sibling = analyze_fixture(CHECK_NEAR_DUPLICATE_SIBLING_PATH);
    assert_eq!(sibling.blocks, 2);
    assert!(get_findings_for_rule(&sibling.findings, RULE_NEAR_DUPLICATE).is_empty());
}

#[test]
fn near_duplicate_matches_across_documents_under_sibling_headings() {
    let analysis = analyze_fixture(CHECK_NEAR_DUPLICATE_CROSS_DOCUMENT_SIBLINGS_PATH);
    assert_eq!(analysis.blocks, 2);
    assert_eq!(
        get_findings_for_rule(&analysis.findings, RULE_NEAR_DUPLICATE).len(),
        1
    );
}

#[test]
fn multi_glob_fixture_has_no_duplicate_skill_ids() {
    let config = build_config_with_globs(&[MULTI_GLOB_FIRST, MULTI_GLOB_SECOND]);
    let analysis = analyze_fixture_with_config(CHECK_MULTI_GLOB_PATH, &config);
    assert_eq!(analysis.scope.units[0].skills.len(), 2);
    assert!(get_findings_for_rule(&analysis.findings, RULE_DUPLICATE_SKILL_ID).is_empty());
}

#[cfg(unix)]
#[test]
fn self_referential_symlink_does_not_duplicate_skill_id() {
    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path().join(SYMLINK_ROOT_DIRECTORY);
    let skill_directory = root
        .join(SYMLINK_ESCAPE_DIRECTORY)
        .join(SYMLINK_SELF_SKILL_DIRECTORY);
    fs::create_dir_all(&skill_directory).expect("create skill directory");
    fs::write(root.join(AGENTS_FILE_NAME), AGENTS_SOURCE).expect("write agents file");
    fs::write(skill_directory.join(SKILL_FILE_NAME), SKILL_SOURCE).expect("write skill");
    symlink(SYMLINK_SELF_TARGET, root.join(SYMLINK_SELF_LINK)).expect("create self symlink");
    let config = build_config_with_globs(&[SYMLINK_EXCLUDED_GLOB]);
    let analysis = analyze(&root, &config, None).expect("analyze");
    assert_eq!(analysis.scope.units.len(), 1);
    assert_eq!(analysis.scope.units[0].directory, ROOT_DISPLAY);
    let skills: Vec<(&str, &str)> = analysis.scope.units[0]
        .skills
        .iter()
        .map(|skill| (skill.id.as_str(), skill.path.as_str()))
        .collect();
    assert_eq!(
        skills,
        vec![(SYMLINK_SELF_SKILL_DIRECTORY, SYMLINK_SELF_SKILL_PATH)]
    );
    assert!(analysis.scope.orphans.is_empty());
    assert!(get_findings_for_rule(&analysis.findings, RULE_DUPLICATE_SKILL_ID).is_empty());
}

#[test]
fn duplicate_skill_id_reports_one_error_at_first_line() {
    let config = build_config_with_globs(&[MULTI_GLOB_FIRST, MULTI_GLOB_SECOND]);
    let analysis = analyze_fixture_with_config(CHECK_DUPLICATE_SKILL_ID_THREE_PATH, &config);
    let findings = get_findings_for_rule(&analysis.findings, RULE_DUPLICATE_SKILL_ID);
    assert_eq!(findings.len(), 1);
    let finding = findings[0];
    assert_eq!(finding.severity, Severity::Error);
    assert_eq!(finding.score, None);
    assert_eq!(finding.left.path, DUPLICATE_SKILL_FIRST_PATH);
    assert_eq!(finding.left.line, FIRST_LINE);
    assert_eq!(finding.right.path, DUPLICATE_SKILL_SECOND_PATH);
    assert_eq!(finding.right.line, FIRST_LINE);
    assert_eq!(finding.left_text, DUPLICATE_SKILL_ID);
    assert_eq!(finding.right_text, DUPLICATE_SKILL_ID);
    assert_eq!(
        finding.id,
        build_pair_id(DUPLICATE_SKILL_FIRST_PATH, DUPLICATE_SKILL_SECOND_PATH)
    );
}

#[test]
fn duplicate_skill_id_reports_one_error_per_extra_copy() {
    let config = build_config_with_globs(&[MULTI_GLOB_FIRST, MULTI_GLOB_SECOND, THIRD_SKILL_GLOB]);
    let analysis = analyze_fixture_with_config(CHECK_DUPLICATE_SKILL_ID_THREE_PATH, &config);
    let findings = get_findings_for_rule(&analysis.findings, RULE_DUPLICATE_SKILL_ID);
    assert_eq!(findings.len(), 2);
    assert!(findings.iter().all(|finding| {
        finding.left.path == DUPLICATE_SKILL_FIRST_PATH && finding.left.line == FIRST_LINE
    }));
    let right_paths: Vec<&str> = findings
        .iter()
        .map(|finding| finding.right.path.as_str())
        .collect();
    assert_eq!(
        right_paths,
        vec![DUPLICATE_SKILL_SECOND_PATH, DUPLICATE_SKILL_THIRD_PATH]
    );
    assert_eq!(
        findings[0].id,
        build_pair_id(DUPLICATE_SKILL_FIRST_PATH, DUPLICATE_SKILL_SECOND_PATH)
    );
    assert_eq!(
        findings[1].id,
        build_pair_id(DUPLICATE_SKILL_FIRST_PATH, DUPLICATE_SKILL_THIRD_PATH)
    );
}

#[test]
fn paragraph_collection_excludes_code_and_table_rows() {
    let mut embedder = FixedEmbedder::new(vec![1.0_f32]);
    let analysis = analyze_fixture_with_embedder(CHECK_PARAGRAPH_COLLECTION_PATH, &mut embedder);
    assert_eq!(analysis.blocks, 5);
    assert_eq!(analysis.embedded_blocks, 4);
    let received_texts = embedder.get_received_texts();
    assert!(received_texts.contains(&PARAGRAPH_TABLE_ROW_NORMALIZED.to_string()));
    assert!(received_texts.contains(&PARAGRAPH_SKILL_NORMALIZED.to_string()));
    assert!(!received_texts.contains(&PARAGRAPH_CODE_NORMALIZED.to_string()));

    let repeated_in_file = get_findings_for_rule(&analysis.findings, RULE_REPEATED_IN_FILE);
    assert_eq!(repeated_in_file.len(), 1);
    let finding = repeated_in_file[0];
    assert_eq!(finding.left.path, AGENTS_FILE_NAME);
    assert_eq!(finding.left.line, 1);
    assert_eq!(finding.right.path, AGENTS_FILE_NAME);
    assert_eq!(finding.right.line, 3);

    let restated = get_findings_for_rule(&analysis.findings, RULE_AGENTS_RESTATES_SKILL);
    assert_eq!(restated.len(), 3);
    let mut restated_lines: Vec<usize> = restated.iter().map(|finding| finding.left.line).collect();
    restated_lines.sort_unstable();
    assert_eq!(restated_lines, [1, 3, 7]);
    assert_eq!(analysis.findings.len(), 4);
}
