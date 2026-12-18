//! Tests for word shingles and Jaccard similarity.

use crate::common::constant::{NEAR_DUPLICATE_BLOCK, NEAR_DUPLICATE_CHANGED_BLOCK};
use pudu::constant::SHINGLE_WORDS;
use pudu::markdown::normalize_text;
use pudu::shingle::{build_shingle_set, compute_shingle_jaccard};
use std::collections::BTreeSet;

#[test]
fn short_or_zero_width_input_has_no_shingles() {
    assert!(build_shingle_set("one two three", 4).is_empty());
    assert!(build_shingle_set("one two three", 0).is_empty());
    assert!(build_shingle_set("", SHINGLE_WORDS).is_empty());
}

#[test]
fn identical_sets_have_full_jaccard() {
    let long_text = normalize_text(NEAR_DUPLICATE_BLOCK);
    let left = build_shingle_set(&long_text, SHINGLE_WORDS);
    let right = build_shingle_set(&long_text, SHINGLE_WORDS);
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
    let left = build_shingle_set(&normalize_text(NEAR_DUPLICATE_BLOCK), SHINGLE_WORDS);
    let right = build_shingle_set(&normalize_text(NEAR_DUPLICATE_CHANGED_BLOCK), SHINGLE_WORDS);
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
