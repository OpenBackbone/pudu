//! Finds AGENTS.md units and the skills they own.

use crate::Error;
use crate::config::Config;
use crate::constant::{
    AGENTS_FILE_NAME, CONFIG_FILE_NAME, EMPTY_SKILLS_GLOBS_MESSAGE, MULTIPLE_SKILLS_GLOBS_MESSAGE,
    PATH_SEPARATOR, ROOT_DISPLAY, SKILL_FILE_NAME,
};
use globset::{GlobBuilder, GlobMatcher};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use walkdir::{DirEntry, WalkDir};

/// A skill file and its id (the directory name holding `SKILL.md`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skill {
    /// Skill id, the name of the directory holding `SKILL.md`.
    pub id: String,
    /// Display path relative to the checked root.
    pub path: String,
}

/// A directory with an `AGENTS.md` and the skills at its own level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit {
    /// Display path of the unit directory; `.` for the root.
    pub directory: String,
    /// Display path of the unit's `AGENTS.md`.
    pub agents: String,
    /// Skills owned by this unit.
    pub skills: Vec<Skill>,
}

/// The discovered units and the skills no unit owns.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Scope {
    /// Units sorted by directory.
    pub units: Vec<Unit>,
    /// Skill files with no `AGENTS.md` at the same level.
    pub orphans: Vec<Skill>,
}

/// Builds a matcher that keeps `*` inside one path component.
pub fn build_matcher(pattern: &str) -> Result<GlobMatcher, Error> {
    GlobBuilder::new(pattern)
        .literal_separator(true)
        .build()
        .map(|glob| glob.compile_matcher())
        .map_err(|error| Error::Pattern {
            pattern: pattern.to_string(),
            message: error.to_string(),
        })
}

fn build_relative_display(relative: &Path) -> String {
    let parts: Vec<String> = relative
        .components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect();
    parts.join(PATH_SEPARATOR)
}

/// Converts a path to forward-slash display form relative to the root.
pub fn build_display_path(root: &Path, path: &Path) -> Option<String> {
    let relative = path.strip_prefix(root).ok()?;
    Some(build_relative_display(relative))
}

fn should_exclude(entry: &DirEntry, excludes: &[String]) -> bool {
    if entry.depth() == 0 {
        return false;
    }
    if !entry.file_type().is_dir() {
        return false;
    }
    let name = entry.file_name().to_string_lossy();
    excludes.iter().any(|excluded| excluded == name.as_ref())
}

fn find_owner_directory(root: &Path, skill_path: &Path, matcher: &GlobMatcher) -> Option<PathBuf> {
    let mut ancestor = skill_path.parent()?;
    loop {
        let relative = skill_path.strip_prefix(ancestor).ok()?;
        let relative_text = build_relative_display(relative);
        if matcher.is_match(&relative_text) {
            return Some(ancestor.to_path_buf());
        }
        if ancestor == root {
            return None;
        }
        ancestor = ancestor.parent()?;
    }
}

/// Walks the root and maps each skill to the unit at the same level.
pub fn discover(root: &Path, config: &Config) -> Result<Scope, Error> {
    let globs = config.skills_glob.get_globs();
    let glob = match globs {
        [] => {
            return Err(Error::Config {
                path: PathBuf::from(CONFIG_FILE_NAME),
                message: EMPTY_SKILLS_GLOBS_MESSAGE.to_string(),
            });
        }
        [glob] => glob.as_str(),
        _ => {
            return Err(Error::Config {
                path: PathBuf::from(CONFIG_FILE_NAME),
                message: MULTIPLE_SKILLS_GLOBS_MESSAGE.to_string(),
            });
        }
    };
    let matcher = build_matcher(glob)?;
    let mut agents_directories: BTreeMap<PathBuf, String> = BTreeMap::new();
    let mut skill_files: Vec<PathBuf> = Vec::new();

    let walker = WalkDir::new(root)
        .into_iter()
        .filter_entry(|entry| !should_exclude(entry, &config.exclude));
    for entry in walker {
        let entry = entry.map_err(|error| Error::Walk {
            path: root.to_path_buf(),
            message: error.to_string(),
        })?;
        if !entry.file_type().is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.into_path();
        if name == AGENTS_FILE_NAME
            && let (Some(parent), Some(display)) = (path.parent(), build_display_path(root, &path))
        {
            agents_directories.insert(parent.to_path_buf(), display);
        }
        if name == SKILL_FILE_NAME {
            skill_files.push(path);
        }
    }
    skill_files.sort();

    let mut owned_skills: BTreeMap<PathBuf, Vec<Skill>> = BTreeMap::new();
    let mut orphans: Vec<Skill> = Vec::new();
    for path in skill_files {
        let Some(owner) = find_owner_directory(root, &path, &matcher) else {
            continue;
        };
        let Some(display) = build_display_path(root, &path) else {
            continue;
        };
        let Some(id) = path
            .parent()
            .and_then(|parent| parent.file_name())
            .map(|name| name.to_string_lossy().into_owned())
        else {
            continue;
        };
        let skill = Skill { id, path: display };
        if agents_directories.contains_key(&owner) {
            owned_skills.entry(owner).or_default().push(skill);
        } else {
            orphans.push(skill);
        }
    }

    let mut units = Vec::new();
    for (directory_path, agents) in &agents_directories {
        let directory_display = build_display_path(root, directory_path).unwrap_or_default();
        let directory = match directory_display.is_empty() {
            true => ROOT_DISPLAY.to_string(),
            false => directory_display,
        };
        let mut skills = owned_skills.remove(directory_path).unwrap_or_default();
        skills.sort_by(|left, right| left.id.cmp(&right.id));
        units.push(Unit {
            directory,
            agents: agents.clone(),
            skills,
        });
    }
    orphans.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(Scope { units, orphans })
}
