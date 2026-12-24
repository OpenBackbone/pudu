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
use std::fs;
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

/// A validated skill glob pattern and its leading literal path components.
struct SkillGlob {
    matcher: GlobMatcher,
    literal_components: Vec<String>,
    literal_is_complete: bool,
}

/// Literal glob path components grouped into a trie.
#[derive(Default)]
struct GlobTailTrie {
    directory_group: Option<usize>,
    file_group: Option<usize>,
    children: BTreeMap<String, GlobTailTrie>,
}

/// Walk starts, each mapped to bases and the glob groups matched relative to them.
type GlobStarts = BTreeMap<PathBuf, BTreeMap<PathBuf, BTreeSet<usize>>>;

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
    let name = entry.file_name().to_string_lossy();
    if !is_excluded_name(name.as_ref(), excludes) {
        return false;
    }
    let file_type = entry.file_type();
    file_type.is_dir() || (file_type.is_symlink() && entry.path().is_dir())
}

fn walk_files<'a, F, G>(
    start: &'a Path,
    excludes: &'a [String],
    mut on_excluded_directory: F,
    mut on_symlink_directory: G,
) -> impl Iterator<Item = Result<PathBuf, Error>> + 'a
where
    F: FnMut(&Path) + 'a,
    G: FnMut(&Path) + 'a,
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
                Ok(entry) => {
                    let path = entry.path();
                    if entry.file_type().is_symlink() && path.is_dir() {
                        on_symlink_directory(path);
                    }
                    None
                }
                Err(error) => Some(Err(error)),
            }
        })
}

fn is_skill_file_name(file_name: &OsStr) -> bool {
    file_name == OsStr::new(SKILL_FILE_NAME)
}

fn collect_walked_files(
    root: &Path,
    excludes: &[String],
    agents_directories: &mut BTreeMap<PathBuf, String>,
    excluded_directories: &mut BTreeSet<PathBuf>,
    symlink_directories: &mut BTreeSet<PathBuf>,
    skill_files: &mut BTreeSet<PathBuf>,
) -> Result<(), Error> {
    for path in walk_files(
        root,
        excludes,
        |path| {
            excluded_directories.insert(path.to_path_buf());
        },
        |path| {
            symlink_directories.insert(path.to_path_buf());
        },
    ) {
        let path = path?;
        let Some(file_name) = path.file_name() else {
            continue;
        };
        if file_name == OsStr::new(AGENTS_FILE_NAME)
            && let (Some(parent), Some(display)) = (path.parent(), build_display_path(root, &path))
        {
            agents_directories.insert(parent.to_path_buf(), display);
        }
        if is_skill_file_name(file_name) {
            skill_files.insert(path);
        }
    }
    Ok(())
}

fn crosses_only_literal_excluded_directories(
    display: &str,
    literal_components: &[String],
    excludes: &[String],
) -> bool {
    let Some((directories, _)) = display.rsplit_once(PATH_SEPARATOR) else {
        return true;
    };
    if directories.is_empty() {
        return true;
    }
    directories
        .split(PATH_SEPARATOR)
        .enumerate()
        .all(|(index, component)| {
            !is_excluded_name(component, excludes)
                || literal_components.get(index).map(String::as_str) == Some(component)
        })
}

fn matches_skill_glob(display: &str, glob: &SkillGlob, excludes: &[String]) -> bool {
    glob.matcher.is_match(display)
        && crosses_only_literal_excluded_directories(display, &glob.literal_components, excludes)
}

fn matches_any_skill_glob(display: &str, globs: &[SkillGlob], excludes: &[String]) -> bool {
    globs
        .iter()
        .any(|glob| matches_skill_glob(display, glob, excludes))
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
    globs: &[SkillGlob],
    excludes: &[String],
    agents_directories: &BTreeMap<PathBuf, String>,
) -> SkillOwner {
    let mut ancestor = skill_path.parent();
    let mut matched_ancestor = false;
    while let Some(directory) = ancestor {
        if let Some(display) = build_display_path(directory, skill_path)
            && matches_any_skill_glob(&display, globs, excludes)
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

/// Collects leading literal components and reports whether they cover the whole pattern.
fn collect_literal_components(pattern: &str) -> (Vec<String>, bool) {
    let mut components = Vec::new();
    for component in pattern.split(PATH_SEPARATOR) {
        if component
            .chars()
            .any(|character| GLOB_SPECIAL_CHARACTERS.contains(&character))
        {
            return (components, false);
        }
        components.push(component.to_string());
    }
    (components, true)
}

fn build_glob_start(base: &Path, literal_components: &[String]) -> PathBuf {
    literal_components
        .iter()
        .fold(base.to_path_buf(), |path, component| path.join(component))
}

fn find_excluded_component_index(
    literal_components: &[String],
    excludes: &[String],
) -> Option<usize> {
    literal_components
        .iter()
        .position(|component| is_excluded_name(component, excludes))
}

fn insert_glob_tail(
    trie: &mut GlobTailTrie,
    components: &[String],
    group_index: usize,
    literal_is_complete: bool,
) {
    let mut node = trie;
    for component in components {
        node = node.children.entry(component.clone()).or_default();
    }
    if literal_is_complete {
        node.file_group = Some(group_index);
    } else {
        node.directory_group = Some(group_index);
    }
}

/// Groups excluded-prefix globs by literal prefix and indexes their literal
/// paths in a base trie and per-excluded-prefix tail tries.
fn build_glob_groups(
    globs: &[SkillGlob],
    excludes: &[String],
) -> (
    Vec<Vec<usize>>,
    GlobTailTrie,
    BTreeMap<PathBuf, GlobTailTrie>,
) {
    let mut groups: Vec<Vec<usize>> = Vec::new();
    let mut group_by_literal: BTreeMap<(Vec<String>, bool), usize> = BTreeMap::new();
    let mut literal_trie = GlobTailTrie::default();
    let mut tails_by_prefix: BTreeMap<PathBuf, GlobTailTrie> = BTreeMap::new();
    for (glob_index, glob) in globs.iter().enumerate() {
        let Some(excluded_index) =
            find_excluded_component_index(&glob.literal_components, excludes)
        else {
            continue;
        };
        let literal_key = (glob.literal_components.clone(), glob.literal_is_complete);
        let group_index = match group_by_literal.get(&literal_key) {
            Some(&index) => index,
            None => {
                let index = groups.len();
                group_by_literal.insert(literal_key, index);
                insert_glob_tail(
                    &mut literal_trie,
                    &glob.literal_components,
                    index,
                    glob.literal_is_complete,
                );
                let prefix =
                    build_glob_start(Path::new(""), &glob.literal_components[..=excluded_index]);
                insert_glob_tail(
                    tails_by_prefix.entry(prefix).or_default(),
                    &glob.literal_components[excluded_index + 1..],
                    index,
                    glob.literal_is_complete,
                );
                groups.push(Vec::new());
                index
            }
        };
        groups[group_index].push(glob_index);
    }
    (groups, literal_trie, tails_by_prefix)
}

fn insert_glob_start(starts: &mut GlobStarts, start: PathBuf, base: &Path, group_index: usize) {
    starts
        .entry(start)
        .or_default()
        .entry(base.to_path_buf())
        .or_default()
        .insert(group_index);
}

fn is_path_inside_root(path: &Path, canonical_root: &Path) -> bool {
    path.canonicalize()
        .is_ok_and(|canonical| canonical.starts_with(canonical_root))
}

fn is_directory_inside_root(path: &Path, canonical_root: &Path) -> bool {
    path.is_dir() && is_path_inside_root(path, canonical_root)
}

fn is_file_inside_root(path: &Path, canonical_root: &Path) -> bool {
    path.is_file() && is_path_inside_root(path, canonical_root)
}

fn has_directory_content(trie: &GlobTailTrie) -> bool {
    trie.directory_group.is_some() || !trie.children.is_empty()
}

fn collect_existing_glob_starts(
    starts: &mut GlobStarts,
    base: &Path,
    directory: &Path,
    trie: &GlobTailTrie,
    canonical_root: &Path,
) {
    if let Some(group_index) = trie.directory_group {
        insert_glob_start(starts, directory.to_path_buf(), base, group_index);
    }
    if trie.children.is_empty() {
        return;
    }
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    let mut remaining = trie.children.len();
    for entry in entries.flatten() {
        let Ok(file_name) = entry.file_name().into_string() else {
            continue;
        };
        let Some(child_trie) = trie.children.get(&file_name) else {
            continue;
        };
        remaining = remaining.saturating_sub(1);
        let child_path = entry.path();
        if let Some(group_index) = child_trie.file_group
            && is_file_inside_root(&child_path, canonical_root)
        {
            insert_glob_start(starts, child_path.clone(), base, group_index);
        }
        if has_directory_content(child_trie)
            && is_directory_inside_root(&child_path, canonical_root)
        {
            collect_existing_glob_starts(starts, base, &child_path, child_trie, canonical_root);
        }
        if remaining == 0 {
            break;
        }
    }
}

/// Maps every distinct walk start to its bases and glob groups, matching
/// actual directory entry names case-sensitively under each base and excluded
/// directory while keeping every traversed component inside the root.
fn build_glob_starts(
    root: &Path,
    canonical_root: &Path,
    base_directories: &BTreeSet<PathBuf>,
    excluded_directories: &BTreeSet<PathBuf>,
    symlink_directories: &BTreeSet<PathBuf>,
    literal_trie: &GlobTailTrie,
    tails_by_prefix: &BTreeMap<PathBuf, GlobTailTrie>,
) -> GlobStarts {
    let mut starts = GlobStarts::new();
    let mut literal_bases = base_directories.clone();
    for symlink in symlink_directories {
        let Some(parent) = symlink.parent() else {
            continue;
        };
        for base in parent.ancestors() {
            if !base.starts_with(root) {
                break;
            }
            if is_directory_inside_root(base, canonical_root) {
                literal_bases.insert(base.to_path_buf());
            }
            if base == root {
                break;
            }
        }
    }
    for base in &literal_bases {
        collect_existing_glob_starts(&mut starts, base, base, literal_trie, canonical_root);
    }
    for directory in excluded_directories {
        if !is_directory_inside_root(directory, canonical_root) {
            continue;
        }
        for base in directory.ancestors() {
            if !base.starts_with(root) {
                break;
            }
            let Ok(prefix) = directory.strip_prefix(base) else {
                continue;
            };
            if let Some(trie) = tails_by_prefix.get(prefix) {
                collect_existing_glob_starts(&mut starts, base, directory, trie, canonical_root);
            }
            if base == root {
                break;
            }
        }
    }
    starts
}

fn matches_glob_group(
    display: &str,
    group_indices: &BTreeSet<usize>,
    groups: &[Vec<usize>],
    globs: &[SkillGlob],
    excludes: &[String],
) -> bool {
    group_indices.iter().any(|&group_index| {
        groups[group_index]
            .iter()
            .any(|&glob_index| matches_skill_glob(display, &globs[glob_index], excludes))
    })
}

/// Walks each of the S distinct starts once and matches its files against the
/// attached glob groups; planning starts costs O(B + E * D * log P + L + R)
/// for B bases, E excluded directories at depth D, P excluded prefixes, L
/// traversed literal-trie nodes and R listed directory entries.
fn expand_skill_globs(
    root: &Path,
    base_directories: &BTreeSet<PathBuf>,
    excluded_directories: &BTreeSet<PathBuf>,
    symlink_directories: &BTreeSet<PathBuf>,
    globs: &[SkillGlob],
    excludes: &[String],
    skill_files: &mut BTreeSet<PathBuf>,
) -> Result<(), Error> {
    let canonical_root = root.canonicalize().map_err(|error| Error::Walk {
        path: root.to_path_buf(),
        message: error.to_string(),
    })?;
    let (groups, literal_trie, tails_by_prefix) = build_glob_groups(globs, excludes);
    let starts = build_glob_starts(
        root,
        &canonical_root,
        base_directories,
        excluded_directories,
        symlink_directories,
        &literal_trie,
        &tails_by_prefix,
    );
    for (start, base_groups) in &starts {
        let Ok(canonical_start) = start.canonicalize() else {
            continue;
        };
        if !canonical_start.starts_with(&canonical_root) {
            continue;
        }
        for path in walk_files(&canonical_start, excludes, |_| {}, |_| {}) {
            let path = path?;
            let Ok(relative) = path.strip_prefix(&canonical_start) else {
                continue;
            };
            let mapped_path = if relative.as_os_str().is_empty() {
                start.clone()
            } else {
                start.join(relative)
            };
            let Some(file_name) = mapped_path.file_name() else {
                continue;
            };
            if !is_skill_file_name(file_name) {
                continue;
            }
            let matched = base_groups.iter().any(|(base, group_indices)| {
                let Some(display) = build_display_path(base, &mapped_path) else {
                    return false;
                };
                matches_glob_group(&display, group_indices, &groups, globs, excludes)
            });
            if matched {
                skill_files.insert(mapped_path);
            }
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
    let skill_globs = globs
        .iter()
        .map(|glob| {
            let (literal_components, literal_is_complete) = collect_literal_components(glob);
            Ok::<SkillGlob, Error>(SkillGlob {
                matcher: build_matcher(glob)?,
                literal_components,
                literal_is_complete,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut agents_directories: BTreeMap<PathBuf, String> = BTreeMap::new();
    let mut excluded_directories: BTreeSet<PathBuf> = BTreeSet::new();
    let mut symlink_directories: BTreeSet<PathBuf> = BTreeSet::new();
    let mut skill_files: BTreeSet<PathBuf> = BTreeSet::new();
    collect_walked_files(
        root,
        &config.exclude,
        &mut agents_directories,
        &mut excluded_directories,
        &mut symlink_directories,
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
        &symlink_directories,
        &skill_globs,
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
        match find_skill_owner(
            root,
            &path,
            &skill_globs,
            &config.exclude,
            &agents_directories,
        ) {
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
