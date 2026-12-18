//! Tests for cosine similarity of embedding vectors.

use crate::common::constant::COSINE_TOLERANCE;
use pudu::embedding::compute_cosine_similarity;

#[test]
fn cosine_is_one_for_identical_vectors() {
    let vector = vec![1.0_f32, 2.0, 3.0];
    let score = compute_cosine_similarity(&vector, &vector);
    assert!((score - 1.0).abs() < COSINE_TOLERANCE);
}

#[test]
fn cosine_is_zero_for_orthogonal_or_empty_vectors() {
    assert!(compute_cosine_similarity(&[1.0, 0.0], &[0.0, 1.0]).abs() < COSINE_TOLERANCE);
    assert_eq!(compute_cosine_similarity(&[], &[]), 0.0);
}
