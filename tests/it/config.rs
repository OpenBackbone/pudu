//! Tests for configuration defaults and parsing.

use crate::common::constant::{
    FIXTURE_TREE_PATH, PARTIAL_CONFIG_TOML, SKILLS_GLOB_EMPTY_CONFIG_TOML,
    SKILLS_GLOB_LIST_CONFIG_TOML, SKILLS_GLOB_LIST_FIRST, SKILLS_GLOB_LIST_SECOND,
    UNKNOWN_FIELD_CONFIG_TOML,
};
use pudu::config::{Config, Thresholds, build_toml};
use pudu::constant::{
    DEFAULT_AGENTS_SKILL_THRESHOLD, DEFAULT_NEAR_DUPLICATE_THRESHOLD,
    DEFAULT_REPEATED_IN_FILE_THRESHOLD, DEFAULT_SKILL_SKILL_THRESHOLD,
    EMPTY_SKILLS_GLOBS_MESSAGE, MULTIPLE_SKILLS_GLOBS_MESSAGE,
};
use pudu::discovery::discover;
use std::path::Path;

#[test]
fn threshold_defaults_cover_every_check() {
    let thresholds = Thresholds::default();
    assert_eq!(thresholds.skill_skill, DEFAULT_SKILL_SKILL_THRESHOLD);
    assert_eq!(thresholds.agents_skill, DEFAULT_AGENTS_SKILL_THRESHOLD);
    assert_eq!(thresholds.near_duplicate, DEFAULT_NEAR_DUPLICATE_THRESHOLD);
    assert_eq!(
        thresholds.repeated_in_file,
        DEFAULT_REPEATED_IN_FILE_THRESHOLD
    );
}

#[test]
fn default_round_trips_through_toml() {
    let text = build_toml(&Config::default()).expect("serialize");
    let parsed: Config = toml::from_str(&text).expect("parse");
    assert_eq!(parsed, Config::default());
}

#[test]
fn missing_fields_fall_back_to_defaults() {
    let parsed: Config = toml::from_str(PARTIAL_CONFIG_TOML).expect("parse");
    assert_eq!(parsed.min_words, 3);
    assert_eq!(parsed.skills_glob, Config::default().skills_glob);
    assert_eq!(parsed.thresholds, Thresholds::default());
}

#[test]
fn unknown_fields_are_rejected() {
    assert!(toml::from_str::<Config>(UNKNOWN_FIELD_CONFIG_TOML).is_err());
}

#[test]
fn skills_glob_list_parses() {
    let parsed: Config = toml::from_str(SKILLS_GLOB_LIST_CONFIG_TOML).expect("parse");
    let globs: Vec<&str> = parsed
        .skills_glob
        .get_globs()
        .iter()
        .map(String::as_str)
        .collect();
    assert_eq!(globs, vec![SKILLS_GLOB_LIST_FIRST, SKILLS_GLOB_LIST_SECOND]);
}

#[test]
fn empty_skills_glob_list_is_rejected_by_discovery() {
    let config: Config = toml::from_str(SKILLS_GLOB_EMPTY_CONFIG_TOML).expect("parse");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE_TREE_PATH);
    let error = discover(&root, &config).expect_err("empty skills_glob list must fail");
    assert!(error.to_string().contains(EMPTY_SKILLS_GLOBS_MESSAGE));
}

#[test]
fn multi_glob_skills_glob_list_is_rejected_by_discovery() {
    let config: Config = toml::from_str(SKILLS_GLOB_LIST_CONFIG_TOML).expect("parse");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE_TREE_PATH);
    let error = discover(&root, &config).expect_err("multiple skills_glob entries must fail");
    assert!(error.to_string().contains(MULTIPLE_SKILLS_GLOBS_MESSAGE));
}
