//! End-to-end checks of the CLI against the fixture tree.

mod common;

use common::constant::{FIXTURE_TREE_PATH, UNKNOWN_FIELD_CONFIG_PATH};
use pudu::constant::CONFIG_FILE_NAME;
use std::path::{Path, PathBuf};
use std::process::Command;

fn binary() -> Command {
    Command::new(env!("CARGO_BIN_EXE_pudu"))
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
    assert!(stdout.contains("error  dup"));
    assert!(stdout.contains("AGENTS.md:3"));
    assert!(stdout.contains("error  names-skill"));
    assert!(stdout.contains("names skill `alpha-skill`"));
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
