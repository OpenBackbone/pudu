//! End-to-end checks of the CLI against the fixture tree.

mod common;

use common::constant::{
    ALPHA_SKILL_ID, ALPHA_SKILL_PATH, BETA_SKILL_ID, BETA_SKILL_PATH, DUPLICATE_BLOCK,
    FIXTURE_TREE_PATH, OTHER_AGENTS_PATH, SKILL_MENTION_BLOCK, SKILL_SOURCE, SUB_AGENTS_PATH,
    UNKNOWN_FIELD_CONFIG_PATH,
};
use pudu::constant::{
    AGENTS_FILE_NAME, BACKTICK, BLOCKS_LABEL, COLUMN_GAP, CONFIG_FILE_NAME, EMBEDDED_LABEL,
    ERRORS_LABEL, EXCERPT_INDENT, FILES_LABEL, FINDING_ID_LABEL, GROUP_INDENT,
    GROUP_MATCH_COUNT_PREFIX, GROUP_MATCH_COUNT_SUFFIX, LOCATION_SEPARATOR, NAMES_SKILL_LABEL,
    PAIR_ARROW, RULE_DUPLICATE, RULE_NAMES_SKILL, SEVERITY_ERROR_LABEL, SPACE, WARNINGS_LABEL,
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
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE_TREE_PATH);
    common::copy_tree(&fixture, directory.path());
    directory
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
        "{SEVERITY_ERROR_LABEL}{COLUMN_GAP}{RULE_NAMES_SKILL}"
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
    let alpha_excerpt = format!("{NAMES_SKILL_LABEL}{SPACE}{BACKTICK}{ALPHA_SKILL_ID}{BACKTICK}");
    let beta_excerpt = format!("{NAMES_SKILL_LABEL}{SPACE}{BACKTICK}{BETA_SKILL_ID}{BACKTICK}");
    let header = format!(
        "{SEVERITY_ERROR_LABEL}{COLUMN_GAP}{RULE_NAMES_SKILL}{COLUMN_GAP}{AGENTS_FILE_NAME}{LOCATION_SEPARATOR}1{COLUMN_GAP}{GROUP_MATCH_COUNT_PREFIX}2{GROUP_MATCH_COUNT_SUFFIX}"
    );
    let expected = format!(
        "{header}\n{EXCERPT_INDENT}{SKILL_MENTION_BLOCK}\n{GROUP_INDENT}{ALPHA_SKILL_PATH}{LOCATION_SEPARATOR}1{COLUMN_GAP}{FINDING_ID_LABEL}{alpha_id}\n{GROUP_INDENT}{EXCERPT_INDENT}{alpha_excerpt}\n{GROUP_INDENT}{BETA_SKILL_PATH}{LOCATION_SEPARATOR}1{COLUMN_GAP}{FINDING_ID_LABEL}{beta_id}\n{GROUP_INDENT}{EXCERPT_INDENT}{beta_excerpt}\n\n2 {ERRORS_LABEL}, 0 {WARNINGS_LABEL} (3 {FILES_LABEL}, 1 {BLOCKS_LABEL}, 0 {EMBEDDED_LABEL})\n"
    );
    assert_eq!(stdout, expected);
    assert_ne!(alpha_id, beta_id);
    assert!(!stdout.contains(PAIR_ARROW));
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

    let unknown_config = Path::new(env!("CARGO_MANIFEST_DIR")).join(UNKNOWN_FIELD_CONFIG_PATH);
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
