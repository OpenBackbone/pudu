//! Fake embedder for integration tests.

use pudu::Error;
use pudu::embedding::Embed;

/// Embedder that returns one fixed vector for every input text.
pub struct FixedEmbedder {
    vector: Vec<f32>,
}

impl FixedEmbedder {
    /// Builds a fake embedder returning the given vector for each text.
    pub fn new(vector: Vec<f32>) -> Self {
        Self { vector }
    }
}

impl Embed for FixedEmbedder {
    fn embed(&mut self, texts: &[String]) -> Result<Vec<Vec<f32>>, Error> {
        Ok(texts.iter().map(|_| self.vector.clone()).collect())
    }
}
