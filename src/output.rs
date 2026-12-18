//! Text and JSON rendering of check results.

use crate::check::Analysis;
use crate::constant::{
    BLOCKS_LABEL, CANNOT_ENCODE_JSON_MESSAGE, COLUMN_GAP, EMBEDDED_LABEL, ERROR_PREFIX,
    ERRORS_LABEL, EXCERPT_INDENT, FILES_LABEL, FINDING_ID_LABEL, GROUP_INDENT,
    GROUP_MATCH_COUNT_PREFIX, GROUP_MATCH_COUNT_SUFFIX, GROUP_SCORE_PREFIX, GROUP_SCORE_SUFFIX,
    LOCATION_SEPARATOR, PAIR_ARROW, SCOPE_ORPHANS_HEADER, SCOPE_UNITS_HEADER, SCORE_DECIMALS,
    SEVERITY_ERROR_LABEL, SEVERITY_WARNING_LABEL, SKILL_INDENT, SPACE, STYLE_DIM, STYLE_ERROR,
    STYLE_HEADER, STYLE_ORPHAN, STYLE_PATH, STYLE_RULE, STYLE_SCORE, STYLE_WARNING,
    SUMMARY_DETAIL_PREFIX, SUMMARY_DETAIL_SUFFIX, SUMMARY_LIST_SEPARATOR, UNIT_INDENT,
    WARNINGS_LABEL,
};
use crate::discovery::Scope;
use crate::report::{Finding, Severity};
use crate::style::Painter;
use serde::Serialize;
use std::cmp::Ordering;

/// Counts shown in the summary line and JSON report.
#[derive(Debug, Serialize)]
pub(crate) struct Summary {
    pub(crate) errors: usize,
    pub(crate) warnings: usize,
    pub(crate) files: usize,
    pub(crate) blocks: usize,
    pub(crate) embedded_blocks: usize,
}

#[derive(Debug, Serialize)]
struct JsonReport<'a> {
    findings: &'a [Finding],
    summary: &'a Summary,
}

/// Findings that share a header key, in the order they were reported.
#[derive(Debug)]
pub struct FindingGroup<'a> {
    /// Severity shared by the grouped findings.
    pub severity: Severity,
    /// Rule shared by the grouped findings.
    pub rule: &'static str,
    /// Path of the first location shared by the grouped findings.
    pub left_path: &'a str,
    /// Line of the first location shared by the grouped findings.
    pub left_line: usize,
    /// Grouped findings in their reported order.
    pub findings: Vec<&'a Finding>,
}

/// Builds the error, warning and count summary of an analysis.
pub(crate) fn build_summary(analysis: &Analysis) -> Summary {
    let errors = analysis
        .findings
        .iter()
        .filter(|finding| finding.severity == Severity::Error)
        .count();
    let warnings = analysis.findings.len() - errors;
    Summary {
        errors,
        warnings,
        files: analysis.files,
        blocks: analysis.blocks,
        embedded_blocks: analysis.embedded_blocks,
    }
}

fn build_location_text(path: &str, line: usize, painter: &Painter) -> String {
    let location = format!("{path}{LOCATION_SEPARATOR}{line}");
    painter.paint(STYLE_PATH, &location)
}

/// Checks whether a finding belongs to a group's header key.
fn contains_finding(group: &FindingGroup<'_>, finding: &Finding) -> bool {
    group.severity == finding.severity
        && group.rule == finding.rule
        && group.left_path == finding.left.path
        && group.left_line == finding.left.line
}

/// Returns the highest score in a group, ignoring findings without one.
pub fn get_group_score(group: &FindingGroup<'_>) -> Option<f32> {
    group
        .findings
        .iter()
        .filter_map(|finding| finding.score)
        .max_by(|left, right| left.total_cmp(right))
}

/// Orders higher similarity scores first, with missing scores last.
fn compare_group_scores(left: Option<f32>, right: Option<f32>) -> Ordering {
    match (left, right) {
        (Some(left_score), Some(right_score)) => right_score.total_cmp(&left_score),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

/// Orders groups for text output by severity, score, rule and first location.
fn compare_groups(left: &FindingGroup<'_>, right: &FindingGroup<'_>) -> Ordering {
    left.severity
        .cmp(&right.severity)
        .then_with(|| compare_group_scores(get_group_score(left), get_group_score(right)))
        .then_with(|| left.rule.cmp(right.rule))
        .then_with(|| left.left_path.cmp(right.left_path))
        .then_with(|| left.left_line.cmp(&right.left_line))
}

/// Returns the id shared by every finding in a group, if there is one.
fn get_shared_id<'a>(group: &FindingGroup<'a>) -> Option<&'a str> {
    let first = group.findings.first()?;
    match group.findings.iter().all(|finding| finding.id == first.id) {
        true => Some(first.id.as_str()),
        false => None,
    }
}

/// Groups findings by severity, rule and first location in sorted order.
pub fn build_finding_groups(findings: &[Finding]) -> Vec<FindingGroup<'_>> {
    let mut groups: Vec<FindingGroup<'_>> = Vec::new();
    for finding in findings {
        match groups
            .iter_mut()
            .find(|group| contains_finding(group, finding))
        {
            Some(group) => group.findings.push(finding),
            None => groups.push(FindingGroup {
                severity: finding.severity,
                rule: finding.rule,
                left_path: &finding.left.path,
                left_line: finding.left.line,
                findings: vec![finding],
            }),
        }
    }
    groups.sort_by(|left, right| compare_groups(left, right));
    groups
}

fn build_score_text(value: f32, painter: &Painter) -> String {
    let score_text = format!("{value:.SCORE_DECIMALS$}");
    painter.paint(STYLE_SCORE, &score_text)
}

fn build_finding_lines(finding: &Finding, painter: &Painter) -> Vec<String> {
    let (severity, severity_style) = match finding.severity {
        Severity::Error => (SEVERITY_ERROR_LABEL, STYLE_ERROR),
        Severity::Warning => (SEVERITY_WARNING_LABEL, STYLE_WARNING),
    };
    let severity_text = painter.paint(severity_style, severity);
    let rule_text = painter.paint(STYLE_RULE, finding.rule);
    let score = match finding.score {
        Some(value) => format!("{}{COLUMN_GAP}", build_score_text(value, painter)),
        None => String::new(),
    };
    let left = build_location_text(&finding.left.path, finding.left.line, painter);
    let right = build_location_text(&finding.right.path, finding.right.line, painter);
    let id_label = painter.paint(STYLE_DIM, FINDING_ID_LABEL);
    let id_text = painter.paint(STYLE_DIM, &finding.id);
    vec![
        format!(
            "{severity_text}{COLUMN_GAP}{rule_text}{COLUMN_GAP}{score}{left}{PAIR_ARROW}{right}{COLUMN_GAP}{id_label}{id_text}"
        ),
        format!(
            "{EXCERPT_INDENT}{}",
            painter.paint(STYLE_DIM, &finding.left_excerpt)
        ),
        format!(
            "{EXCERPT_INDENT}{}",
            painter.paint(STYLE_DIM, &finding.right_excerpt)
        ),
    ]
}

/// Prints one finding as its pair line and both excerpts.
fn print_finding(finding: &Finding, painter: &Painter) {
    for line in build_finding_lines(finding, painter) {
        println!("{line}");
    }
}

/// Builds the header, shared excerpt and indented matches of a finding group.
pub fn build_finding_group_lines(group: &FindingGroup<'_>, painter: &Painter) -> Vec<String> {
    let Some(first) = group.findings.first() else {
        return Vec::new();
    };
    let mut lines = Vec::new();
    let (severity, severity_style) = match group.severity {
        Severity::Error => (SEVERITY_ERROR_LABEL, STYLE_ERROR),
        Severity::Warning => (SEVERITY_WARNING_LABEL, STYLE_WARNING),
    };
    let severity_text = painter.paint(severity_style, severity);
    let rule_text = painter.paint(STYLE_RULE, group.rule);
    let left = build_location_text(group.left_path, group.left_line, painter);
    let match_count_text = format!(
        "{GROUP_MATCH_COUNT_PREFIX}{}{GROUP_MATCH_COUNT_SUFFIX}",
        group.findings.len()
    );
    let match_count = painter.paint(STYLE_DIM, &match_count_text);
    let shared_id = get_shared_id(group);
    let id_label = painter.paint(STYLE_DIM, FINDING_ID_LABEL);
    match shared_id {
        Some(id) => {
            let id_text = painter.paint(STYLE_DIM, id);
            lines.push(format!(
                "{severity_text}{COLUMN_GAP}{rule_text}{COLUMN_GAP}{left}{COLUMN_GAP}{match_count}{COLUMN_GAP}{id_label}{id_text}"
            ));
        }
        None => {
            lines.push(format!(
                "{severity_text}{COLUMN_GAP}{rule_text}{COLUMN_GAP}{left}{COLUMN_GAP}{match_count}"
            ));
        }
    }
    lines.push(format!(
        "{EXCERPT_INDENT}{}",
        painter.paint(STYLE_DIM, &first.left_excerpt)
    ));
    for finding in &group.findings {
        let score_prefix = match finding.score {
            Some(value) => format!(
                "{GROUP_SCORE_PREFIX}{}{GROUP_SCORE_SUFFIX}{COLUMN_GAP}",
                build_score_text(value, painter)
            ),
            None => String::new(),
        };
        let right = build_location_text(&finding.right.path, finding.right.line, painter);
        let id_part = match shared_id {
            Some(_) => String::new(),
            None => {
                let id_text = painter.paint(STYLE_DIM, &finding.id);
                format!("{COLUMN_GAP}{id_label}{id_text}")
            }
        };
        lines.push(format!("{GROUP_INDENT}{score_prefix}{right}{id_part}"));
        lines.push(format!(
            "{GROUP_INDENT}{EXCERPT_INDENT}{}",
            painter.paint(STYLE_DIM, &finding.right_excerpt)
        ));
    }
    lines
}

/// Prints a finding group header, shared excerpt and its indented matches.
fn print_finding_group(group: &FindingGroup<'_>, painter: &Painter) {
    for line in build_finding_group_lines(group, painter) {
        println!("{line}");
    }
}

/// Prints all findings in grouped text form followed by the summary line.
pub(crate) fn print_text_findings(findings: &[Finding], summary: &Summary, painter: &Painter) {
    for group in build_finding_groups(findings) {
        match group.findings.as_slice() {
            [finding] => print_finding(finding, painter),
            _ => print_finding_group(&group, painter),
        }
    }
    if !findings.is_empty() {
        println!();
    }
    println!(
        "{}{SPACE}{ERRORS_LABEL}{SUMMARY_LIST_SEPARATOR}{}{SPACE}{WARNINGS_LABEL}{SUMMARY_DETAIL_PREFIX}{}{SPACE}{FILES_LABEL}{SUMMARY_LIST_SEPARATOR}{}{SPACE}{BLOCKS_LABEL}{SUMMARY_LIST_SEPARATOR}{}{SPACE}{EMBEDDED_LABEL}{SUMMARY_DETAIL_SUFFIX}",
        summary.errors, summary.warnings, summary.files, summary.blocks, summary.embedded_blocks
    );
}

/// Prints the JSON report followed by a newline.
pub(crate) fn print_json(analysis: &Analysis, summary: &Summary) -> Result<(), serde_json::Error> {
    let report = JsonReport {
        findings: &analysis.findings,
        summary,
    };
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

/// Prints the error for a JSON report that could not be encoded.
pub(crate) fn print_json_error(error: &serde_json::Error, painter: &Painter) {
    let prefix = painter.paint(STYLE_ERROR, ERROR_PREFIX);
    eprintln!("{prefix}{CANNOT_ENCODE_JSON_MESSAGE}{error}");
}

/// Prints the discovered units, their skills and the orphan skills.
pub(crate) fn print_scope(scope: &Scope, painter: &Painter) {
    println!("{}", painter.paint(STYLE_HEADER, SCOPE_UNITS_HEADER));
    for unit in &scope.units {
        let directory = painter.paint(STYLE_HEADER, &unit.directory);
        let agents = painter.paint(STYLE_PATH, &unit.agents);
        println!("{UNIT_INDENT}{directory}{COLUMN_GAP}{agents}");
        for skill in &unit.skills {
            let id = painter.paint(STYLE_RULE, &skill.id);
            let path = painter.paint(STYLE_DIM, &skill.path);
            println!("{SKILL_INDENT}{id}{COLUMN_GAP}{path}");
        }
    }
    println!("{}", painter.paint(STYLE_HEADER, SCOPE_ORPHANS_HEADER));
    for skill in &scope.orphans {
        let id = painter.paint(STYLE_ORPHAN, &skill.id);
        let path = painter.paint(STYLE_DIM, &skill.path);
        println!("{UNIT_INDENT}{id}{COLUMN_GAP}{path}");
    }
}
