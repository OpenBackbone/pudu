//! Command-line parsing and handlers for the pudu binary.

use crate::check::analyze;
use crate::config::{self, AllowEntry, Config};
use crate::constant::{
    ALLOW_EXISTS_PREFIX, ALLOW_WROTE_CONNECTOR, ALLOW_WROTE_PREFIX, CLI_ABOUT, CONFIG_FILE_NAME,
    ERROR_PREFIX, EXIT_ERROR, EXIT_FINDINGS, EXIT_OK, INIT_WROTE_PREFIX, PACKAGE_NAME,
    PATH_ARGUMENT_NAME, QUERY_ARGUMENT_NAME, ROOT_DISPLAY, STYLE_ERROR, STYLE_SUCCESS,
    STYLE_WARNING, THRESHOLD_ARGUMENT_NAME,
};
use crate::discovery::discover;
use crate::embedding::{CachedEmbedder, Embed};
use crate::output::{
    build_query_text_report, build_summary, build_text_report, print_json, print_json_error,
    print_query_json, print_scope,
};
use crate::query;
use crate::style::{ColorMode, Painter};
use clap::{Args, Parser, Subcommand, ValueEnum};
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
    /// List existing rule blocks matching TEXT instead of running the checks.
    #[arg(long, value_name = QUERY_ARGUMENT_NAME)]
    query: Option<String>,
    /// Minimum similarity score for a query match.
    #[arg(long, value_name = THRESHOLD_ARGUMENT_NAME, requires = "query")]
    threshold: Option<f32>,
}

/// Command-line arguments of pudu.
#[derive(Debug, Parser)]
#[command(name = PACKAGE_NAME, version, about = CLI_ABOUT)]
#[command(args_conflicts_with_subcommands = true)]
pub struct Cli {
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
        /// Configuration file; defaults to PATH/pudu.toml when present.
        #[arg(long)]
        config: Option<PathBuf>,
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

fn run_check(args: &CheckArgs, output: &Painter, errors: &Painter) -> Result<u8, crate::Error> {
    if let Some(query) = args.query.as_deref() {
        return run_query(args, query, output, errors);
    }
    let config = config::load(&args.path, args.config.as_deref())?;
    let analysis = with_embedder(args.no_embed, |embedder| {
        analyze(&args.path, &config, embedder)
    })?;
    let summary = build_summary(&analysis);
    if let Some(code) = print_report(
        args.format,
        errors,
        || build_text_report(&analysis, output),
        || print_json(&analysis, &summary),
    ) {
        return Ok(code);
    }
    let failed = summary.errors > 0 || (args.deny_warnings && summary.warnings > 0);
    Ok(if failed { EXIT_FINDINGS } else { EXIT_OK })
}

fn run_query(
    args: &CheckArgs,
    query: &str,
    output: &Painter,
    errors: &Painter,
) -> Result<u8, crate::Error> {
    let config = config::load(&args.path, args.config.as_deref())?;
    let threshold = args.threshold.unwrap_or(config.thresholds.query);
    let result = with_embedder(args.no_embed, |embedder| {
        query::search(&args.path, &config, query, threshold, embedder)
    })?;
    if let Some(code) = print_report(
        args.format,
        errors,
        || build_query_text_report(&result, output),
        || print_query_json(&result),
    ) {
        return Ok(code);
    }
    let failed = args.deny_warnings && !result.matches.is_empty();
    Ok(if failed { EXIT_FINDINGS } else { EXIT_OK })
}

/// Runs a check or search with an embedder unless `--no-embed` was given.
fn with_embedder<T>(
    no_embed: bool,
    run: impl FnOnce(Option<&mut dyn Embed>) -> Result<T, crate::Error>,
) -> Result<T, crate::Error> {
    match no_embed {
        true => run(None),
        false => {
            let mut embedder = CachedEmbedder::new();
            run(Some(&mut embedder))
        }
    }
}

/// Prints a report in the requested format; returns `Some(EXIT_ERROR)` when
/// JSON encoding fails.
fn print_report(
    format: Format,
    errors: &Painter,
    build_text: impl FnOnce() -> String,
    print_json_report: impl FnOnce() -> Result<(), serde_json::Error>,
) -> Option<u8> {
    match format {
        Format::Text => print!("{}", build_text()),
        Format::Json => {
            if let Err(error) = print_json_report() {
                print_json_error(&error, errors);
                return Some(EXIT_ERROR);
            }
        }
    }
    None
}

fn run_scope(
    path: &Path,
    explicit_config: Option<&Path>,
    painter: &Painter,
) -> Result<u8, crate::Error> {
    let config = config::load(path, explicit_config)?;
    let scope = discover(path, &config)?;
    print_scope(&scope, painter);
    Ok(EXIT_OK)
}

fn run_init(path: &Path, force: bool, painter: &Painter) -> Result<u8, crate::Error> {
    let target = path.join(CONFIG_FILE_NAME);
    config::write(&target, &Config::default(), force)?;
    let message = format!("{INIT_WROTE_PREFIX}{}", target.display());
    println!("{}", painter.paint(STYLE_SUCCESS, &message));
    Ok(EXIT_OK)
}

fn run_allow(path: &Path, id: &str, reason: &str, painter: &Painter) -> Result<u8, crate::Error> {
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

/// Runs the parsed command-line interface and returns the process exit code.
pub fn run(cli: Cli) -> ExitCode {
    let output = Painter::for_stdout(cli.color);
    let errors = Painter::for_stderr(cli.color);
    let result = match cli.command {
        Some(Command::Check(args)) => run_check(&args, &output, &errors),
        Some(Command::Scope { path, config }) => run_scope(&path, config.as_deref(), &output),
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
