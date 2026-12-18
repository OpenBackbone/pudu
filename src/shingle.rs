//! Word shingles and their Jaccard similarity.

use std::collections::BTreeSet;

/// Returns the set of `width`-word shingles of normalised text; empty when
/// there are fewer than `width` words.
pub fn build_shingle_set(_normalized: &str, _width: usize) -> BTreeSet<String> {
    todo!()
}

/// Jaccard similarity of two shingle sets; zero when either is empty.
pub fn compute_shingle_jaccard(_left: &BTreeSet<String>, _right: &BTreeSet<String>) -> f32 {
    todo!()
}
