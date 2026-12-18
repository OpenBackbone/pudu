//! Tests for finding grouping, sorting and rendering.

use crate::common::constant::{
    OUTPUT_FIRST_ID, OUTPUT_ID_ERROR_DUPLICATE_NONE, OUTPUT_ID_HIGH_GROUP_HIGH,
    OUTPUT_ID_HIGH_GROUP_LOW, OUTPUT_ID_WARNING_AGENTS_B, OUTPUT_ID_WARNING_AGENTS_C,
    OUTPUT_ID_WARNING_DUPLICATE_NONE, OUTPUT_ID_WARNING_NAMES_NONE, OUTPUT_ID_WARNING_SKILL_A2,
    OUTPUT_ID_WARNING_SKILL_A5, OUTPUT_ID_WARNING_SKILL_B, OUTPUT_LEFT_EXCERPT, OUTPUT_PATH_A,
    OUTPUT_PATH_B, OUTPUT_PATH_C, OUTPUT_PATH_D, OUTPUT_PATH_RIGHT, OUTPUT_PATH_Z,
    OUTPUT_RIGHT_EXCERPT, OUTPUT_SECOND_ID,
};
use pudu::constant::{
    COLUMN_GAP, FINDING_ID_LABEL, GROUP_INDENT, GROUP_SCORE_PREFIX, GROUP_SCORE_SUFFIX,
    LOCATION_SEPARATOR, RULE_AGENTS_RESTATES_SKILL, RULE_DUPLICATE, RULE_NAMES_OWN_SKILL,
    RULE_REPEATED_IN_SKILLS, SCORE_DECIMALS,
};
use pudu::output::{
    FindingGroup, build_finding_group_lines, build_finding_groups, get_group_score,
};
use pudu::report::{Finding, Location, Severity};
use pudu::style::Painter;

type GroupSummary<'a> = (Severity, Option<f32>, &'static str, &'a str, usize, usize);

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

fn summarize_groups<'a>(groups: &'a [FindingGroup<'a>]) -> Vec<GroupSummary<'a>> {
    groups
        .iter()
        .map(|group| {
            (
                group.severity,
                get_group_score(group),
                group.rule,
                group.left_path,
                group.left_line,
                group.findings.len(),
            )
        })
        .collect()
}

#[test]
fn grouped_scored_match_renders_score_column_before_right_location() {
    let findings = vec![
        build_finding(
            Severity::Warning,
            RULE_AGENTS_RESTATES_SKILL,
            Some(0.85),
            build_location(OUTPUT_PATH_A, 3),
            build_location(OUTPUT_PATH_B, 7),
            OUTPUT_FIRST_ID,
        ),
        build_finding(
            Severity::Warning,
            RULE_AGENTS_RESTATES_SKILL,
            Some(0.80),
            build_location(OUTPUT_PATH_A, 3),
            build_location(OUTPUT_PATH_C, 9),
            OUTPUT_SECOND_ID,
        ),
    ];
    let groups = build_finding_groups(&findings);
    assert_eq!(groups.len(), 1);
    let lines = build_finding_group_lines(&groups[0], &Painter::new(false));
    let score_value = 0.85_f32;
    let score_text = format!("{score_value:.SCORE_DECIMALS$}");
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
            Some(0.70),
            build_location(OUTPUT_PATH_D, 1),
            build_location(OUTPUT_PATH_RIGHT, 1),
            OUTPUT_ID_HIGH_GROUP_LOW,
        ),
        build_finding(
            Severity::Warning,
            RULE_AGENTS_RESTATES_SKILL,
            Some(0.80),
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
            Some(0.95),
            build_location(OUTPUT_PATH_D, 1),
            build_location(OUTPUT_PATH_RIGHT, 1),
            OUTPUT_ID_HIGH_GROUP_HIGH,
        ),
        build_finding(
            Severity::Warning,
            RULE_REPEATED_IN_SKILLS,
            Some(0.90),
            build_location(OUTPUT_PATH_B, 1),
            build_location(OUTPUT_PATH_RIGHT, 1),
            OUTPUT_ID_WARNING_SKILL_B,
        ),
        build_finding(
            Severity::Warning,
            RULE_REPEATED_IN_SKILLS,
            Some(0.90),
            build_location(OUTPUT_PATH_A, 5),
            build_location(OUTPUT_PATH_RIGHT, 1),
            OUTPUT_ID_WARNING_SKILL_A5,
        ),
        build_finding(
            Severity::Warning,
            RULE_AGENTS_RESTATES_SKILL,
            Some(0.90),
            build_location(OUTPUT_PATH_C, 2),
            build_location(OUTPUT_PATH_RIGHT, 1),
            OUTPUT_ID_WARNING_AGENTS_C,
        ),
        build_finding(
            Severity::Warning,
            RULE_REPEATED_IN_SKILLS,
            Some(0.90),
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
    let groups = build_finding_groups(&findings);
    let actual = summarize_groups(&groups);
    let expected = vec![
        (Severity::Error, None, RULE_DUPLICATE, OUTPUT_PATH_Z, 1, 1),
        (
            Severity::Warning,
            Some(0.95),
            RULE_NAMES_OWN_SKILL,
            OUTPUT_PATH_D,
            1,
            2,
        ),
        (
            Severity::Warning,
            Some(0.90),
            RULE_AGENTS_RESTATES_SKILL,
            OUTPUT_PATH_C,
            2,
            1,
        ),
        (
            Severity::Warning,
            Some(0.90),
            RULE_REPEATED_IN_SKILLS,
            OUTPUT_PATH_A,
            2,
            1,
        ),
        (
            Severity::Warning,
            Some(0.90),
            RULE_REPEATED_IN_SKILLS,
            OUTPUT_PATH_A,
            5,
            1,
        ),
        (
            Severity::Warning,
            Some(0.90),
            RULE_REPEATED_IN_SKILLS,
            OUTPUT_PATH_B,
            1,
            1,
        ),
        (
            Severity::Warning,
            Some(0.80),
            RULE_AGENTS_RESTATES_SKILL,
            OUTPUT_PATH_B,
            1,
            1,
        ),
        (Severity::Warning, None, RULE_DUPLICATE, OUTPUT_PATH_A, 1, 1),
        (
            Severity::Warning,
            None,
            RULE_NAMES_OWN_SKILL,
            OUTPUT_PATH_A,
            1,
            1,
        ),
    ];
    assert_eq!(actual, expected);
}
