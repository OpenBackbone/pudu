//! Command-line entry point of pudu.

use clap::{Args, Parser, Subcommand, ValueEnum};
use pudu::check::{Analysis, analyze};
use pudu::config::{self, AllowEntry, Config};
use pudu::constant::{
    ALLOW_EXISTS_PREFIX, ALLOW_WROTE_CONNECTOR, ALLOW_WROTE_PREFIX, BLOCKS_LABEL,
    CANNOT_ENCODE_JSON_MESSAGE, CLI_ABOUT, COLUMN_GAP, CONFIG_FILE_NAME, EMBEDDED_LABEL,
    ERROR_PREFIX, ERRORS_LABEL, EXCERPT_INDENT, EXIT_ERROR, EXIT_FINDINGS, EXIT_OK, FILES_LABEL,
    FINDING_ID_LABEL, INIT_WROTE_PREFIX, LOCATION_SEPARATOR, PACKAGE_NAME, PAIR_ARROW,
    PATH_ARGUMENT_NAME, ROOT_DISPLAY, SCOPE_ORPHANS_HEADER, SCOPE_UNITS_HEADER, SCORE_DECIMALS,
    SEVERITY_ERROR_LABEL, SEVERITY_WARNING_LABEL, SKILL_INDENT, STYLE_DIM, STYLE_ERROR,
    STYLE_HEADER, STYLE_ORPHAN, STYLE_PATH, STYLE_RULE, STYLE_SCORE, STYLE_SUCCESS, STYLE_WARNING,
    UNIT_INDENT, WARNINGS_LABEL,
};
use pudu::discovery::{Scope, discover};
use pudu::report::{Finding, Severity};
use pudu::style::{ColorMode, Painter};
use serde::Serialize;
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

fn print_text_findings(findings: &[Finding], summary: &Summary, painter: &Painter) {
    for finding in findings {
        let (severity, severity_style) = match finding.severity {
            Severity::Error => (SEVERITY_ERROR_LABEL, STYLE_ERROR),
            Severity::Warning => (SEVERITY_WARNING_LABEL, STYLE_WARNING),
        };
        let severity_text = painter.paint(severity_style, severity);
        let rule_text = painter.paint(STYLE_RULE, finding.rule);
        let score = match finding.score {
            Some(value) => {
                let score_text = format!("{value:.SCORE_DECIMALS$}");
                format!("{}{COLUMN_GAP}", painter.paint(STYLE_SCORE, &score_text))
            }
            None => String::new(),
        };
        let left = build_location_text(&finding.left.path, finding.left.line, painter);
        let right = build_location_text(&finding.right.path, finding.right.line, painter);
        let id_label = painter.paint(STYLE_DIM, FINDING_ID_LABEL);
        let id_text = painter.paint(STYLE_DIM, &finding.id);
        println!(
            "{severity_text}{COLUMN_GAP}{rule_text}{COLUMN_GAP}{score}{left}{PAIR_ARROW}{right}{COLUMN_GAP}{id_label}{id_text}"
        );
        println!(
            "{EXCERPT_INDENT}{}",
            painter.paint(STYLE_DIM, &finding.left_excerpt)
        );
        println!(
            "{EXCERPT_INDENT}{}",
            painter.paint(STYLE_DIM, &finding.right_excerpt)
        );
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
