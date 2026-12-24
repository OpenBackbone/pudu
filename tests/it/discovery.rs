//! Tests for skill ownership discovery.

use crate::common::build_fixture_path;
use crate::common::constant::{
    FIXTURE_TREE_PATH, SKILLS_GLOB_EMPTY_CONFIG_TOML, SKILLS_GLOB_LIST_CONFIG_TOML,
};
use pudu::config::Config;
use pudu::constant::{
    DEFAULT_SKILLS_GLOB, EMPTY_SKILLS_GLOBS_MESSAGE, MULTIPLE_SKILLS_GLOBS_MESSAGE,
};
use pudu::discovery::{build_matcher, discover};

#[test]
fn fixture_tree_assigns_skills_to_same_level_units() {
    let root = build_fixture_path(FIXTURE_TREE_PATH);
    let scope = discover(&root, &Config::default()).expect("discover");
    let units: Vec<(&str, Vec<&str>)> = scope
        .units
        .iter()
        .map(|unit| {
            (
                unit.directory.as_str(),
                unit.skills.iter().map(|skill| skill.id.as_str()).collect(),
            )
        })
        .collect();
    assert_eq!(
        units,
        vec![(".", vec!["alpha-skill"]), ("sub", vec!["beta"])]
    );
    let orphans: Vec<&str> = scope
        .orphans
        .iter()
        .map(|skill| skill.id.as_str())
        .collect();
    assert_eq!(orphans, vec!["orphan-skill"]);
}

#[test]
fn literal_separator_keeps_star_in_one_component() {
    let matcher = build_matcher(DEFAULT_SKILLS_GLOB).expect("matcher");
    assert!(matcher.is_match(".opencode/skills/alpha/SKILL.md"));
    assert!(!matcher.is_match(".opencode/skills/alpha/nested/SKILL.md"));
    assert!(!matcher.is_match("sub/.opencode/skills/alpha/SKILL.md"));
}

#[test]
fn empty_skills_glob_list_is_rejected_by_discovery() {
    let config: Config = toml::from_str(SKILLS_GLOB_EMPTY_CONFIG_TOML).expect("parse");
    let root = build_fixture_path(FIXTURE_TREE_PATH);
    let error = discover(&root, &config).expect_err("empty skills_glob list must fail");
    assert!(error.to_string().contains(EMPTY_SKILLS_GLOBS_MESSAGE));
}

#[test]
fn multi_glob_skills_glob_list_is_rejected_by_discovery() {
    let config: Config = toml::from_str(SKILLS_GLOB_LIST_CONFIG_TOML).expect("parse");
    let root = build_fixture_path(FIXTURE_TREE_PATH);
    let error = discover(&root, &config).expect_err("multiple skills_glob entries must fail");
    assert!(error.to_string().contains(MULTIPLE_SKILLS_GLOBS_MESSAGE));
}
