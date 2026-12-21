//! Searches existing rule blocks for text that already states a rule.

use crate::Error;
use crate::config::Config;
use crate::embedding::Embed;
use crate::report::Location;
use serde::Serialize;
use std::path::Path;

/// How a query matched a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum MatchKind {
    /// The block text equals the query after normalising.
    Exact,
    /// A sentence of the block contains the query as a phrase.
    Phrase,
    /// The block shares most of its shingles with the query.
    NearDuplicate,
    /// The block embedding is similar to the query embedding.
    Semantic,
}

/// One existing block that matches a query.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct QueryMatch {
    /// How the block matched the query.
    pub kind: MatchKind,
    /// Similarity score of the match.
    pub score: f32,
    /// File and line of the block.
    pub location: Location,
    /// Short excerpt from the block.
    pub excerpt: String,
}

/// Cutoffs for a query search.
#[derive(Debug, Clone, PartialEq)]
pub struct QueryOptions {
    /// Maximum number of matches returned.
    pub limit: usize,
    /// Minimum similarity score for a match.
    pub threshold: f32,
}

/// Matches of a query against the rule blocks of a tree.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct QueryResult {
    /// The query text.
    pub query: String,
    /// Matching blocks, best first.
    pub matches: Vec<QueryMatch>,
    /// Number of files searched.
    pub files: usize,
    /// Number of blocks examined.
    pub blocks: usize,
    /// Number of blocks embedded.
    pub embedded_blocks: usize,
}

/// Searches the rule blocks under `root` for matches to `query`.
pub fn search(
    _root: &Path,
    _config: &Config,
    _query: &str,
    _options: &QueryOptions,
    _embedder: Option<&mut dyn Embed>,
) -> Result<QueryResult, Error> {
    todo!()
}
