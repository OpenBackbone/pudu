//! Fake embedders for integration tests.

use pudu::Error;
use pudu::embedding::Embed;
use std::collections::BTreeMap;

/// Embedder that returns one fixed vector for every text and records inputs.
pub struct FixedEmbedder {
    vector: Vec<f32>,
    received_texts: Vec<String>,
}

impl FixedEmbedder {
    /// Builds a fake embedder returning the given vector for each text.
    pub fn new(vector: Vec<f32>) -> Self {
        Self {
            vector,
            received_texts: Vec::new(),
        }
    }

    /// Returns the texts passed to the embedder so far.
    pub fn get_received_texts(&self) -> &[String] {
        &self.received_texts
    }
}

impl Embed for FixedEmbedder {
    fn embed(&mut self, texts: &[String]) -> Result<Vec<Vec<f32>>, Error> {
        self.received_texts.extend(texts.iter().cloned());
        Ok(texts.iter().map(|_| self.vector.clone()).collect())
    }
}

/// Embedder that returns a configured vector for each text and records each call.
#[derive(Debug, Default)]
pub struct MappedEmbedder {
    vectors: BTreeMap<String, Vec<f32>>,
    calls: Vec<Vec<String>>,
}

impl MappedEmbedder {
    /// Creates an embedder whose texts default to the zero vector.
    pub fn new() -> Self {
        Self::default()
    }

    /// Maps one text to the vector returned for it.
    pub fn with_vector(mut self, text: &str, vector: &[f32]) -> Self {
        self.vectors.insert(text.to_string(), vector.to_vec());
        self
    }

    /// Returns the texts passed to each embed call so far.
    pub fn get_calls(&self) -> &[Vec<String>] {
        &self.calls
    }
}

/// Embedder that returns one vector fewer than the input texts.
pub struct ShortEmbedder;

impl Embed for ShortEmbedder {
    fn embed(&mut self, texts: &[String]) -> Result<Vec<Vec<f32>>, Error> {
        Ok(texts
            .iter()
            .take(texts.len().saturating_sub(1))
            .map(|_| Vec::new())
            .collect())
    }
}

impl Embed for MappedEmbedder {
    fn embed(&mut self, texts: &[String]) -> Result<Vec<Vec<f32>>, Error> {
        self.calls.push(texts.to_vec());
        Ok(texts
            .iter()
            .map(|text| self.vectors.get(text).cloned().unwrap_or_default())
            .collect())
    }
}
