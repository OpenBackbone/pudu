//! Text and JSON rendering of check results.

use crate::check::Analysis;
use crate::constant::{
    BLOCKS_LABEL, CANNOT_ENCODE_JSON_MESSAGE, COLUMN_GAP, EMBEDDED_LABEL, ERROR_PREFIX,
    ERRORS_LABEL, EXCERPT_INDENT, FILES_LABEL, FINDING_ID_LABEL, GROUP_INDENT,
    GROUP_MATCH_COUNT_PREFIX, GROUP_MATCH_COUNT_SUFFIX, GROUP_SCORE_PREFIX, GROUP_SCORE_SUFFIX,
    LOCATION_SEPARATOR, MATCH_KIND_EXACT_LABEL, MATCH_KIND_NEAR_DUPLICATE_LABEL,
    MATCH_KIND_PHRASE_LABEL, MATCH_KIND_SEMANTIC_LABEL, MATCHES_LABEL, PAIR_ARROW,
    SCOPE_ORPHANS_HEADER, SCOPE_UNITS_HEADER, SCORE_DECIMALS, SEVERITY_ERROR_LABEL,
    SEVERITY_WARNING_LABEL, SKILL_INDENT, SPACE, STYLE_DIM, STYLE_ERROR, STYLE_HEADER,
    STYLE_ORPHAN, STYLE_PATH, STYLE_RULE, STYLE_SCORE, STYLE_WARNING, SUMMARY_DETAIL_PREFIX,
    SUMMARY_DETAIL_SUFFIX, SUMMARY_LIST_SEPARATOR, UNIT_INDENT, WARNINGS_LABEL,
};
use crate::discovery::Scope;
use crate::query::{MatchKind, QueryMatch, QueryResult};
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

/// Findings that share severity, rule and first location, printed under one header.
struct FindingGroup<'a> {
    severity: Severity,
    rule: &'static str,
    left_path: &'a str,
    left_line: usize,
    findings: Vec<&'a Finding>,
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
fn get_group_score(group: &FindingGroup<'_>) -> Option<f32> {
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
fn build_finding_groups(findings: &[Finding]) -> Vec<FindingGroup<'_>> {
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

/// Builds the header, shared excerpt and indented matches of a finding group.
fn build_finding_group_lines(group: &FindingGroup<'_>, painter: &Painter) -> Vec<String> {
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

/// Builds the file, block and embedded count part of a summary line.
fn build_summary_counts(files: usize, blocks: usize, embedded_blocks: usize) -> String {
    format!(
        "{}{SPACE}{FILES_LABEL}{SUMMARY_LIST_SEPARATOR}{}{SPACE}{BLOCKS_LABEL}{SUMMARY_LIST_SEPARATOR}{}{SPACE}{EMBEDDED_LABEL}{SUMMARY_DETAIL_SUFFIX}",
        files, blocks, embedded_blocks
    )
}

fn build_summary_line(summary: &Summary) -> String {
    format!(
        "{}{SPACE}{ERRORS_LABEL}{SUMMARY_LIST_SEPARATOR}{}{SPACE}{WARNINGS_LABEL}{SUMMARY_DETAIL_PREFIX}{}",
        summary.errors,
        summary.warnings,
        build_summary_counts(summary.files, summary.blocks, summary.embedded_blocks)
    )
}

/// Joins report lines with a blank separator before the summary line.
fn join_report_lines(mut lines: Vec<String>, summary_line: String) -> String {
    if !lines.is_empty() {
        lines.push(String::new());
    }
    lines.push(summary_line);
    let mut report = lines.join("\n");
    report.push('\n');
    report
}

/// Builds the grouped text report with its summary line.
pub fn build_text_report(analysis: &Analysis, painter: &Painter) -> String {
    let summary = build_summary(analysis);
    let mut lines = Vec::new();
    for group in build_finding_groups(&analysis.findings) {
        match group.findings.as_slice() {
            [finding] => lines.extend(build_finding_lines(finding, painter)),
            _ => lines.extend(build_finding_group_lines(&group, painter)),
        }
    }
    join_report_lines(lines, build_summary_line(&summary))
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

/// Counts shown in the query summary line and JSON report.
#[derive(Debug, Serialize)]
struct QuerySummary {
    /// Number of matching blocks.
    matches: usize,
    /// Number of files searched.
    files: usize,
    /// Number of blocks examined.
    blocks: usize,
    /// Number of blocks embedded.
    embedded_blocks: usize,
}

/// JSON report of a query search.
#[derive(Debug, Serialize)]
struct QueryJsonReport<'a> {
    /// The query text.
    query: &'a str,
    /// Matching blocks in result order.
    matches: &'a [QueryMatch],
    /// Counts of the search.
    summary: QuerySummary,
}

/// Returns the text label of a match kind.
fn get_match_kind_label(kind: MatchKind) -> &'static str {
    match kind {
        MatchKind::Exact => MATCH_KIND_EXACT_LABEL,
        MatchKind::Phrase => MATCH_KIND_PHRASE_LABEL,
        MatchKind::NearDuplicate => MATCH_KIND_NEAR_DUPLICATE_LABEL,
        MatchKind::Semantic => MATCH_KIND_SEMANTIC_LABEL,
    }
}

/// Builds the lines of one query match: its header and its excerpt.
fn build_query_match_lines(query_match: &QueryMatch, painter: &Painter) -> Vec<String> {
    let score = build_score_text(query_match.score, painter);
    let kind = painter.paint(STYLE_RULE, get_match_kind_label(query_match.kind));
    let location = build_location_text(
        &query_match.location.path,
        query_match.location.line,
        painter,
    );
    let excerpt = painter.paint(STYLE_DIM, &query_match.excerpt);
    vec![
        format!("{score}{COLUMN_GAP}{kind}{COLUMN_GAP}{location}"),
        format!("{EXCERPT_INDENT}{excerpt}"),
    ]
}

/// Builds the query text summary line with match and block counts.
fn build_query_summary_line(result: &QueryResult) -> String {
    format!(
        "{}{SPACE}{MATCHES_LABEL}{SUMMARY_DETAIL_PREFIX}{}",
        result.matches.len(),
        build_summary_counts(result.files, result.blocks, result.embedded_blocks)
    )
}

/// Builds the text report for a query search.
pub fn build_query_text_report(result: &QueryResult, painter: &Painter) -> String {
    let mut lines = Vec::new();
    for query_match in &result.matches {
        lines.extend(build_query_match_lines(query_match, painter));
    }
    join_report_lines(lines, build_query_summary_line(result))
}

/// Prints the JSON result of a query search followed by a newline.
pub(crate) fn print_query_json(result: &QueryResult) -> Result<(), serde_json::Error> {
    let report = QueryJsonReport {
        query: &result.query,
        matches: &result.matches,
        summary: QuerySummary {
            matches: result.matches.len(),
            files: result.files,
            blocks: result.blocks,
            embedded_blocks: result.embedded_blocks,
        },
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
