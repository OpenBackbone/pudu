//! Command-line entry point of pudu.

use clap::{Args, Parser, Subcommand, ValueEnum};
use pudu::check::{Analysis, analyze};
use pudu::config::{self, AllowEntry, Config};
use pudu::constant::{
    CONFIG_FILE_NAME, EXIT_ERROR, EXIT_FINDINGS, EXIT_OK, PACKAGE_NAME, PAIR_ARROW,
    SCOPE_ORPHANS_HEADER, SCOPE_UNITS_HEADER,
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
    #[arg(value_name = "PATH", default_value = ".")]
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
#[command(name = PACKAGE_NAME, version, about = "Check AGENTS.md files and skills for repeated rules")]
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
        #[arg(value_name = "PATH", default_value = ".")]
        path: PathBuf,
    },
    /// Write the default pudu.toml.
    Init {
        /// Directory to write pudu.toml into.
        #[arg(value_name = "PATH", default_value = ".")]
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
        #[arg(long, default_value = ".")]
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
struct JsonReport {
    findings: Vec<Finding>,
    summary: Summary,
}

fn counts(analysis: &Analysis) -> Summary {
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
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        let score = match finding.score {
            Some(value) => format!("{value:.2} "),
            None => String::new(),
        };
        println!(
            "{severity}  {}  {score}{}:{} {PAIR_ARROW} {}:{}  id {}",
            finding.rule,
            finding.left.path,
            finding.left.line,
            finding.right.path,
            finding.right.line,
            finding.id
        );
        println!("    {}", finding.left_excerpt);
        println!("    {}", finding.right_excerpt);
    }
    if !findings.is_empty() {
        println!();
    }
    println!(
        "{} errors, {} warnings ({} files, {} blocks, {} embedded)",
        summary.errors, summary.warnings, summary.files, summary.blocks, summary.embedded_blocks
    );
}

fn print_json(analysis: &Analysis, summary: &Summary) -> Result<(), serde_json::Error> {
    let report = JsonReport {
        findings: analysis.findings.clone(),
        summary: Summary {
            errors: summary.errors,
            warnings: summary.warnings,
            files: summary.files,
            blocks: summary.blocks,
            embedded_blocks: summary.embedded_blocks,
        },
    };
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

fn run_check(args: &CheckArgs) -> Result<u8, pudu::Error> {
    let root = &args.path;
    let config = config::load(root, args.config.as_deref())?;
    let analysis = analyze(root, &config, !args.no_embed)?;
    let summary = counts(&analysis);
    match args.format {
        Format::Text => print_text_findings(&analysis.findings, &summary),
        Format::Json => {
            if let Err(error) = print_json(&analysis, &summary) {
                eprintln!("pudu: cannot encode json: {error}");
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
        println!("  {}  {}", unit.dir, unit.agents);
        for skill in &unit.skills {
            println!("    {}  {}", skill.id, skill.path);
        }
    }
    println!("{SCOPE_ORPHANS_HEADER}");
    for skill in &scope.orphans {
        println!("  {}  {}", skill.id, skill.path);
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
    println!("wrote {}", target.display());
    Ok(EXIT_OK)
}

fn run_allow(path: &Path, id: &str, reason: &str) -> Result<u8, pudu::Error> {
    let target = path.join(CONFIG_FILE_NAME);
    let mut config = config::load(path, None)?;
    if config.allow.iter().any(|entry| entry.id == id) {
        println!("already allowed: {id}");
        return Ok(EXIT_OK);
    }
    config.allow.push(AllowEntry {
        id: id.to_string(),
        reason: reason.to_string(),
    });
    config::write(&target, &config, true)?;
    println!("allowed {id} in {}", target.display());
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
            eprintln!("pudu: {error}");
            ExitCode::from(EXIT_ERROR)
        }
    }
}
