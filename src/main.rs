//! Command-line entry point of pudu.

use clap::{Args, Parser, Subcommand, ValueEnum};
use pudu::check::{Analysis, analyze};
use pudu::config::{self, AllowEntry, Config};
use pudu::constant::{
    ALLOW_EXISTS_PREFIX, ALLOW_WROTE_CONNECTOR, ALLOW_WROTE_PREFIX, BLOCKS_LABEL,
    CANNOT_ENCODE_JSON_MESSAGE, CLI_ABOUT, COLUMN_GAP, CONFIG_FILE_NAME, EMBEDDED_LABEL,
    ERROR_PREFIX, ERRORS_LABEL, EXCERPT_INDENT, EXIT_ERROR, EXIT_FINDINGS, EXIT_OK, FILES_LABEL,
    FINDING_ID_LABEL, GROUP_INDENT, GROUP_MATCH_COUNT_PREFIX, GROUP_MATCH_COUNT_SUFFIX,
    GROUP_SCORE_PREFIX, GROUP_SCORE_SUFFIX, INIT_WROTE_PREFIX, LOCATION_SEPARATOR, PACKAGE_NAME,
    PAIR_ARROW, PATH_ARGUMENT_NAME, ROOT_DISPLAY, SCOPE_ORPHANS_HEADER, SCOPE_UNITS_HEADER,
    SCORE_DECIMALS, SEVERITY_ERROR_LABEL, SEVERITY_WARNING_LABEL, SKILL_INDENT, STYLE_DIM,
    STYLE_ERROR, STYLE_HEADER, STYLE_ORPHAN, STYLE_PATH, STYLE_RULE, STYLE_SCORE, STYLE_SUCCESS,
    STYLE_WARNING, UNIT_INDENT, WARNINGS_LABEL,
};
use pudu::discovery::{Scope, discover};
use pudu::report::{Finding, Severity};
use pudu::style::{ColorMode, Painter};
use serde::Serialize;
use std::cmp::Ordering;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Format of check output.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, ValueEnum)]
enum Format {
    /// Lines for people and terminals.
    #[default]
    Text,
    /// One JSON object for tools.
    Json,
}

/// Arguments of `pudu check`, also accepted without the subcommand.
#[derive(Debug, Clone, Args)]
struct CheckArgs {
    /// Directory to check; defaults to the current directory.
    #[arg(value_name = PATH_ARGUMENT_NAME, default_value = ROOT_DISPLAY)]
    path: PathBuf,
    /// Configuration file; defaults to PATH/pudu.toml when present.
    #[arg(long)]
    config: Option<PathBuf>,
    /// Output format.
    #[arg(long, value_enum, default_value_t = Format::default())]
    format: Format,
    /// Skip the embedding checks.
    #[arg(long)]
    no_embed: bool,
    /// Treat warnings as failures.
    #[arg(long)]
    deny_warnings: bool,
}

#[derive(Debug, Parser)]
#[command(name = PACKAGE_NAME, version, about = CLI_ABOUT)]
#[command(args_conflicts_with_subcommands = true)]
struct Cli {
    /// Check a directory; same as `pudu check`.
    #[command(flatten)]
    check: CheckArgs,
    /// Subcommand to run.
    #[command(subcommand)]
    command: Option<Command>,
    /// When to color human-readable output.
    #[arg(long, global = true, value_enum, default_value_t = ColorMode::default())]
    color: ColorMode,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Check a directory for duplicate and restated rules.
    Check(CheckArgs),
    /// Print the units, their owned skills and the orphan skills.
    Scope {
        /// Directory to inspect; defaults to the current directory.
        #[arg(value_name = PATH_ARGUMENT_NAME, default_value = ROOT_DISPLAY)]
        path: PathBuf,
    },
    /// Write the default pudu.toml.
    Init {
        /// Directory to write pudu.toml into.
        #[arg(value_name = PATH_ARGUMENT_NAME, default_value = ROOT_DISPLAY)]
        path: PathBuf,
        /// Replace an existing pudu.toml.
        #[arg(long)]
        force: bool,
    },
    /// Accept a semantic finding in pudu.toml.
    Allow {
        /// Finding id printed by check.
        id: String,
        /// Why the pair is accepted.
        #[arg(long)]
        reason: String,
        /// Directory whose pudu.toml is edited.
        #[arg(long, default_value = ROOT_DISPLAY)]
        path: PathBuf,
    },
}

#[derive(Debug, Serialize)]
struct Summary {
    errors: usize,
    warnings: usize,
    files: usize,
    blocks: usize,
    embedded_blocks: usize,
}

#[derive(Debug, Serialize)]
struct JsonReport<'a> {
    findings: &'a [Finding],
    summary: &'a Summary,
}

fn build_summary(analysis: &Analysis) -> Summary {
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

/// Findings that share a header key, in the order they were reported.
struct FindingGroup<'a> {
    severity: Severity,
    rule: &'static str,
    left_path: &'a str,
    left_line: usize,
    findings: Vec<&'a Finding>,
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

/// Groups findings by severity, rule and first location in current order.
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

/// Prints one finding as its pair line and both excerpts.
fn print_finding(finding: &Finding, painter: &Painter) {
    for line in build_finding_lines(finding, painter) {
        println!("{line}");
    }
}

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

/// Prints a finding group header, shared excerpt and its indented matches.
fn print_finding_group(group: &FindingGroup<'_>, painter: &Painter) {
    for line in build_finding_group_lines(group, painter) {
        println!("{line}");
    }
}

fn print_text_findings(findings: &[Finding], summary: &Summary, painter: &Painter) {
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
        "{} {ERRORS_LABEL}, {} {WARNINGS_LABEL} ({} {FILES_LABEL}, {} {BLOCKS_LABEL}, {} {EMBEDDED_LABEL})",
        summary.errors, summary.warnings, summary.files, summary.blocks, summary.embedded_blocks
    );
}

fn print_json(analysis: &Analysis, summary: &Summary) -> Result<(), serde_json::Error> {
    let report = JsonReport {
        findings: &analysis.findings,
        summary,
    };
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

fn print_json_error(error: &serde_json::Error, painter: &Painter) {
    let prefix = painter.paint(STYLE_ERROR, ERROR_PREFIX);
    eprintln!("{prefix}{CANNOT_ENCODE_JSON_MESSAGE}{error}");
}

fn run_check(args: &CheckArgs, output: &Painter, errors: &Painter) -> Result<u8, pudu::Error> {
    let root = &args.path;
    let config = config::load(root, args.config.as_deref())?;
    let analysis = analyze(root, &config, !args.no_embed)?;
    let summary = build_summary(&analysis);
    match args.format {
        Format::Text => print_text_findings(&analysis.findings, &summary, output),
        Format::Json => {
            if let Err(error) = print_json(&analysis, &summary) {
                print_json_error(&error, errors);
                return Ok(EXIT_ERROR);
            }
        }
    }
    let failed = summary.errors > 0 || (args.deny_warnings && summary.warnings > 0);
    Ok(if failed { EXIT_FINDINGS } else { EXIT_OK })
}

fn print_scope(scope: &Scope, painter: &Painter) {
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

fn run_scope(path: &Path, painter: &Painter) -> Result<u8, pudu::Error> {
    let config = config::load(path, None)?;
    let scope = discover(path, &config)?;
    print_scope(&scope, painter);
    Ok(EXIT_OK)
}

fn run_init(path: &Path, force: bool, painter: &Painter) -> Result<u8, pudu::Error> {
    let target = path.join(CONFIG_FILE_NAME);
    config::write(&target, &Config::default(), force)?;
    let message = format!("{INIT_WROTE_PREFIX}{}", target.display());
    println!("{}", painter.paint(STYLE_SUCCESS, &message));
    Ok(EXIT_OK)
}

fn run_allow(path: &Path, id: &str, reason: &str, painter: &Painter) -> Result<u8, pudu::Error> {
    let target = path.join(CONFIG_FILE_NAME);
    let mut config = config::load(path, None)?;
    if config.allow.iter().any(|entry| entry.id == id) {
        let message = format!("{ALLOW_EXISTS_PREFIX}{id}");
        println!("{}", painter.paint(STYLE_WARNING, &message));
        return Ok(EXIT_OK);
    }
    config.allow.push(AllowEntry {
        id: id.to_string(),
        reason: reason.to_string(),
    });
    config::write(&target, &config, true)?;
    let message = format!(
        "{ALLOW_WROTE_PREFIX}{id}{ALLOW_WROTE_CONNECTOR}{}",
        target.display()
    );
    println!("{}", painter.paint(STYLE_SUCCESS, &message));
    Ok(EXIT_OK)
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let output = Painter::for_stdout(cli.color);
    let errors = Painter::for_stderr(cli.color);
    let result = match cli.command {
        Some(Command::Check(args)) => run_check(&args, &output, &errors),
        Some(Command::Scope { path }) => run_scope(&path, &output),
        Some(Command::Init { path, force }) => run_init(&path, force, &output),
        Some(Command::Allow { id, reason, path }) => run_allow(&path, &id, &reason, &output),
        None => run_check(&cli.check, &output, &errors),
    };
    match result {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            eprintln!("{}{error}", errors.paint(STYLE_ERROR, ERROR_PREFIX));
            ExitCode::from(EXIT_ERROR)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pudu::constant::{
        RULE_AGENTS_RESTATES_SKILL, RULE_DUPLICATE, RULE_NAMES_OWN_SKILL, RULE_REPEATED_IN_SKILLS,
    };
    use pudu::report::Location;

    /// Summary of one group used to assert the text output order.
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
            left_excerpt: "left excerpt".to_string(),
            right_excerpt: "right excerpt".to_string(),
        }
    }

    #[test]
    fn grouped_scored_match_renders_score_column_before_right_location() {
        let findings = vec![
            build_finding(
                Severity::Warning,
                RULE_AGENTS_RESTATES_SKILL,
                Some(0.85),
                build_location("a.md", 3),
                build_location("b.md", 7),
                "first-id",
            ),
            build_finding(
                Severity::Warning,
                RULE_AGENTS_RESTATES_SKILL,
                Some(0.80),
                build_location("a.md", 3),
                build_location("c.md", 9),
                "second-id",
            ),
        ];
        let groups = build_finding_groups(&findings);
        assert_eq!(groups.len(), 1);
        let lines = build_finding_group_lines(&groups[0], &Painter::new(false));
        let score_value = 0.85_f32;
        let score_text = format!("{score_value:.SCORE_DECIMALS$}");
        let right = format!("b.md{LOCATION_SEPARATOR}7");
        let expected = format!(
            "{GROUP_INDENT}{GROUP_SCORE_PREFIX}{score_text}{GROUP_SCORE_SUFFIX}{COLUMN_GAP}{right}{COLUMN_GAP}{FINDING_ID_LABEL}first-id"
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
                build_location("d.md", 1),
                build_location("r.md", 1),
                "high-group-low",
            ),
            build_finding(
                Severity::Warning,
                RULE_AGENTS_RESTATES_SKILL,
                Some(0.80),
                build_location("b.md", 1),
                build_location("r.md", 1),
                "warning-agents-b",
            ),
            build_finding(
                Severity::Warning,
                RULE_DUPLICATE,
                None,
                build_location("a.md", 1),
                build_location("r.md", 1),
                "warning-dup-none",
            ),
            build_finding(
                Severity::Warning,
                RULE_NAMES_OWN_SKILL,
                Some(0.95),
                build_location("d.md", 1),
                build_location("r.md", 1),
                "high-group-high",
            ),
            build_finding(
                Severity::Warning,
                RULE_REPEATED_IN_SKILLS,
                Some(0.90),
                build_location("b.md", 1),
                build_location("r.md", 1),
                "warning-skill-b",
            ),
            build_finding(
                Severity::Warning,
                RULE_REPEATED_IN_SKILLS,
                Some(0.90),
                build_location("a.md", 5),
                build_location("r.md", 1),
                "warning-skill-a5",
            ),
            build_finding(
                Severity::Warning,
                RULE_AGENTS_RESTATES_SKILL,
                Some(0.90),
                build_location("c.md", 2),
                build_location("r.md", 1),
                "warning-agents-c",
            ),
            build_finding(
                Severity::Warning,
                RULE_REPEATED_IN_SKILLS,
                Some(0.90),
                build_location("a.md", 2),
                build_location("r.md", 1),
                "warning-skill-a2",
            ),
            build_finding(
                Severity::Error,
                RULE_DUPLICATE,
                None,
                build_location("z.md", 1),
                build_location("r.md", 1),
                "error-dup-none",
            ),
            build_finding(
                Severity::Warning,
                RULE_NAMES_OWN_SKILL,
                None,
                build_location("a.md", 1),
                build_location("r.md", 1),
                "warning-names-none",
            ),
        ];
        let groups = build_finding_groups(&findings);
        let actual: Vec<GroupSummary<'_>> = groups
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
            .collect();
        let expected = vec![
            (Severity::Error, None, RULE_DUPLICATE, "z.md", 1, 1),
            (
                Severity::Warning,
                Some(0.95),
                RULE_NAMES_OWN_SKILL,
                "d.md",
                1,
                2,
            ),
            (
                Severity::Warning,
                Some(0.90),
                RULE_AGENTS_RESTATES_SKILL,
                "c.md",
                2,
                1,
            ),
            (
                Severity::Warning,
                Some(0.90),
                RULE_REPEATED_IN_SKILLS,
                "a.md",
                2,
                1,
            ),
            (
                Severity::Warning,
                Some(0.90),
                RULE_REPEATED_IN_SKILLS,
                "a.md",
                5,
                1,
            ),
            (
                Severity::Warning,
                Some(0.90),
                RULE_REPEATED_IN_SKILLS,
                "b.md",
                1,
                1,
            ),
            (
                Severity::Warning,
                Some(0.80),
                RULE_AGENTS_RESTATES_SKILL,
                "b.md",
                1,
                1,
            ),
            (Severity::Warning, None, RULE_DUPLICATE, "a.md", 1, 1),
            (Severity::Warning, None, RULE_NAMES_OWN_SKILL, "a.md", 1, 1),
        ];
        assert_eq!(actual, expected);
    }
}
