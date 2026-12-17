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
    SEVERITY_ERROR_LABEL, SEVERITY_WARNING_LABEL, SKILL_INDENT, UNIT_INDENT, WARNINGS_LABEL,
};
use pudu::discovery::{Scope, discover};
use pudu::report::{Finding, Severity};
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

fn print_text_findings(findings: &[Finding], summary: &Summary) {
    for finding in findings {
        let severity = match finding.severity {
            Severity::Error => SEVERITY_ERROR_LABEL,
            Severity::Warning => SEVERITY_WARNING_LABEL,
        };
        let score = match finding.score {
            Some(value) => format!("{value:.SCORE_DECIMALS$}{COLUMN_GAP}"),
            None => String::new(),
        };
        println!(
            "{severity}{COLUMN_GAP}{rule}{COLUMN_GAP}{score}{left_path}{LOCATION_SEPARATOR}{left_line}{PAIR_ARROW}{right_path}{LOCATION_SEPARATOR}{right_line}{COLUMN_GAP}{FINDING_ID_LABEL}{id}",
            rule = finding.rule,
            left_path = finding.left.path,
            left_line = finding.left.line,
            right_path = finding.right.path,
            right_line = finding.right.line,
            id = finding.id,
        );
        println!("{EXCERPT_INDENT}{}", finding.left_excerpt);
        println!("{EXCERPT_INDENT}{}", finding.right_excerpt);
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

fn run_check(args: &CheckArgs) -> Result<u8, pudu::Error> {
    let root = &args.path;
    let config = config::load(root, args.config.as_deref())?;
    let analysis = analyze(root, &config, !args.no_embed)?;
    let summary = build_summary(&analysis);
    match args.format {
        Format::Text => print_text_findings(&analysis.findings, &summary),
        Format::Json => {
            if let Err(error) = print_json(&analysis, &summary) {
                eprintln!("{ERROR_PREFIX}{CANNOT_ENCODE_JSON_MESSAGE}{error}");
                return Ok(EXIT_ERROR);
            }
        }
    }
    let failed = summary.errors > 0 || (args.deny_warnings && summary.warnings > 0);
    Ok(if failed { EXIT_FINDINGS } else { EXIT_OK })
}

fn print_scope(scope: &Scope) {
    println!("{SCOPE_UNITS_HEADER}");
    for unit in &scope.units {
        println!("{UNIT_INDENT}{}{COLUMN_GAP}{}", unit.directory, unit.agents);
        for skill in &unit.skills {
            println!("{SKILL_INDENT}{}{COLUMN_GAP}{}", skill.id, skill.path);
        }
    }
    println!("{SCOPE_ORPHANS_HEADER}");
    for skill in &scope.orphans {
        println!("{UNIT_INDENT}{}{COLUMN_GAP}{}", skill.id, skill.path);
    }
}

fn run_scope(path: &Path) -> Result<u8, pudu::Error> {
    let config = config::load(path, None)?;
    let scope = discover(path, &config)?;
    print_scope(&scope);
    Ok(EXIT_OK)
}

fn run_init(path: &Path, force: bool) -> Result<u8, pudu::Error> {
    let target = path.join(CONFIG_FILE_NAME);
    config::write(&target, &Config::default(), force)?;
    println!("{INIT_WROTE_PREFIX}{}", target.display());
    Ok(EXIT_OK)
}

fn run_allow(path: &Path, id: &str, reason: &str) -> Result<u8, pudu::Error> {
    let target = path.join(CONFIG_FILE_NAME);
    let mut config = config::load(path, None)?;
    if config.allow.iter().any(|entry| entry.id == id) {
        println!("{ALLOW_EXISTS_PREFIX}{id}");
        return Ok(EXIT_OK);
    }
    config.allow.push(AllowEntry {
        id: id.to_string(),
        reason: reason.to_string(),
    });
    config::write(&target, &config, true)?;
    println!(
        "{ALLOW_WROTE_PREFIX}{id}{ALLOW_WROTE_CONNECTOR}{}",
        target.display()
    );
    Ok(EXIT_OK)
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Some(Command::Check(args)) => run_check(&args),
        Some(Command::Scope { path }) => run_scope(&path),
        Some(Command::Init { path, force }) => run_init(&path, force),
        Some(Command::Allow { id, reason, path }) => run_allow(&path, &id, &reason),
        None => run_check(&cli.check),
    };
    match result {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            eprintln!("{ERROR_PREFIX}{error}");
            ExitCode::from(EXIT_ERROR)
        }
    }
}
