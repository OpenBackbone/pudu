//! Local text embeddings and cosine similarity.

use crate::Error;
use crate::cache::EmbeddingCache;
use fastembed::{AutoDevicePolicy, EmbeddingModel, TextEmbedding, TextInitOptions};
use std::collections::BTreeMap;
use std::path::Path;

/// Thin wrapper around fastembed's `bge-small-en-v1.5` model.
pub struct Embedder {
    model: TextEmbedding,
}

impl Embedder {
    /// Loads the model from the given cache directory, downloading it once if missing.
    pub fn load(model_dir: &Path) -> Result<Self, Error> {
        let options = TextInitOptions::new(EmbeddingModel::BGESmallENV15)
            .with_cache_dir(model_dir.to_path_buf())
            .with_auto_device(AutoDevicePolicy::PreferCPU)
            .with_show_download_progress(false);
        let model =
            TextEmbedding::try_new(options).map_err(|error| Error::Embedding(error.to_string()))?;
        Ok(Self { model })
    }

    /// Embeds texts in batches and returns one vector per input text.
    pub fn embed(&mut self, texts: &[String]) -> Result<Vec<Vec<f32>>, Error> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }
        let embeddings = self
            .model
            .embed(texts, None)
            .map_err(|error| Error::Embedding(error.to_string()))?;
        Ok(embeddings)
    }
}

/// Cosine similarity with a guard against zero-length vectors.
pub fn cosine_similarity(left: &[f32], right: &[f32]) -> f32 {
    if left.len() != right.len() || left.is_empty() {
        return 0.0;
    }
    let mut dot = 0.0_f32;
    let mut left_norm = 0.0_f32;
    let mut right_norm = 0.0_f32;
    for (a, b) in left.iter().zip(right.iter()) {
        dot += a * b;
        left_norm += a * a;
        right_norm += b * b;
    }
    let denominator = left_norm.sqrt() * right_norm.sqrt();
    if denominator == 0.0 {
        0.0
    } else {
        dot / denominator
    }
}

/// Returns a vector for every unique text, using and extending the cache.
pub fn embed_unique(texts: &[String]) -> Result<BTreeMap<String, Vec<f32>>, Error> {
    let mut cache = EmbeddingCache::open()?;
    let mut vectors: BTreeMap<String, Vec<f32>> = BTreeMap::new();
    let mut missing: Vec<String> = Vec::new();
    for text in texts {
        if let Some(vector) = cache.get(text) {
            vectors.insert(text.clone(), vector.to_vec());
        } else if !missing.iter().any(|seen| seen == text) {
            missing.push(text.clone());
        }
    }
    if !missing.is_empty() {
        let mut embedder = Embedder::load(&cache.model_dir())?;
        let embedded = embedder.embed(&missing)?;
        for (text, vector) in missing.iter().zip(embedded) {
            cache.insert(text, vector.clone());
            vectors.insert(text.clone(), vector);
        }
        cache.save()?;
    }
    Ok(vectors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cosine_is_one_for_identical_vectors() {
        let vector = vec![1.0_f32, 2.0, 3.0];
        let score = cosine_similarity(&vector, &vector);
        assert!((score - 1.0).abs() < 1e-6);
    }

    #[test]
    fn cosine_is_zero_for_orthogonal_or_empty_vectors() {
        assert!(cosine_similarity(&[1.0, 0.0], &[0.0, 1.0]).abs() < 1e-6);
        assert_eq!(cosine_similarity(&[], &[]), 0.0);
    }
}
