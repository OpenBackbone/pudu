//! Configuration model and the `pudu.toml` file.

use crate::Error;
use crate::constant::{
    CONFIG_FILE_NAME, DEFAULT_AGENTS_SKILL_THRESHOLD, DEFAULT_EXCLUDES, DEFAULT_MIN_WORDS,
    DEFAULT_NEAR_DUPLICATE_THRESHOLD, DEFAULT_QUERY_THRESHOLD, DEFAULT_REPEATED_IN_FILE_THRESHOLD,
    DEFAULT_SKILL_SKILL_THRESHOLD, DEFAULT_SKILLS_GLOB,
};
use serde::{Deserialize, Serialize};
use std::ops::Deref;
use std::path::{Path, PathBuf};

/// Skill file globs from `pudu.toml`, accepted as one string or a list.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(untagged)]
pub enum SkillGlobs {
    /// A single glob pattern.
    Single(String),
    /// Several glob patterns.
    Multiple(Vec<String>),
}

impl SkillGlobs {
    /// Returns every configured glob pattern.
    pub fn get_globs(&self) -> Vec<&str> {
        todo!()
    }
}

impl Deref for SkillGlobs {
    type Target = str;

    fn deref(&self) -> &str {
        // Existing callers match a single glob until discovery reads all globs.
        match self {
            Self::Single(glob) => glob,
            Self::Multiple(globs) => globs.first().map(String::as_str).unwrap_or_default(),
        }
    }
}

/// Configuration of a pudu run. Every field has a built-in default.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Globs for skill files relative to a unit directory; their matches
    /// generate the skill directories of each unit.
    pub skills_glob: SkillGlobs,
    /// Directory names skipped while walking the tree.
    pub exclude: Vec<String>,
    /// Blocks with fewer words are ignored.
    pub min_words: usize,
    /// Similarity thresholds for the embedding checks.
    pub thresholds: Thresholds,
    /// Accepted semantic pairs that are not reported as warnings.
    pub allow: Vec<AllowEntry>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            skills_glob: SkillGlobs::Single(DEFAULT_SKILLS_GLOB.to_string()),
            exclude: DEFAULT_EXCLUDES
                .iter()
                .map(|name| (*name).to_string())
                .collect(),
            min_words: DEFAULT_MIN_WORDS,
            thresholds: Thresholds::default(),
            allow: Vec::new(),
        }
    }
}

/// Similarity thresholds for the embedding checks.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Thresholds {
    /// Minimum cosine similarity between blocks of two skills.
    pub skill_skill: f32,
    /// Minimum cosine similarity between a unit's AGENTS.md and its own skills.
    pub agents_skill: f32,
    /// Minimum shingle Jaccard similarity between two blocks for `near-duplicate`.
    pub near_duplicate: f32,
    /// Minimum cosine similarity between two paragraphs of one document for
    /// `repeated-in-file`.
    pub repeated_in_file: f32,
    /// Minimum cosine similarity between a query and a block for
    /// `pudu check --query`.
    pub query: f32,
}

impl Default for Thresholds {
    fn default() -> Self {
        Self {
            skill_skill: DEFAULT_SKILL_SKILL_THRESHOLD,
            agents_skill: DEFAULT_AGENTS_SKILL_THRESHOLD,
            near_duplicate: DEFAULT_NEAR_DUPLICATE_THRESHOLD,
            repeated_in_file: DEFAULT_REPEATED_IN_FILE_THRESHOLD,
            query: DEFAULT_QUERY_THRESHOLD,
        }
    }
}

/// One accepted semantic pair.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AllowEntry {
    /// Finding id that is accepted.
    pub id: String,
    /// Why the pair is accepted.
    pub reason: String,
}

/// Loads an explicit configuration, else `pudu.toml` in the root, else defaults.
pub fn load(root: &Path, explicit: Option<&Path>) -> Result<Config, Error> {
    match explicit {
        Some(path) => read(path),
        None => {
            let path = root.join(CONFIG_FILE_NAME);
            match path.is_file() {
                true => read(&path),
                false => Ok(Config::default()),
            }
        }
    }
}

/// Reads and parses a configuration file.
pub fn read(path: &Path) -> Result<Config, Error> {
    let text = std::fs::read_to_string(path).map_err(|source| Error::Io {
        path: path.to_path_buf(),
        source,
    })?;
    toml::from_str(&text).map_err(|error| Error::Config {
        path: path.to_path_buf(),
        message: error.to_string(),
    })
}

/// Serialises a configuration as pretty TOML.
pub fn build_toml(config: &Config) -> Result<String, Error> {
    toml::to_string_pretty(config).map_err(|error| Error::Config {
        path: PathBuf::from(CONFIG_FILE_NAME),
        message: error.to_string(),
    })
}

/// Writes a configuration file, refusing to replace one unless forced.
pub fn write(path: &Path, config: &Config, force: bool) -> Result<(), Error> {
    if path.exists() && !force {
        return Err(Error::ConfigExists {
            path: path.to_path_buf(),
        });
    }
    let text = build_toml(config)?;
    std::fs::write(path, text).map_err(|source| Error::Io {
        path: path.to_path_buf(),
        source,
    })
}
