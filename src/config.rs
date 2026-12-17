//! Configuration model and the `pudu.toml` file.

use crate::Error;
use crate::constant::{
    CONFIG_FILE_NAME, DEFAULT_AGENTS_SKILL_THRESHOLD, DEFAULT_EXCLUDES, DEFAULT_MIN_WORDS,
    DEFAULT_SKILL_SKILL_THRESHOLD, DEFAULT_SKILLS_GLOB,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Configuration of a pudu run. Every field has a built-in default.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Glob for skill files relative to a unit directory; its matches generate
    /// the skill directories of each unit.
    pub skills_glob: String,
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
            skills_glob: DEFAULT_SKILLS_GLOB.to_string(),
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
}

impl Default for Thresholds {
    fn default() -> Self {
        Self {
            skill_skill: DEFAULT_SKILL_SKILL_THRESHOLD,
            agents_skill: DEFAULT_AGENTS_SKILL_THRESHOLD,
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

/// Path of the configuration file, either explicit or inside the checked path.
pub fn config_path(root: &Path, explicit: Option<&Path>) -> Option<PathBuf> {
    match explicit {
        Some(path) => Some(path.to_path_buf()),
        None => {
            let path = root.join(CONFIG_FILE_NAME);
            path.is_file().then_some(path)
        }
    }
}

/// Loads an explicit configuration, else `pudu.toml` in the root, else defaults.
pub fn load(root: &Path, explicit: Option<&Path>) -> Result<Config, Error> {
    if let Some(path) = explicit {
        return read(path);
    }
    let path = root.join(CONFIG_FILE_NAME);
    if path.is_file() {
        read(&path)
    } else {
        Ok(Config::default())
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
pub fn to_toml(config: &Config) -> Result<String, Error> {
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
    let text = to_toml(config)?;
    std::fs::write(path, text).map_err(|source| Error::Io {
        path: path.to_path_buf(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_round_trips_through_toml() {
        let text = to_toml(&Config::default()).expect("serialize");
        let parsed: Config = toml::from_str(&text).expect("parse");
        assert_eq!(parsed, Config::default());
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let parsed: Config = toml::from_str("min_words = 3").expect("parse");
        assert_eq!(parsed.min_words, 3);
        assert_eq!(parsed.skills_glob, Config::default().skills_glob);
        assert_eq!(parsed.thresholds, Thresholds::default());
    }

    #[test]
    fn unknown_fields_are_rejected() {
        assert!(toml::from_str::<Config>("unknown = 1").is_err());
    }
}
