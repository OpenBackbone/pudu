//! End-to-end checks of the CLI against the fixture tree.

use crate::common::build_fixture_path;
use crate::common::constant::{
    ALPHA_SKILL_ID, ALPHA_SKILL_PATH, BETA_SKILL_ID, BETA_SKILL_PATH, CHECK_LONG_TEXT_PATH,
    CHECK_MULTI_GLOB_PATH, DUPLICATE_BLOCK, FIRST_SECTION_HEADING, FIXTURE_TREE_PATH,
    GOLDEN_TREE_NO_EMBED_JSON, GOLDEN_TREE_NO_EMBED_TEXT, LONG_TEXT_BLOCK,
    MARKDOWN_BLOCK_SEPARATOR, MULTI_GLOB_CONFIG_PATH, MULTI_GLOB_FIRST_SKILL_ID,
    MULTI_GLOB_FIRST_SKILL_PATH, MULTI_GLOB_SECOND_SKILL_ID, MULTI_GLOB_SECOND_SKILL_PATH,
    NEAR_DUPLICATE_BLOCK, NEAR_DUPLICATE_CHANGED_BLOCK, NESTED_SECTION_HEADING, OTHER_AGENTS_PATH,
    REPEATED_SENTENCE, REPEATED_SENTENCE_BLOCK, REPEATED_SENTENCE_OTHER_BLOCK,
    SECOND_SECTION_HEADING, SKILL_MENTION_BLOCK, SKILL_SOURCE, SUB_AGENTS_PATH,
    UNKNOWN_FIELD_CONFIG_PATH,
};
use pudu::constant::{
    AGENTS_FILE_NAME, BACKTICK, BLOCKS_LABEL, COLUMN_GAP, CONFIG_FILE_NAME,
    DEFAULT_NEAR_DUPLICATE_THRESHOLD, EMBEDDED_LABEL, ERRORS_LABEL, EXCERPT_INDENT, EXIT_FINDINGS,
    FILES_LABEL, FINDING_ID_LABEL, GROUP_INDENT, GROUP_MATCH_COUNT_PREFIX,
    GROUP_MATCH_COUNT_SUFFIX, LOCATION_SEPARATOR, NAMES_SKILL_LABEL, PAIR_ARROW, RULE_DUPLICATE,
    RULE_NAMES_OWN_SKILL, RULE_NEAR_DUPLICATE, RULE_REPEATED_SENTENCE, SEVERITY_ERROR_LABEL,
    SEVERITY_WARNING_LABEL, SPACE, WARNINGS_LABEL,
};
use pudu::markdown::normalize_text;
use pudu::report::build_pair_id;
use std::path::{Path, PathBuf};
use std::process::Command;

fn binary() -> Command {
    Command::new(env!("CARGO_BIN_EXE_pudu"))
}

fn write_file(root: &Path, relative: &str, contents: &str) {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("create parent directory");
    }
    std::fs::write(path, contents).expect("write file");
}

fn fixture_tree() -> tempfile::TempDir {
    let directory = tempfile::tempdir().expect("temp dir");
    let fixture = build_fixture_path(FIXTURE_TREE_PATH);
    crate::common::copy_tree(&fixture, directory.path());
    directory
}

fn join_blocks(blocks: &[&str]) -> String {
    blocks.join(MARKDOWN_BLOCK_SEPARATOR)
}

fn has_rule(value: &serde_json::Value, rule: &str) -> bool {
    value["findings"]
        .as_array()
        .expect("findings array")
        .iter()
        .any(|finding| finding["rule"].as_str() == Some(rule))
}

fn find_finding<'a>(value: &'a serde_json::Value, rule: &str) -> &'a serde_json::Value {
    value["findings"]
        .as_array()
        .expect("findings array")
        .iter()
        .find(|finding| finding["rule"].as_str() == Some(rule))
        .unwrap_or_else(|| panic!("missing finding for rule {rule}"))
}

#[test]
fn warnings_report_repeated_sentence_and_near_duplicate() {
    let directory = tempfile::tempdir().expect("temp dir");
    let root_contents = join_blocks(&[REPEATED_SENTENCE_BLOCK, NEAR_DUPLICATE_BLOCK]);
    let sub_contents = join_blocks(&[REPEATED_SENTENCE_OTHER_BLOCK, NEAR_DUPLICATE_CHANGED_BLOCK]);
    write_file(directory.path(), AGENTS_FILE_NAME, &root_contents);
    write_file(directory.path(), SUB_AGENTS_PATH, &sub_contents);

    let output = binary()
        .arg(directory.path())
        .args(["--no-embed", "--format", "json"])
        .output()
        .expect("run json check");
    assert_eq!(output.status.code(), Some(0));
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).expect("json output");
    let findings = value["findings"].as_array().expect("findings array");
    assert_eq!(findings.len(), 2);
    assert_eq!(value["summary"]["warnings"].as_u64(), Some(2));

    let repeated = find_finding(&value, RULE_REPEATED_SENTENCE);
    assert_eq!(repeated["severity"].as_str(), Some(SEVERITY_WARNING_LABEL));
    assert!(repeated["score"].is_null());
    assert_eq!(repeated["left"]["path"].as_str(), Some(AGENTS_FILE_NAME));
    assert_eq!(repeated["left"]["line"].as_u64(), Some(1));
    assert_eq!(repeated["right"]["path"].as_str(), Some(SUB_AGENTS_PATH));
    assert_eq!(repeated["right"]["line"].as_u64(), Some(1));
    assert_eq!(repeated["left_text"].as_str(), Some(REPEATED_SENTENCE));
    assert_eq!(
        repeated["right_text"].as_str(),
        Some(REPEATED_SENTENCE_OTHER_BLOCK)
    );
    assert_eq!(
        repeated["id"].as_str(),
        Some(
            build_pair_id(
                &normalize_text(REPEATED_SENTENCE),
                &normalize_text(REPEATED_SENTENCE_OTHER_BLOCK)
            )
            .as_str()
        )
    );

    let near_duplicate = find_finding(&value, RULE_NEAR_DUPLICATE);
    assert_eq!(
        near_duplicate["severity"].as_str(),
        Some(SEVERITY_WARNING_LABEL)
    );
    let score = near_duplicate["score"]
        .as_f64()
        .expect("near-duplicate carries a score");
    assert!(score >= f64::from(DEFAULT_NEAR_DUPLICATE_THRESHOLD));
    assert_eq!(
        near_duplicate["left"]["path"].as_str(),
        Some(AGENTS_FILE_NAME)
    );
    assert_eq!(
        near_duplicate["right"]["path"].as_str(),
        Some(SUB_AGENTS_PATH)
    );
    assert_eq!(
        near_duplicate["left_text"].as_str(),
        Some(NEAR_DUPLICATE_BLOCK)
    );
    assert_eq!(
        near_duplicate["right_text"].as_str(),
        Some(NEAR_DUPLICATE_CHANGED_BLOCK)
    );
    assert_eq!(
        near_duplicate["id"].as_str(),
        Some(
            build_pair_id(
                &normalize_text(NEAR_DUPLICATE_BLOCK),
                &normalize_text(NEAR_DUPLICATE_CHANGED_BLOCK)
            )
            .as_str()
        )
    );

    let text = binary()
        .arg(directory.path())
        .arg("--no-embed")
        .output()
        .expect("run text check");
    assert_eq!(text.status.code(), Some(0));
    let text_stdout = String::from_utf8_lossy(&text.stdout);
    assert!(text_stdout.contains(RULE_REPEATED_SENTENCE));
    assert!(text_stdout.contains(RULE_NEAR_DUPLICATE));

    let denied = binary()
        .arg(directory.path())
        .args(["--no-embed", "--deny-warnings"])
        .output()
        .expect("run denied check");
    assert_eq!(denied.status.code(), Some(1));
}

#[test]
fn repeated_sentence_skips_sibling_sections_in_one_document() {
    let directory = tempfile::tempdir().expect("temp dir");
    let sibling_contents = join_blocks(&[
        FIRST_SECTION_HEADING,
        REPEATED_SENTENCE_BLOCK,
        SECOND_SECTION_HEADING,
        REPEATED_SENTENCE_OTHER_BLOCK,
    ]);
    write_file(directory.path(), AGENTS_FILE_NAME, &sibling_contents);

    let sibling = binary()
        .arg(directory.path())
        .args(["--no-embed", "--format", "json"])
        .output()
        .expect("run sibling check");
    assert_eq!(sibling.status.code(), Some(0));
    let sibling_value: serde_json::Value =
        serde_json::from_slice(&sibling.stdout).expect("json output");
    assert!(!has_rule(&sibling_value, RULE_REPEATED_SENTENCE));
    assert_eq!(sibling_value["summary"]["warnings"].as_u64(), Some(0));

    let nested_contents = join_blocks(&[
        FIRST_SECTION_HEADING,
        REPEATED_SENTENCE_BLOCK,
        NESTED_SECTION_HEADING,
        REPEATED_SENTENCE_OTHER_BLOCK,
    ]);
    write_file(directory.path(), AGENTS_FILE_NAME, &nested_contents);

    let nested = binary()
        .arg(directory.path())
        .args(["--no-embed", "--format", "json"])
        .output()
        .expect("run nested check");
    assert_eq!(nested.status.code(), Some(0));
    let nested_value: serde_json::Value =
        serde_json::from_slice(&nested.stdout).expect("json output");
    assert!(has_rule(&nested_value, RULE_REPEATED_SENTENCE));
}

#[test]
fn scope_lists_units_owned_skills_and_orphans() {
    let directory = fixture_tree();
    let output = binary()
        .arg("scope")
        .arg(directory.path())
        .output()
        .expect("run scope");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("alpha-skill  .opencode/skills/alpha-skill/SKILL.md"));
    assert!(stdout.contains("  sub  sub/AGENTS.md"));
    assert!(stdout.contains("beta  sub/.opencode/skills/beta/SKILL.md"));
    assert!(stdout.contains("orphan-skill  orphan/.opencode/skills/orphan-skill/SKILL.md"));
    let orphan_section = stdout.split("orphans").nth(1).expect("orphans section");
    assert!(!orphan_section.contains("alpha-skill"));
}

#[test]
fn scope_uses_explicit_config_file() {
    let output = binary()
        .arg("scope")
        .arg(build_fixture_path(CHECK_MULTI_GLOB_PATH))
        .arg("--config")
        .arg(build_fixture_path(MULTI_GLOB_CONFIG_PATH))
        .output()
        .expect("run scope with config");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let first = format!("{MULTI_GLOB_FIRST_SKILL_ID}{COLUMN_GAP}{MULTI_GLOB_FIRST_SKILL_PATH}");
    let second = format!("{MULTI_GLOB_SECOND_SKILL_ID}{COLUMN_GAP}{MULTI_GLOB_SECOND_SKILL_PATH}");
    assert!(stdout.contains(&first));
    assert!(stdout.contains(&second));
}

#[test]
fn no_embed_check_reports_duplicates_and_skill_names() {
    let directory = fixture_tree();
    let output = binary()
        .arg(directory.path())
        .arg("--no-embed")
        .output()
        .expect("run check");
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains(&format!(
        "{SEVERITY_ERROR_LABEL}{COLUMN_GAP}{RULE_DUPLICATE}"
    )));
    assert!(stdout.contains(&format!("{AGENTS_FILE_NAME}{LOCATION_SEPARATOR}3")));
    assert!(stdout.contains(&format!(
        "{SEVERITY_ERROR_LABEL}{COLUMN_GAP}{RULE_NAMES_OWN_SKILL}"
    )));
    assert!(stdout.contains("names skill `alpha-skill`"));
}

#[test]
fn text_groups_duplicate_findings_from_same_first_location() {
    let directory = tempfile::tempdir().expect("temp dir");
    write_file(directory.path(), AGENTS_FILE_NAME, DUPLICATE_BLOCK);
    write_file(directory.path(), SUB_AGENTS_PATH, DUPLICATE_BLOCK);
    write_file(directory.path(), OTHER_AGENTS_PATH, DUPLICATE_BLOCK);
    let output = binary()
        .arg(directory.path())
        .arg("--no-embed")
        .output()
        .expect("run check");
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let normalized = normalize_text(DUPLICATE_BLOCK);
    let id = build_pair_id(&normalized, &normalized);
    let header = format!(
        "{SEVERITY_ERROR_LABEL}{COLUMN_GAP}{RULE_DUPLICATE}{COLUMN_GAP}{AGENTS_FILE_NAME}{LOCATION_SEPARATOR}1{COLUMN_GAP}{GROUP_MATCH_COUNT_PREFIX}2{GROUP_MATCH_COUNT_SUFFIX}{COLUMN_GAP}{FINDING_ID_LABEL}{id}"
    );
    let expected = format!(
        "{header}\n{EXCERPT_INDENT}{DUPLICATE_BLOCK}\n{GROUP_INDENT}{OTHER_AGENTS_PATH}{LOCATION_SEPARATOR}1\n{GROUP_INDENT}{EXCERPT_INDENT}{DUPLICATE_BLOCK}\n{GROUP_INDENT}{SUB_AGENTS_PATH}{LOCATION_SEPARATOR}1\n{GROUP_INDENT}{EXCERPT_INDENT}{DUPLICATE_BLOCK}\n\n2 {ERRORS_LABEL}, 0 {WARNINGS_LABEL} (3 {FILES_LABEL}, 3 {BLOCKS_LABEL}, 0 {EMBEDDED_LABEL})\n"
    );
    assert_eq!(stdout, expected);
    assert_eq!(stdout.matches(&id).count(), 1);
}

#[test]
fn text_groups_skill_name_mentions_under_one_header_with_match_ids() {
    let directory = tempfile::tempdir().expect("temp dir");
    write_file(directory.path(), AGENTS_FILE_NAME, SKILL_MENTION_BLOCK);
    write_file(directory.path(), ALPHA_SKILL_PATH, SKILL_SOURCE);
    write_file(directory.path(), BETA_SKILL_PATH, SKILL_SOURCE);
    let output = binary()
        .arg(directory.path())
        .arg("--no-embed")
        .output()
        .expect("run check");
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let normalized = normalize_text(SKILL_MENTION_BLOCK);
    let alpha_id = build_pair_id(&normalized, ALPHA_SKILL_ID);
    let beta_id = build_pair_id(&normalized, BETA_SKILL_ID);
    let alpha_text = format!("{NAMES_SKILL_LABEL}{SPACE}{BACKTICK}{ALPHA_SKILL_ID}{BACKTICK}");
    let beta_text = format!("{NAMES_SKILL_LABEL}{SPACE}{BACKTICK}{BETA_SKILL_ID}{BACKTICK}");
    let header = format!(
        "{SEVERITY_ERROR_LABEL}{COLUMN_GAP}{RULE_NAMES_OWN_SKILL}{COLUMN_GAP}{AGENTS_FILE_NAME}{LOCATION_SEPARATOR}1{COLUMN_GAP}{GROUP_MATCH_COUNT_PREFIX}2{GROUP_MATCH_COUNT_SUFFIX}"
    );
    let expected = format!(
        "{header}\n{EXCERPT_INDENT}{SKILL_MENTION_BLOCK}\n{GROUP_INDENT}{ALPHA_SKILL_PATH}{LOCATION_SEPARATOR}1{COLUMN_GAP}{FINDING_ID_LABEL}{alpha_id}\n{GROUP_INDENT}{EXCERPT_INDENT}{alpha_text}\n{GROUP_INDENT}{BETA_SKILL_PATH}{LOCATION_SEPARATOR}1{COLUMN_GAP}{FINDING_ID_LABEL}{beta_id}\n{GROUP_INDENT}{EXCERPT_INDENT}{beta_text}\n\n2 {ERRORS_LABEL}, 0 {WARNINGS_LABEL} (3 {FILES_LABEL}, 1 {BLOCKS_LABEL}, 0 {EMBEDDED_LABEL})\n"
    );
    assert_eq!(stdout, expected);
    assert_ne!(alpha_id, beta_id);
    assert!(!stdout.contains(PAIR_ARROW));
}

#[test]
fn long_text_is_printed_in_full_in_text_and_json_output() {
    let fixture = build_fixture_path(CHECK_LONG_TEXT_PATH);
    let json = binary()
        .arg(&fixture)
        .args(["--no-embed", "--format", "json"])
        .output()
        .expect("run long text json check");
    assert_eq!(json.status.code(), Some(1));
    let value: serde_json::Value = serde_json::from_slice(&json.stdout).expect("json output");
    let duplicate = find_finding(&value, RULE_DUPLICATE);
    assert_eq!(duplicate["left_text"].as_str(), Some(LONG_TEXT_BLOCK));
    assert_eq!(duplicate["right_text"].as_str(), Some(LONG_TEXT_BLOCK));

    let text = binary()
        .arg(&fixture)
        .arg("--no-embed")
        .output()
        .expect("run long text check");
    assert_eq!(text.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&text.stdout);
    assert!(stdout.contains(&format!("{EXCERPT_INDENT}{LONG_TEXT_BLOCK}")));
}

#[test]
fn json_format_has_findings_and_summary() {
    let directory = fixture_tree();
    let output = binary()
        .arg(directory.path())
        .args(["--no-embed", "--format", "json"])
        .output()
        .expect("run check");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let value: serde_json::Value = serde_json::from_str(&stdout).expect("json output");
    let errors = value["summary"]["errors"].as_u64().expect("errors count");
    assert!(errors >= 3);
    assert!(
        value["findings"]
            .as_array()
            .is_some_and(|items| !items.is_empty())
    );
}

#[test]
fn init_writes_default_config_and_allow_appends_entry() {
    let directory = fixture_tree();
    let config_file: PathBuf = directory.path().join(CONFIG_FILE_NAME);
    let init = binary()
        .arg("init")
        .arg(directory.path())
        .output()
        .expect("run init");
    assert!(init.status.success());
    assert!(config_file.is_file());
    let parsed: pudu::config::Config =
        toml::from_str(&std::fs::read_to_string(&config_file).expect("read config"))
            .expect("parse config");
    assert_eq!(parsed, pudu::config::Config::default());

    let again = binary()
        .arg("init")
        .arg(directory.path())
        .output()
        .expect("run init again");
    assert_eq!(again.status.code(), Some(2));

    let finding_id = "a".repeat(64);
    let allow = binary()
        .arg("allow")
        .arg(&finding_id)
        .arg("--reason")
        .arg("accepted pair")
        .arg("--path")
        .arg(directory.path())
        .output()
        .expect("run allow");
    assert!(allow.status.success());
    let parsed: pudu::config::Config =
        toml::from_str(&std::fs::read_to_string(&config_file).expect("read config"))
            .expect("parse config");
    assert_eq!(parsed.allow.len(), 1);
    assert_eq!(parsed.allow[0].id, finding_id);
    assert_eq!(parsed.allow[0].reason, "accepted pair");
}

#[test]
fn color_always_emits_ansi_and_piped_auto_or_never_does_not() {
    let directory = fixture_tree();
    let colored = binary()
        .arg(directory.path())
        .args(["--no-embed", "--color", "always"])
        .output()
        .expect("run colored check");
    let colored_stdout = String::from_utf8_lossy(&colored.stdout);
    assert!(colored_stdout.contains('\u{1b}'));

    let automatic = binary()
        .arg(directory.path())
        .arg("--no-embed")
        .output()
        .expect("run automatic check");
    assert!(!String::from_utf8_lossy(&automatic.stdout).contains('\u{1b}'));

    let plain = binary()
        .arg(directory.path())
        .args(["--no-embed", "--color", "never"])
        .output()
        .expect("run plain check");
    assert!(!String::from_utf8_lossy(&plain.stdout).contains('\u{1b}'));
}

#[test]
fn scope_and_error_prefix_are_colored_with_always() {
    let directory = fixture_tree();
    let scope = binary()
        .args(["scope", "--color", "always"])
        .arg(directory.path())
        .output()
        .expect("run colored scope");
    assert!(String::from_utf8_lossy(&scope.stdout).contains('\u{1b}'));

    let unknown_config = build_fixture_path(UNKNOWN_FIELD_CONFIG_PATH);
    let failed = binary()
        .arg(directory.path())
        .args(["--no-embed", "--color", "always", "--config"])
        .arg(unknown_config)
        .output()
        .expect("run failing check");
    assert_eq!(failed.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&failed.stderr).contains('\u{1b}'));
}

#[test]
fn json_output_stays_plain_with_color_always() {
    let directory = fixture_tree();
    let output = binary()
        .arg(directory.path())
        .args(["--no-embed", "--format", "json", "--color", "always"])
        .output()
        .expect("run json check");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.contains('\u{1b}'));
    let value: serde_json::Value = serde_json::from_str(&stdout).expect("json output");
    assert!(value["summary"]["errors"].as_u64().is_some());
}

fn run_no_embed_cli(directory: &Path, extra_args: &[&str]) -> String {
    let output = binary()
        .arg(directory)
        .arg("--no-embed")
        .args(extra_args)
        .output()
        .expect("run pudu cli");
    assert_eq!(output.status.code(), Some(i32::from(EXIT_FINDINGS)));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    String::from_utf8(output.stdout).expect("utf-8 stdout")
}

#[test]
fn fixture_tree_matches_golden_text_json_and_exit_code() {
    let directory = fixture_tree();
    let text_stdout = run_no_embed_cli(directory.path(), &[]);
    assert_eq!(text_stdout, GOLDEN_TREE_NO_EMBED_TEXT);

    let json_stdout = run_no_embed_cli(directory.path(), &["--format", "json"]);
    let actual_json: serde_json::Value =
        serde_json::from_str(&json_stdout).expect("parse actual json");
    let expected_json: serde_json::Value =
        serde_json::from_str(GOLDEN_TREE_NO_EMBED_JSON).expect("parse golden json");
    assert_eq!(actual_json, expected_json);
}
