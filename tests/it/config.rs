//! Tests for configuration defaults and parsing.

use crate::common::build_fixture_path;
use crate::common::constant::{
    PARTIAL_CONFIG_TOML, SKILLS_GLOB_ABSOLUTE_CONFIG_PATH, SKILLS_GLOB_EMPTY_CONFIG_PATH,
    SKILLS_GLOB_LIST_CONFIG_PATH, SKILLS_GLOB_LIST_CONFIG_TOML, SKILLS_GLOB_LIST_FIRST,
    SKILLS_GLOB_PARENT_CONFIG_PATH, UNKNOWN_FIELD_CONFIG_TOML,
};
use pudu::Error;
use pudu::config::{Config, SkillGlobs, Thresholds, build_toml, read};
use pudu::constant::{
    DEFAULT_AGENTS_SKILL_THRESHOLD, DEFAULT_NEAR_DUPLICATE_THRESHOLD,
    DEFAULT_REPEATED_IN_FILE_THRESHOLD, DEFAULT_SKILL_SKILL_THRESHOLD, DEFAULT_SKILLS_GLOB,
    EMPTY_SKILLS_GLOBS_MESSAGE, GLOB_ABSOLUTE_MESSAGE, GLOB_PARENT_DIRECTORY_MESSAGE,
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
    assert_eq!(
        parsed.skills_glob,
        SkillGlobs::Multiple(vec![
            SKILLS_GLOB_LIST_FIRST.to_string(),
            DEFAULT_SKILLS_GLOB.to_string(),
        ])
    );
}

#[test]
fn read_accepts_multi_glob_list() {
    let path = build_fixture_path(SKILLS_GLOB_LIST_CONFIG_PATH);
    let config = read(&path).expect("multiple skill globs must load");
    assert_eq!(
        config.skills_glob,
        SkillGlobs::Multiple(vec![
            SKILLS_GLOB_LIST_FIRST.to_string(),
            DEFAULT_SKILLS_GLOB.to_string(),
        ])
    );
}

#[test]
fn read_reports_config_path_for_empty_glob_list() {
    let path = build_fixture_path(SKILLS_GLOB_EMPTY_CONFIG_PATH);
    let error = read(&path).expect_err("empty skill globs must fail");
    let Error::Config {
        path: error_path,
        message,
    } = error
    else {
        panic!("expected config error");
    };
    assert_eq!(error_path, path);
    assert_eq!(message, EMPTY_SKILLS_GLOBS_MESSAGE);
}

#[test]
fn read_rejects_parent_directory_glob_with_config_path() {
    let path = build_fixture_path(SKILLS_GLOB_PARENT_CONFIG_PATH);
    let error = read(&path).expect_err("parent-directory glob must fail");
    let Error::Config {
        path: error_path,
        message,
    } = error
    else {
        panic!("expected config error");
    };
    assert_eq!(error_path, path);
    assert_eq!(message, GLOB_PARENT_DIRECTORY_MESSAGE);
}

#[test]
fn read_rejects_absolute_glob_with_config_path() {
    let path = build_fixture_path(SKILLS_GLOB_ABSOLUTE_CONFIG_PATH);
    let error = read(&path).expect_err("absolute glob must fail");
    let Error::Config {
        path: error_path,
        message,
    } = error
    else {
        panic!("expected config error");
    };
    assert_eq!(error_path, path);
    assert_eq!(message, GLOB_ABSOLUTE_MESSAGE);
}
