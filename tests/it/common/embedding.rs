//! Fake embedders for integration tests.

use pudu::Error;
use pudu::embedding::Embed;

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

    fn embed_uncached(&mut self, texts: &[String]) -> Result<Vec<Vec<f32>>, Error> {
        self.embed(texts)
    }
}
