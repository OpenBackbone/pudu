//! Tests for configuration defaults and parsing.

mod common;

use common::constant::{PARTIAL_CONFIG_TOML, UNKNOWN_FIELD_CONFIG_TOML};
use pudu::config::{Config, Thresholds, build_toml};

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
