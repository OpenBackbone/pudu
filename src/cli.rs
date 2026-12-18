//! Command handlers for the pudu binary.

use crate::check::analyze;
use crate::config::{self, AllowEntry, Config};
use crate::constant::{
    ALLOW_EXISTS_PREFIX, ALLOW_WROTE_CONNECTOR, ALLOW_WROTE_PREFIX, CONFIG_FILE_NAME, ERROR_PREFIX,
    EXIT_ERROR, EXIT_FINDINGS, EXIT_OK, INIT_WROTE_PREFIX, STYLE_ERROR, STYLE_SUCCESS,
    STYLE_WARNING,
};
use crate::discovery::discover;
use crate::embedding::CachedEmbedder;
use crate::output::{
    build_summary, print_json, print_json_error, print_scope, print_text_findings,
};
use crate::style::{ColorMode, Painter};
use clap::ValueEnum;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Format of check output.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, ValueEnum)]
pub enum Format {
    /// Lines for people and terminals.
    #[default]
    Text,
    /// One JSON object for tools.
    Json,
}

/// Parameters of one `pudu check` run.
#[derive(Debug, Clone)]
pub struct CheckRequest {
    /// Directory to check.
    pub path: PathBuf,
    /// Explicit configuration file, or the default lookup when absent.
    pub config: Option<PathBuf>,
    /// Output format.
    pub format: Format,
    /// Whether to run the embedding checks.
    pub embed: bool,
    /// Whether warnings fail the check.
    pub deny_warnings: bool,
}

/// A parsed CLI action ready to run.
#[derive(Debug, Clone)]
pub enum CliAction {
    /// Check a directory for duplicate and restated rules.
    Check(CheckRequest),
    /// Print the units, their owned skills and the orphan skills.
    Scope(PathBuf),
    /// Write the default pudu.toml.
    Init {
        /// Directory to write pudu.toml into.
        path: PathBuf,
        /// Whether to replace an existing pudu.toml.
        force: bool,
    },
    /// Accept a semantic finding in pudu.toml.
    Allow {
        /// Finding id printed by check.
        id: String,
        /// Why the pair is accepted.
        reason: String,
        /// Directory whose pudu.toml is edited.
        path: PathBuf,
    },
}

fn run_check(
    request: &CheckRequest,
    output: &Painter,
    errors: &Painter,
) -> Result<u8, crate::Error> {
    let root = &request.path;
    let config = config::load(root, request.config.as_deref())?;
    let analysis = match request.embed {
        true => {
            let mut embedder = CachedEmbedder::new();
            analyze(root, &config, Some(&mut embedder))?
        }
        false => analyze(root, &config, None)?,
    };
    let summary = build_summary(&analysis);
    match request.format {
        Format::Text => print_text_findings(&analysis.findings, &summary, output),
        Format::Json => {
            if let Err(error) = print_json(&analysis, &summary) {
                print_json_error(&error, errors);
                return Ok(EXIT_ERROR);
            }
        }
    }
    let failed = summary.errors > 0 || (request.deny_warnings && summary.warnings > 0);
    Ok(if failed { EXIT_FINDINGS } else { EXIT_OK })
}

fn run_scope(path: &Path, painter: &Painter) -> Result<u8, crate::Error> {
    let config = config::load(path, None)?;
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

/// Runs one parsed CLI action and returns the process exit code.
pub fn run_action(action: CliAction, color: ColorMode) -> ExitCode {
    let output = Painter::for_stdout(color);
    let errors = Painter::for_stderr(color);
    let result = match action {
        CliAction::Check(request) => run_check(&request, &output, &errors),
        CliAction::Scope(path) => run_scope(&path, &output),
        CliAction::Init { path, force } => run_init(&path, force, &output),
        CliAction::Allow { id, reason, path } => run_allow(&path, &id, &reason, &output),
    };
    match result {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            eprintln!("{}{error}", errors.paint(STYLE_ERROR, ERROR_PREFIX));
            ExitCode::from(EXIT_ERROR)
        }
    }
}
