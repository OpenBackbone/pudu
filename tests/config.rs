//! Tests for configuration defaults and parsing.

mod common;

use common::constant::{PARTIAL_CONFIG_TOML, UNKNOWN_FIELD_CONFIG_TOML};
use pudu::config::{Config, Thresholds, build_toml};
use pudu::constant::{
    DEFAULT_AGENTS_SKILL_THRESHOLD, DEFAULT_NEAR_DUPLICATE_THRESHOLD,
    DEFAULT_REPEATED_IN_FILE_THRESHOLD, DEFAULT_SKILL_SKILL_THRESHOLD,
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
