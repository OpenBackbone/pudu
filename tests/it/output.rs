//! Tests for finding grouping, sorting and rendering.

use crate::common::constant::{
    OUTPUT_FIRST_ID, OUTPUT_ID_ERROR_DUPLICATE_NONE, OUTPUT_ID_HIGH_GROUP_HIGH,
    OUTPUT_ID_HIGH_GROUP_LOW, OUTPUT_ID_WARNING_AGENTS_B, OUTPUT_ID_WARNING_AGENTS_C,
    OUTPUT_ID_WARNING_DUPLICATE_NONE, OUTPUT_ID_WARNING_NAMES_NONE, OUTPUT_ID_WARNING_SKILL_A2,
    OUTPUT_ID_WARNING_SKILL_A5, OUTPUT_ID_WARNING_SKILL_B, OUTPUT_LEFT_EXCERPT, OUTPUT_PATH_A,
    OUTPUT_PATH_B, OUTPUT_PATH_C, OUTPUT_PATH_D, OUTPUT_PATH_RIGHT, OUTPUT_PATH_Z,
    OUTPUT_RIGHT_EXCERPT, OUTPUT_SCORE_FIRST, OUTPUT_SCORE_HIGH, OUTPUT_SCORE_LOW,
    OUTPUT_SCORE_MIDDLE, OUTPUT_SCORE_SECOND, OUTPUT_SECOND_ID,
};
use pudu::check::Analysis;
use pudu::constant::{
    COLUMN_GAP, FINDING_ID_LABEL, GROUP_INDENT, GROUP_MATCH_COUNT_PREFIX, GROUP_MATCH_COUNT_SUFFIX,
    GROUP_SCORE_PREFIX, GROUP_SCORE_SUFFIX, LOCATION_SEPARATOR, PAIR_ARROW,
    RULE_AGENTS_RESTATES_SKILL, RULE_DUPLICATE, RULE_NAMES_OWN_SKILL, RULE_REPEATED_IN_SKILLS,
    SCORE_DECIMALS, SEVERITY_ERROR_LABEL, SEVERITY_WARNING_LABEL,
};
use pudu::discovery::Scope;
use pudu::output::build_text_report;
use pudu::report::{Finding, Location, Severity};
use pudu::style::Painter;

fn build_location(path: &str, line: usize) -> Location {
    Location {
        path: path.to_string(),
        line,
    }
}

fn build_finding(
    severity: Severity,
    rule: &'static str,
    score: Option<f32>,
    left: Location,
    right: Location,
    id: &str,
) -> Finding {
    Finding {
        id: id.to_string(),
        rule,
        severity,
        score,
        left,
        right,
        left_excerpt: OUTPUT_LEFT_EXCERPT.to_string(),
        right_excerpt: OUTPUT_RIGHT_EXCERPT.to_string(),
    }
}

fn build_analysis(findings: Vec<Finding>) -> Analysis {
    Analysis {
        findings,
        scope: Scope::default(),
        files: 0,
        blocks: 0,
        embedded_blocks: 0,
    }
}

#[test]
fn grouped_scored_match_renders_score_column_before_right_location() {
    let findings = vec![
        build_finding(
            Severity::Warning,
            RULE_AGENTS_RESTATES_SKILL,
            Some(OUTPUT_SCORE_FIRST),
            build_location(OUTPUT_PATH_A, 3),
            build_location(OUTPUT_PATH_B, 7),
            OUTPUT_FIRST_ID,
        ),
        build_finding(
            Severity::Warning,
            RULE_AGENTS_RESTATES_SKILL,
            Some(OUTPUT_SCORE_SECOND),
            build_location(OUTPUT_PATH_A, 3),
            build_location(OUTPUT_PATH_C, 9),
            OUTPUT_SECOND_ID,
        ),
    ];
    let analysis = build_analysis(findings);
    let report = build_text_report(&analysis, &Painter::new(false));
    let lines: Vec<&str> = report.lines().collect();
    let header = format!(
        "{SEVERITY_WARNING_LABEL}{COLUMN_GAP}{RULE_AGENTS_RESTATES_SKILL}{COLUMN_GAP}{OUTPUT_PATH_A}{LOCATION_SEPARATOR}3{COLUMN_GAP}{GROUP_MATCH_COUNT_PREFIX}2{GROUP_MATCH_COUNT_SUFFIX}"
    );
    assert_eq!(lines[0], header);
    let score_text = format!("{OUTPUT_SCORE_FIRST:.SCORE_DECIMALS$}");
    let right = format!("{OUTPUT_PATH_B}{LOCATION_SEPARATOR}7");
    let expected = format!(
        "{GROUP_INDENT}{GROUP_SCORE_PREFIX}{score_text}{GROUP_SCORE_SUFFIX}{COLUMN_GAP}{right}{COLUMN_GAP}{FINDING_ID_LABEL}{OUTPUT_FIRST_ID}"
    );
    assert_eq!(lines[2], expected);
}

#[test]
fn groups_sort_by_severity_highest_score_rule_path_and_line() {
    let findings = vec![
        build_finding(
            Severity::Warning,
            RULE_NAMES_OWN_SKILL,
            Some(OUTPUT_SCORE_LOW),
            build_location(OUTPUT_PATH_D, 1),
            build_location(OUTPUT_PATH_RIGHT, 1),
            OUTPUT_ID_HIGH_GROUP_LOW,
        ),
        build_finding(
            Severity::Warning,
            RULE_AGENTS_RESTATES_SKILL,
            Some(OUTPUT_SCORE_SECOND),
            build_location(OUTPUT_PATH_B, 1),
            build_location(OUTPUT_PATH_RIGHT, 1),
            OUTPUT_ID_WARNING_AGENTS_B,
        ),
        build_finding(
            Severity::Warning,
            RULE_DUPLICATE,
            None,
            build_location(OUTPUT_PATH_A, 1),
            build_location(OUTPUT_PATH_RIGHT, 1),
            OUTPUT_ID_WARNING_DUPLICATE_NONE,
        ),
        build_finding(
            Severity::Warning,
            RULE_NAMES_OWN_SKILL,
            Some(OUTPUT_SCORE_HIGH),
            build_location(OUTPUT_PATH_D, 1),
            build_location(OUTPUT_PATH_RIGHT, 1),
            OUTPUT_ID_HIGH_GROUP_HIGH,
        ),
        build_finding(
            Severity::Warning,
            RULE_REPEATED_IN_SKILLS,
            Some(OUTPUT_SCORE_MIDDLE),
            build_location(OUTPUT_PATH_B, 1),
            build_location(OUTPUT_PATH_RIGHT, 1),
            OUTPUT_ID_WARNING_SKILL_B,
        ),
        build_finding(
            Severity::Warning,
            RULE_REPEATED_IN_SKILLS,
            Some(OUTPUT_SCORE_MIDDLE),
            build_location(OUTPUT_PATH_A, 5),
            build_location(OUTPUT_PATH_RIGHT, 1),
            OUTPUT_ID_WARNING_SKILL_A5,
        ),
        build_finding(
            Severity::Warning,
            RULE_AGENTS_RESTATES_SKILL,
            Some(OUTPUT_SCORE_MIDDLE),
            build_location(OUTPUT_PATH_C, 2),
            build_location(OUTPUT_PATH_RIGHT, 1),
            OUTPUT_ID_WARNING_AGENTS_C,
        ),
        build_finding(
            Severity::Warning,
            RULE_REPEATED_IN_SKILLS,
            Some(OUTPUT_SCORE_MIDDLE),
            build_location(OUTPUT_PATH_A, 2),
            build_location(OUTPUT_PATH_RIGHT, 1),
            OUTPUT_ID_WARNING_SKILL_A2,
        ),
        build_finding(
            Severity::Error,
            RULE_DUPLICATE,
            None,
            build_location(OUTPUT_PATH_Z, 1),
            build_location(OUTPUT_PATH_RIGHT, 1),
            OUTPUT_ID_ERROR_DUPLICATE_NONE,
        ),
        build_finding(
            Severity::Warning,
            RULE_NAMES_OWN_SKILL,
            None,
            build_location(OUTPUT_PATH_A, 1),
            build_location(OUTPUT_PATH_RIGHT, 1),
            OUTPUT_ID_WARNING_NAMES_NONE,
        ),
    ];
    let analysis = build_analysis(findings);
    let report = build_text_report(&analysis, &Painter::new(false));
    let first_line = report.lines().next().expect("first report line");
    let expected_first_line = format!(
        "{SEVERITY_ERROR_LABEL}{COLUMN_GAP}{RULE_DUPLICATE}{COLUMN_GAP}{OUTPUT_PATH_Z}{LOCATION_SEPARATOR}1{PAIR_ARROW}{OUTPUT_PATH_RIGHT}{LOCATION_SEPARATOR}1{COLUMN_GAP}{FINDING_ID_LABEL}{OUTPUT_ID_ERROR_DUPLICATE_NONE}"
    );
    assert_eq!(first_line, expected_first_line);
    let ids: Vec<&str> = report
        .lines()
        .filter_map(|line| line.split_once(FINDING_ID_LABEL).map(|(_, id)| id))
        .collect();
    let expected_ids = vec![
        OUTPUT_ID_ERROR_DUPLICATE_NONE,
        OUTPUT_ID_HIGH_GROUP_LOW,
        OUTPUT_ID_HIGH_GROUP_HIGH,
        OUTPUT_ID_WARNING_AGENTS_C,
        OUTPUT_ID_WARNING_SKILL_A2,
        OUTPUT_ID_WARNING_SKILL_A5,
        OUTPUT_ID_WARNING_SKILL_B,
        OUTPUT_ID_WARNING_AGENTS_B,
        OUTPUT_ID_WARNING_DUPLICATE_NONE,
        OUTPUT_ID_WARNING_NAMES_NONE,
    ];
    assert_eq!(ids, expected_ids);
}
