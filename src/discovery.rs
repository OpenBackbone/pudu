//! Finds AGENTS.md units and the skills they own.

use crate::Error;
use crate::config::{Config, build_config_error};
use crate::constant::{
    AGENTS_FILE_NAME, CONFIG_FILE_NAME, GLOB_SPECIAL_CHARACTERS, PATH_SEPARATOR, ROOT_DISPLAY,
    SKILL_FILE_NAME,
};
use globset::{GlobBuilder, GlobMatcher};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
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

fn is_excluded_name(name: &str, excludes: &[String]) -> bool {
    excludes.iter().any(|excluded| excluded == name)
}

fn should_exclude(entry: &DirEntry, excludes: &[String]) -> bool {
    if entry.depth() == 0 {
        return false;
    }
    if !entry.file_type().is_dir() {
        return false;
    }
    let name = entry.file_name().to_string_lossy();
    is_excluded_name(name.as_ref(), excludes)
}

fn walk_files<'a, F>(
    start: &'a Path,
    excludes: &'a [String],
    mut on_excluded_directory: F,
) -> impl Iterator<Item = Result<PathBuf, Error>> + 'a
where
    F: FnMut(&Path) + 'a,
{
    WalkDir::new(start)
        .into_iter()
        .filter_entry(move |entry| {
            if !should_exclude(entry, excludes) {
                return true;
            }
            on_excluded_directory(entry.path());
            false
        })
        .filter_map(move |entry| {
            let entry = entry.map_err(|error| Error::Walk {
                path: start.to_path_buf(),
                message: error.to_string(),
            });
            match entry {
                Ok(entry) if entry.file_type().is_file() => Some(Ok(entry.into_path())),
                Ok(_) => None,
                Err(error) => Some(Err(error)),
            }
        })
}

fn collect_walked_files(
    root: &Path,
    excludes: &[String],
    agents_directories: &mut BTreeMap<PathBuf, String>,
    excluded_directories: &mut BTreeSet<PathBuf>,
    skill_files: &mut BTreeSet<PathBuf>,
) -> Result<(), Error> {
    for path in walk_files(root, excludes, |path| {
        excluded_directories.insert(path.to_path_buf());
    }) {
        let path = path?;
        let Some(file_name) = path.file_name() else {
            continue;
        };
        if file_name == OsStr::new(AGENTS_FILE_NAME)
            && let (Some(parent), Some(display)) = (path.parent(), build_display_path(root, &path))
        {
            agents_directories.insert(parent.to_path_buf(), display);
        }
        if file_name == OsStr::new(SKILL_FILE_NAME) {
            skill_files.insert(path);
        }
    }
    Ok(())
}

fn matches_any_matcher(matchers: &[GlobMatcher], display: &str) -> bool {
    matchers.iter().any(|matcher| matcher.is_match(display))
}

/// Where a discovered skill file belongs.
enum SkillOwner {
    /// The nearest ancestor unit whose globs match the skill path.
    Unit(PathBuf),
    /// A glob matches relative to an ancestor, but none is a unit.
    Orphan,
    /// No ancestor matches any skill glob.
    Unmatched,
}

/// Finds the nearest ancestor unit whose globs match the skill path.
fn find_skill_owner(
    root: &Path,
    skill_path: &Path,
    matchers: &[GlobMatcher],
    agents_directories: &BTreeMap<PathBuf, String>,
) -> SkillOwner {
    let mut ancestor = skill_path.parent();
    let mut matched_ancestor = false;
    while let Some(directory) = ancestor {
        if let Some(display) = build_display_path(directory, skill_path)
            && matches_any_matcher(matchers, &display)
        {
            if agents_directories.contains_key(directory) {
                return SkillOwner::Unit(directory.to_path_buf());
            }
            matched_ancestor = true;
        }
        if directory == root {
            break;
        }
        ancestor = directory.parent();
    }
    match matched_ancestor {
        true => SkillOwner::Orphan,
        false => SkillOwner::Unmatched,
    }
}

fn collect_literal_components(pattern: &str) -> Vec<&str> {
    pattern
        .split(PATH_SEPARATOR)
        .take_while(|component| {
            !component
                .chars()
                .any(|character| GLOB_SPECIAL_CHARACTERS.contains(&character))
        })
        .collect()
}

fn build_glob_start(base: &Path, literal_components: &[&str]) -> PathBuf {
    literal_components
        .iter()
        .fold(base.to_path_buf(), |path, component| path.join(component))
}

fn find_excluded_component_index(
    literal_components: &[&str],
    excludes: &[String],
) -> Option<usize> {
    literal_components
        .iter()
        .position(|component| is_excluded_name(component, excludes))
}

fn add_excluded_glob_bases(
    bases: &mut BTreeSet<PathBuf>,
    root: &Path,
    literal_components: &[&str],
    excluded_index: usize,
    excluded_directories: &BTreeSet<PathBuf>,
) {
    let excluded_prefix = &literal_components[..=excluded_index];
    for directory in excluded_directories {
        let Ok(relative) = directory.strip_prefix(root) else {
            continue;
        };
        let components: Vec<&OsStr> = relative
            .components()
            .map(|component| component.as_os_str())
            .collect();
        if components.len() < excluded_prefix.len() {
            continue;
        }
        let split = components.len() - excluded_prefix.len();
        let (base_components, suffix) = components.split_at(split);
        let matches_prefix = suffix
            .iter()
            .zip(excluded_prefix)
            .all(|(component, expected)| *component == OsStr::new(expected));
        if !matches_prefix {
            continue;
        }
        let mut base = root.to_path_buf();
        for component in base_components {
            base.push(component);
        }
        bases.insert(base);
    }
}

fn collect_glob_skill_files(
    canonical_root: &Path,
    base: &Path,
    literal_components: &[&str],
    excludes: &[String],
    matcher: &GlobMatcher,
    skill_files: &mut BTreeSet<PathBuf>,
) -> Result<(), Error> {
    let start = build_glob_start(base, literal_components);
    let Ok(canonical_start) = start.canonicalize() else {
        return Ok(());
    };
    if !canonical_start.starts_with(canonical_root) {
        return Ok(());
    }
    for path in walk_files(&canonical_start, excludes, |_| {}) {
        let path = path?;
        let Some(file_name) = path.file_name() else {
            continue;
        };
        if file_name != OsStr::new(SKILL_FILE_NAME) {
            continue;
        }
        let Ok(relative) = path.strip_prefix(&canonical_start) else {
            continue;
        };
        let path = start.join(relative);
        let Some(display) = build_display_path(base, &path) else {
            continue;
        };
        if matcher.is_match(&display) {
            skill_files.insert(path);
        }
    }
    Ok(())
}

fn expand_skill_globs(
    root: &Path,
    base_directories: &BTreeSet<PathBuf>,
    excluded_directories: &BTreeSet<PathBuf>,
    globs: &[&str],
    matchers: &[GlobMatcher],
    excludes: &[String],
    skill_files: &mut BTreeSet<PathBuf>,
) -> Result<(), Error> {
    let canonical_root = root.canonicalize().map_err(|error| Error::Walk {
        path: root.to_path_buf(),
        message: error.to_string(),
    })?;
    for (glob, matcher) in globs.iter().zip(matchers) {
        let literal_components = collect_literal_components(glob);
        let Some(excluded_index) = find_excluded_component_index(&literal_components, excludes)
        else {
            continue;
        };
        let mut bases = base_directories.clone();
        add_excluded_glob_bases(
            &mut bases,
            root,
            &literal_components,
            excluded_index,
            excluded_directories,
        );
        for base in &bases {
            collect_glob_skill_files(
                &canonical_root,
                base,
                &literal_components,
                excludes,
                matcher,
                skill_files,
            )?;
        }
    }
    Ok(())
}

/// Walks the root and maps each skill to the unit at the same level.
pub fn discover(root: &Path, config: &Config) -> Result<Scope, Error> {
    let globs = config
        .skills_glob
        .get_globs()
        .map_err(|message| build_config_error(PathBuf::from(CONFIG_FILE_NAME), message))?;
    let matchers: Vec<GlobMatcher> = globs
        .iter()
        .map(|glob| build_matcher(glob))
        .collect::<Result<_, _>>()?;
    let mut agents_directories: BTreeMap<PathBuf, String> = BTreeMap::new();
    let mut excluded_directories: BTreeSet<PathBuf> = BTreeSet::new();
    let mut skill_files: BTreeSet<PathBuf> = BTreeSet::new();
    collect_walked_files(
        root,
        &config.exclude,
        &mut agents_directories,
        &mut excluded_directories,
        &mut skill_files,
    )?;

    let mut glob_bases = BTreeSet::new();
    glob_bases.insert(root.to_path_buf());
    for directory in agents_directories.keys() {
        glob_bases.insert(directory.clone());
    }
    expand_skill_globs(
        root,
        &glob_bases,
        &excluded_directories,
        &globs,
        &matchers,
        &config.exclude,
        &mut skill_files,
    )?;

    let mut owned_skills: BTreeMap<PathBuf, Vec<Skill>> = BTreeMap::new();
    let mut orphans: Vec<Skill> = Vec::new();
    for path in skill_files {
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
        match find_skill_owner(root, &path, &matchers, &agents_directories) {
            SkillOwner::Unit(owner) => owned_skills.entry(owner).or_default().push(skill),
            SkillOwner::Orphan => orphans.push(skill),
            SkillOwner::Unmatched => continue,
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
