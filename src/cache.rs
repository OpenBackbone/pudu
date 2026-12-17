//! Content-addressed cache for embedding vectors.

use crate::Error;
use crate::constant::{
    CACHE_DIR_ENV, CACHE_DIR_NAME, EMBEDDING_CACHE_FILE_NAME, EMBEDDING_DIMENSIONS,
    EMBEDDING_MODEL_ID, HASH_PART_SEPARATOR, MODEL_CACHE_DIR_NAME,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::PathBuf;

#[derive(Debug, Default, Serialize, Deserialize)]
struct CacheFile {
    model: String,
    dimensions: usize,
    vectors: BTreeMap<String, Vec<f32>>,
}

impl CacheFile {
    fn build_empty() -> Self {
        Self {
            model: EMBEDDING_MODEL_ID.to_string(),
            dimensions: EMBEDDING_DIMENSIONS,
            vectors: BTreeMap::new(),
        }
    }
}

/// Cache of normalised block text to embedding vector, keyed by model and text.
#[derive(Debug)]
pub struct EmbeddingCache {
    directory: PathBuf,
    file: CacheFile,
}

/// Key of one block in the embedding cache.
pub fn build_embedding_key(text: &str) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(EMBEDDING_MODEL_ID.as_bytes());
    hasher.update(HASH_PART_SEPARATOR.as_bytes());
    hasher.update(text.as_bytes());
    hasher.finalize().to_hex().to_string()
}

/// Resolves the cache directory from the environment or the user cache directory.
pub fn resolve_cache_directory() -> Result<PathBuf, Error> {
    if let Some(value) = std::env::var_os(CACHE_DIR_ENV) {
        return Ok(PathBuf::from(value));
    }
    let base = dirs::cache_dir().ok_or(Error::NoCacheDir)?;
    Ok(base.join(CACHE_DIR_NAME))
}

impl EmbeddingCache {
    /// Opens the cache in the resolved cache directory, discarding stale formats.
    pub fn open() -> Result<Self, Error> {
        let directory = resolve_cache_directory()?;
        let path = directory.join(EMBEDDING_CACHE_FILE_NAME);
        let file = match std::fs::read(&path) {
            Ok(bytes) => serde_json::from_slice::<CacheFile>(&bytes)
                .ok()
                .filter(|file| {
                    file.model == EMBEDDING_MODEL_ID && file.dimensions == EMBEDDING_DIMENSIONS
                })
                .unwrap_or_else(CacheFile::build_empty),
            Err(_) => CacheFile::build_empty(),
        };
        Ok(Self { directory, file })
    }

    /// Directory where the embedding model files are cached.
    pub fn get_model_directory(&self) -> PathBuf {
        self.directory.join(MODEL_CACHE_DIR_NAME)
    }

    /// Returns the cached vector for a normalised text.
    pub fn get(&self, text: &str) -> Option<&[f32]> {
        let key = build_embedding_key(text);
        self.file.vectors.get(&key).map(Vec::as_slice)
    }

    /// Stores the vector of a normalised text.
    pub fn insert(&mut self, text: &str, vector: Vec<f32>) {
        self.file.vectors.insert(build_embedding_key(text), vector);
    }

    /// Writes the cache atomically so a crashed run never truncates it.
    pub fn save(&self) -> Result<(), Error> {
        std::fs::create_dir_all(&self.directory).map_err(|source| Error::Io {
            path: self.directory.clone(),
            source,
        })?;
        let path = self.directory.join(EMBEDDING_CACHE_FILE_NAME);
        let mut temporary =
            tempfile::NamedTempFile::new_in(&self.directory).map_err(|source| Error::Io {
                path: self.directory.clone(),
                source,
            })?;
        let bytes = serde_json::to_vec(&self.file).map_err(|error| Error::Cache {
            path: path.clone(),
            message: error.to_string(),
        })?;
        temporary.write_all(&bytes).map_err(|source| Error::Io {
            path: path.clone(),
            source,
        })?;
        temporary.persist(&path).map_err(|error| Error::Io {
            path: path.clone(),
            source: error.error,
        })?;
        Ok(())
    }
}
