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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constant::SHINGLE_WORDS;

    const TWENTY_WORDS: &str = "one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen seventeen eighteen nineteen twenty";
    const TWENTY_WORDS_ONE_CHANGED: &str = "one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen seventeen eighteen nineteen changed";

    #[test]
    fn short_or_zero_width_input_has_no_shingles() {
        assert!(build_shingle_set("one two three", 4).is_empty());
        assert!(build_shingle_set("one two three", 0).is_empty());
        assert!(build_shingle_set("", SHINGLE_WORDS).is_empty());
    }

    #[test]
    fn identical_sets_have_full_jaccard() {
        let left = build_shingle_set(TWENTY_WORDS, SHINGLE_WORDS);
        let right = build_shingle_set(TWENTY_WORDS, SHINGLE_WORDS);
        assert_eq!(compute_shingle_jaccard(&left, &right), 1.0);
    }

    #[test]
    fn disjoint_or_empty_sets_have_zero_jaccard() {
        let left = build_shingle_set("one two three four", 2);
        let right = build_shingle_set("five six seven eight", 2);
        assert_eq!(compute_shingle_jaccard(&left, &right), 0.0);
        assert_eq!(compute_shingle_jaccard(&left, &BTreeSet::new()), 0.0);
        assert_eq!(compute_shingle_jaccard(&BTreeSet::new(), &right), 0.0);
    }

    #[test]
    fn one_changed_word_gives_partial_jaccard() {
        let left = build_shingle_set(TWENTY_WORDS, SHINGLE_WORDS);
        let right = build_shingle_set(TWENTY_WORDS_ONE_CHANGED, SHINGLE_WORDS);
        let score = compute_shingle_jaccard(&left, &right);
        assert!(score > 0.0);
        assert!(score < 1.0);
    }

    #[test]
    fn repeated_words_produce_a_set_of_shingles() {
        let shingles = build_shingle_set("same same same", 2);
        assert_eq!(shingles.len(), 1);
        assert!(shingles.contains("same same"));
        assert_eq!(build_shingle_set("a b a b a b", 2).len(), 2);
    }
}
