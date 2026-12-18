//! Terminal styling for human-readable output.

use crate::constant::NO_COLOR_ENV;
use anstyle::Style;
use clap::ValueEnum;
use std::io::IsTerminal;

/// When to emit ANSI color sequences.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, ValueEnum)]
pub enum ColorMode {
    /// Colour only when the stream is a terminal and `NO_COLOR` is unset.
    #[default]
    Auto,
    /// Always colour, even when piped.
    Always,
    /// Never colour.
    Never,
}

/// Applies ANSI styles to text when colour is enabled.
#[derive(Debug, Clone, Copy)]
pub struct Painter {
    enabled: bool,
}

fn is_no_color_set() -> bool {
    std::env::var_os(NO_COLOR_ENV).is_some_and(|value| !value.is_empty())
}

/// Decides whether colour applies for a stream.
pub fn should_use_color(mode: ColorMode, is_terminal: bool, no_color_set: bool) -> bool {
    match mode {
        ColorMode::Always => true,
        ColorMode::Never => false,
        ColorMode::Auto => is_terminal && !no_color_set,
    }
}

impl Painter {
    /// Builds a painter with an explicit on/off switch.
    pub fn new(enabled: bool) -> Self {
        Self { enabled }
    }

    /// Builds a painter for standard output using the given mode.
    pub fn for_stdout(mode: ColorMode) -> Self {
        Self::new(should_use_color(
            mode,
            std::io::stdout().is_terminal(),
            is_no_color_set(),
        ))
    }

    /// Builds a painter for standard error using the given mode.
    pub fn for_stderr(mode: ColorMode) -> Self {
        Self::new(should_use_color(
            mode,
            std::io::stderr().is_terminal(),
            is_no_color_set(),
        ))
    }

    /// Wraps text in a style when colour is enabled.
    pub fn paint(&self, style: Style, text: &str) -> String {
        if !self.enabled {
            return text.to_string();
        }
        format!("{}{text}{}", style.render(), style.render_reset())
    }
}
