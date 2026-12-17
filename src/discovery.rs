//! Finds AGENTS.md units and the skills they own.

use crate::Error;
use crate::config::Config;
use crate::constant::{AGENTS_FILE_NAME, PATH_SEPARATOR, ROOT_DISPLAY, SKILL_FILE_NAME};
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
    pub dir: String,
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

/// Converts a path to forward-slash display form relative to the root.
pub fn display_path(root: &Path, path: &Path) -> Option<String> {
    let relative = path.strip_prefix(root).ok()?;
    let parts: Vec<String> = relative
        .components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect();
    Some(parts.join(PATH_SEPARATOR))
}

fn is_excluded(entry: &DirEntry, excludes: &[String]) -> bool {
    if entry.depth() == 0 {
        return false;
    }
    if !entry.file_type().is_dir() {
        return false;
    }
    let name = entry.file_name().to_string_lossy();
    excludes.iter().any(|excluded| excluded == name.as_ref())
}

fn owner_dir(root: &Path, skill_path: &Path, matcher: &GlobMatcher) -> Option<PathBuf> {
    let mut ancestor = skill_path.parent()?;
    loop {
        let relative = skill_path.strip_prefix(ancestor).ok()?;
        let text = display_path(Path::new(""), relative)?;
        if matcher.is_match(&text) {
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
    let matcher = build_matcher(&config.skills_glob)?;
    let mut agents_dirs: BTreeMap<PathBuf, String> = BTreeMap::new();
    let mut skill_files: Vec<PathBuf> = Vec::new();

    let walker = WalkDir::new(root)
        .into_iter()
        .filter_entry(|entry| !is_excluded(entry, &config.exclude));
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
            && let (Some(parent), Some(display)) = (path.parent(), display_path(root, &path))
        {
            agents_dirs.insert(parent.to_path_buf(), display);
        }
        if name == SKILL_FILE_NAME {
            skill_files.push(path);
        }
    }
    skill_files.sort();

    let mut owned: BTreeMap<PathBuf, Vec<Skill>> = BTreeMap::new();
    let mut orphans: Vec<Skill> = Vec::new();
    for path in skill_files {
        let Some(owner) = owner_dir(root, &path, &matcher) else {
            continue;
        };
        let Some(display) = display_path(root, &path) else {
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
        if agents_dirs.contains_key(&owner) {
            owned.entry(owner).or_default().push(skill);
        } else {
            orphans.push(skill);
        }
    }

    let mut units = Vec::new();
    for (dir_path, agents) in &agents_dirs {
        let dir = display_path(root, dir_path).unwrap_or_default();
        let dir = if dir.is_empty() {
            ROOT_DISPLAY.to_string()
        } else {
            dir
        };
        let mut skills = owned.remove(dir_path).unwrap_or_default();
        skills.sort_by(|left, right| left.id.cmp(&right.id));
        units.push(Unit {
            dir,
            agents: agents.clone(),
            skills,
        });
    }
    orphans.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(Scope { units, orphans })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn fixture_tree_assigns_skills_to_same_level_units() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/tree");
        let scope = discover(&root, &Config::default()).expect("discover");
        let units: Vec<(&str, Vec<&str>)> = scope
            .units
            .iter()
            .map(|unit| {
                (
                    unit.dir.as_str(),
                    unit.skills.iter().map(|skill| skill.id.as_str()).collect(),
                )
            })
            .collect();
        assert_eq!(
            units,
            vec![(ROOT_DISPLAY, vec!["alpha-skill"]), ("sub", vec!["beta"])]
        );
        let orphans: Vec<&str> = scope
            .orphans
            .iter()
            .map(|skill| skill.id.as_str())
            .collect();
        assert_eq!(orphans, vec!["orphan-skill"]);
    }

    #[test]
    fn literal_separator_keeps_star_in_one_component() {
        let matcher = build_matcher(crate::constant::DEFAULT_SKILLS_GLOB).expect("matcher");
        assert!(matcher.is_match(".opencode/skills/alpha/SKILL.md"));
        assert!(!matcher.is_match(".opencode/skills/alpha/nested/SKILL.md"));
        assert!(!matcher.is_match("sub/.opencode/skills/alpha/SKILL.md"));
    }
}
