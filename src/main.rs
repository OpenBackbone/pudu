//! Command-line entry point of pudu.

use clap::{Args, Parser, Subcommand};
use pudu::cli::{CheckRequest, CliAction, Format, run_action};
use pudu::constant::{CLI_ABOUT, PACKAGE_NAME, PATH_ARGUMENT_NAME, ROOT_DISPLAY};
use pudu::style::ColorMode;
use std::path::PathBuf;
use std::process::ExitCode;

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

fn build_check_action(args: &CheckArgs) -> CliAction {
    CliAction::Check(CheckRequest {
        path: args.path.clone(),
        config: args.config.clone(),
        format: args.format,
        embed: !args.no_embed,
        deny_warnings: args.deny_warnings,
    })
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let action = match cli.command {
        Some(Command::Check(args)) => build_check_action(&args),
        Some(Command::Scope { path }) => CliAction::Scope(path),
        Some(Command::Init { path, force }) => CliAction::Init { path, force },
        Some(Command::Allow { id, reason, path }) => CliAction::Allow { id, reason, path },
        None => build_check_action(&cli.check),
    };
    run_action(action, cli.color)
}
