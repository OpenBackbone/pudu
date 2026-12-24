//! Tests for configuration defaults and parsing.

use crate::common::build_fixture_path;
use crate::common::constant::{
    PARTIAL_CONFIG_TOML, SKILLS_GLOB_LIST_CONFIG_PATH, SKILLS_GLOB_LIST_CONFIG_TOML,
    SKILLS_GLOB_LIST_FIRST, UNKNOWN_FIELD_CONFIG_TOML,
};
use pudu::Error;
use pudu::config::{Config, Thresholds, build_toml, read};
use pudu::constant::{
    DEFAULT_AGENTS_SKILL_THRESHOLD, DEFAULT_NEAR_DUPLICATE_THRESHOLD,
    DEFAULT_REPEATED_IN_FILE_THRESHOLD, DEFAULT_SKILL_SKILL_THRESHOLD, DEFAULT_SKILLS_GLOB,
    MULTIPLE_SKILLS_GLOBS_MESSAGE,
};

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
    assert_eq!(globs, vec![SKILLS_GLOB_LIST_FIRST, DEFAULT_SKILLS_GLOB]);
}

#[test]
fn read_reports_config_path_for_multi_glob_list() {
    let path = build_fixture_path(SKILLS_GLOB_LIST_CONFIG_PATH);
    let error = read(&path).expect_err("multiple skill globs must fail");
    let Error::Config {
        path: error_path,
        message,
    } = error
    else {
        panic!("expected config error");
    };
    assert_eq!(error_path, path);
    assert_eq!(message, MULTIPLE_SKILLS_GLOBS_MESSAGE);
}
