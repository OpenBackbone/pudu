//! Helpers shared by integration tests.

pub mod constant;
pub mod embedding;

use pudu::config::{Config, SkillGlobs};
use std::fs;
use std::path::{Path, PathBuf};

/// Builds the default config with every `skills_glob` list entry set to `globs`.
pub fn build_config_with_globs(globs: &[&str]) -> Config {
    Config {
        skills_glob: SkillGlobs::Multiple(globs.iter().map(|glob| (*glob).to_string()).collect()),
        ..Config::default()
    }
}

/// Builds an absolute path from a fixture path relative to the crate root.
pub fn build_fixture_path(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
}

/// Copies a fixture tree recursively into a destination directory.
pub fn copy_tree(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).expect("create destination");
    for entry in fs::read_dir(source).expect("read fixture directory") {
        let entry = entry.expect("fixture entry");
        let target = destination.join(entry.file_name());
        if entry.file_type().expect("file type").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target).expect("copy fixture file");
        }
    }
}
