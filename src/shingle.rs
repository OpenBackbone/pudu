//! Word shingles and their Jaccard similarity.

use crate::constant::SPACE;
use std::collections::BTreeSet;

/// Returns the set of `width`-word shingles of normalised text; empty when
/// there are fewer than `width` words.
pub fn build_shingle_set(normalized: &str, width: usize) -> BTreeSet<String> {
    if width == 0 {
        return BTreeSet::new();
    }
    let words: Vec<&str> = normalized.split_whitespace().collect();
    if words.len() < width {
        return BTreeSet::new();
    }
    words
        .windows(width)
        .map(|window| window.join(SPACE))
        .collect()
}

/// Jaccard similarity of two shingle sets; zero when either is empty.
pub fn compute_shingle_jaccard(left: &BTreeSet<String>, right: &BTreeSet<String>) -> f32 {
    if left.is_empty() || right.is_empty() {
        return 0.0;
    }
    let intersection = left.intersection(right).count();
    let union = left.union(right).count();
    intersection as f32 / union as f32
}
