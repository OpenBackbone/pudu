//! Findings and the data shared between checks and output formatters.

use crate::constant::HASH_PART_SEPARATOR;
use serde::Serialize;

/// How serious a finding is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// Fails the check.
    Error,
    /// Reported but passes the check unless warnings are denied.
    Warning,
}

/// A file and one-based line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Location {
    /// Display path relative to the checked root.
    pub path: String,
    /// One-based line number.
    pub line: usize,
}

/// One reported problem or accepted-pair notice.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Finding {
    /// Stable id of the pair, independent of order and line numbers.
    pub id: String,
    /// Rule that produced the finding.
    pub rule: &'static str,
    /// Severity of the finding.
    pub severity: Severity,
    /// Cosine similarity for embedding findings.
    pub score: Option<f32>,
    /// First location of the pair.
    pub left: Location,
    /// Second location of the pair.
    pub right: Location,
    /// Short excerpt from the first block.
    pub left_excerpt: String,
    /// Short excerpt from the second block.
    pub right_excerpt: String,
}

/// Hashes two normalised blocks into an order-independent finding id.
pub fn build_pair_id(first: &str, second: &str) -> String {
    let (low, high) = if first <= second {
        (first, second)
    } else {
        (second, first)
    };
    let mut hasher = blake3::Hasher::new();
    hasher.update(low.as_bytes());
    hasher.update(HASH_PART_SEPARATOR.as_bytes());
    hasher.update(high.as_bytes());
    hasher.finalize().to_hex().to_string()
}
