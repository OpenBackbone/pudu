//! Tests for skill ownership discovery.

mod common;

use common::constant::FIXTURE_TREE_PATH;
use pudu::config::Config;
use pudu::constant::DEFAULT_SKILLS_GLOB;
use pudu::discovery::{build_matcher, discover};
use std::path::Path;

#[test]
fn fixture_tree_assigns_skills_to_same_level_units() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE_TREE_PATH);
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
