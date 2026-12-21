//! pudu checks AGENTS.md files and skills for duplicated and restated rules.

pub mod cache;
pub mod check;
pub mod cli;
pub mod config;
pub mod constant;
pub mod discovery;
pub mod embedding;
pub mod markdown;
pub mod output;
pub mod query;
pub mod report;
pub mod shingle;
pub mod style;

use std::path::PathBuf;

/// Errors returned by pudu.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A file could not be read or written.
    #[error("cannot access {path}: {source}")]
    Io {
        /// Path involved in the failure.
        path: PathBuf,
        /// Underlying operating system error.
        #[source]
        source: std::io::Error,
    },
    /// A configuration file could not be parsed.
    #[error("invalid config {path}: {message}")]
    Config {
        /// Path of the configuration file.
        path: PathBuf,
        /// Parser message.
        message: String,
    },
    /// A glob pattern is invalid.
    #[error("invalid pattern {pattern}: {message}")]
    Pattern {
        /// The invalid pattern.
        pattern: String,
        /// Compiler message.
        message: String,
    },
    /// Directory walking failed.
    #[error("cannot walk {path}: {message}")]
    Walk {
        /// Root of the walk.
        path: PathBuf,
        /// Underlying walk error.
        message: String,
    },
    /// Embedding failed.
    #[error("embedding failed: {0}")]
    Embedding(String),
    /// The embedding cache could not be serialised.
    #[error("invalid cache {path}: {message}")]
    Cache {
        /// Path of the cache file.
        path: PathBuf,
        /// Serialisation message.
        message: String,
    },
    /// The configuration file already exists.
    #[error("config already exists: {path}")]
    ConfigExists {
        /// Path of the existing file.
        path: PathBuf,
    },
    /// No user cache directory could be determined.
    #[error("cache directory is not available")]
    NoCacheDir,
    /// The query text is empty or only whitespace.
    #[error("query is empty")]
    EmptyQuery,
}
