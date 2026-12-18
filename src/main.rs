//! Command-line entry point of pudu.

use clap::Parser;
use pudu::cli::{Cli, run};
use std::process::ExitCode;

fn main() -> ExitCode {
    run(Cli::parse())
}
