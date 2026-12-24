//! Tests for skill ownership discovery.

use crate::common::build_config_with_globs;
use crate::common::build_fixture_path;
use crate::common::constant::{
    AGENTS_SOURCE, CHECK_EXCLUDED_GLOB_CASE_PATH, CHECK_EXCLUDED_GLOB_COPY_PATH,
    CHECK_EXCLUDED_GLOB_OWNER_PATH, CHECK_EXCLUDED_SKILL_GLOB_PATH, CHECK_MULTI_GLOB_PATH,
    CHECK_OVERLAPPING_GLOB_PATH, DUPLICATE_SKILL_ID, EXCLUDED_GLOB_ANCESTOR_GLOB,
    EXCLUDED_GLOB_ANCESTOR_NESTED_OVERLAP_GLOB, EXCLUDED_GLOB_ANCESTOR_OVERLAP_GLOB,
    EXCLUDED_GLOB_ANCESTORS_PATH, EXCLUDED_GLOB_CASE_OTHER_GLOB, EXCLUDED_GLOB_CASE_OTHER_SKILL_ID,
    EXCLUDED_GLOB_CASE_OTHER_SKILL_PATH, EXCLUDED_GLOB_CASE_WRONG_GLOB,
    EXCLUDED_GLOB_COPY_HIDDEN_ID, EXCLUDED_GLOB_COPY_PATTERN, EXCLUDED_GLOB_COPY_SKILL_ID,
    EXCLUDED_GLOB_FOO_SKILL_ID, EXCLUDED_GLOB_LITERAL_FILE_GLOB, EXCLUDED_GLOB_OWNER_BROAD_GLOB,
    EXCLUDED_GLOB_OWNER_LITERAL_GLOB, EXCLUDED_GLOB_OWNER_SKILL_PATH,
    EXCLUDED_GLOB_OWNER_SUB_DIRECTORY, EXCLUDED_GLOB_ROOT_ORPHAN_ID,
    EXCLUDED_GLOB_ROOT_ORPHAN_PATH, EXCLUDED_GLOB_SUB_ORPHAN_PATH, EXCLUDED_GLOB_UNIT_DIRECTORY,
    EXCLUDED_GLOB_UNIT_SKILL_ID, EXCLUDED_GLOB_UNIT_SKILL_PATH, EXCLUDED_SKILL_GLOB_DIRECTORY,
    EXCLUDED_SKILL_GLOB_IDS, EXCLUDED_SKILL_GLOB_OTTI, EXCLUDED_SKILL_GLOB_PUDU, FIXTURE_TREE_PATH,
    MULTI_GLOB_FIRST, MULTI_GLOB_FIRST_SKILL_ID, MULTI_GLOB_FIRST_SKILL_PATH, MULTI_GLOB_SECOND,
    MULTI_GLOB_SECOND_SKILL_ID, MULTI_GLOB_SECOND_SKILL_PATH, OVERLAPPING_SKILLS_GLOB,
    SKILL_SOURCE, SKILLS_GLOB_EMPTY_CONFIG_TOML, SKILLS_GLOB_LIST_FIRST, SYMLINK_ESCAPE_DIRECTORY,
    SYMLINK_ESCAPE_GLOB, SYMLINK_ESCAPE_LINK, SYMLINK_ESCAPE_SKILL_ID, SYMLINK_EXCLUDED_ANCESTOR,
    SYMLINK_EXCLUDED_GLOB, SYMLINK_EXCLUDED_SKILL_DIRECTORY, SYMLINK_EXCLUDED_SKILL_PATH,
    SYMLINK_EXCLUDED_TARGET_DIRECTORY, SYMLINK_LITERAL_NON_SKILL_FILE,
    SYMLINK_LITERAL_NON_SKILL_GLOB, SYMLINK_LITERAL_SKILL_DIRECTORY, SYMLINK_LITERAL_SKILL_GLOB,
    SYMLINK_LITERAL_SKILL_TARGET, SYMLINK_LOOP_BACK, SYMLINK_LOOP_GLOB, SYMLINK_LOOP_LINK,
    SYMLINK_PREFIX_EXCLUDED_GLOB, SYMLINK_PREFIX_LINK, SYMLINK_PREFIX_SKILL_DIRECTORY,
    SYMLINK_PREFIX_SKILL_PATH, SYMLINK_PREFIX_TARGET_DIRECTORY, SYMLINK_PREFIX_TARGET_PARENT,
    SYMLINK_ROOT_DIRECTORY, SYMLINK_SKILL_DIRECTORY,
};
use pudu::config::{Config, SkillGlobs};
use pudu::constant::{
    AGENTS_FILE_NAME, DEFAULT_SKILLS_GLOB, EMPTY_SKILLS_GLOBS_MESSAGE, PARENT_DIRECTORY_COMPONENT,
    ROOT_DISPLAY, SKILL_FILE_NAME,
};
use pudu::discovery::{build_matcher, discover};
#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::symlink;
#[cfg(unix)]
use std::path::PathBuf;

#[test]
fn fixture_tree_assigns_skills_to_same_level_units() {
    let root = build_fixture_path(FIXTURE_TREE_PATH);
    let scope = discover(&root, &Config::default()).expect("discover");
    let units: Vec<(&str, Vec<&str>)> = scope
        .units
        .iter()
        .map(|unit| {
            (
                unit.directory.as_str(),
                unit.skills.iter().map(|skill| skill.id.as_str()).collect(),
            )
        })
        .collect();
    assert_eq!(
        units,
        vec![(".", vec!["alpha-skill"]), ("sub", vec!["beta"])]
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
    let matcher = build_matcher(DEFAULT_SKILLS_GLOB).expect("matcher");
    assert!(matcher.is_match(".opencode/skills/alpha/SKILL.md"));
    assert!(!matcher.is_match(".opencode/skills/alpha/nested/SKILL.md"));
    assert!(!matcher.is_match("sub/.opencode/skills/alpha/SKILL.md"));
}

#[test]
fn empty_skills_glob_list_is_rejected_by_discovery() {
    let config: Config = toml::from_str(SKILLS_GLOB_EMPTY_CONFIG_TOML).expect("parse");
    let root = build_fixture_path(FIXTURE_TREE_PATH);
    let error = discover(&root, &config).expect_err("empty skills_glob list must fail");
    assert!(error.to_string().contains(EMPTY_SKILLS_GLOBS_MESSAGE));
}

#[test]
fn multi_glob_list_discovers_skills_from_every_directory() {
    let config = build_config_with_globs(&[MULTI_GLOB_FIRST, MULTI_GLOB_SECOND]);
    let root = build_fixture_path(CHECK_MULTI_GLOB_PATH);
    let scope = discover(&root, &config).expect("discover");
    assert_eq!(scope.units.len(), 1);
    assert_eq!(scope.units[0].directory, ROOT_DISPLAY);
    let skills = &scope.units[0].skills;
    let ids: Vec<&str> = skills.iter().map(|skill| skill.id.as_str()).collect();
    assert_eq!(
        ids,
        vec![MULTI_GLOB_FIRST_SKILL_ID, MULTI_GLOB_SECOND_SKILL_ID]
    );
    let paths: Vec<&str> = skills.iter().map(|skill| skill.path.as_str()).collect();
    assert_eq!(
        paths,
        vec![MULTI_GLOB_FIRST_SKILL_PATH, MULTI_GLOB_SECOND_SKILL_PATH]
    );
    assert!(scope.orphans.is_empty());
}

#[test]
fn single_string_skills_glob_still_discovers_skills() {
    let config = Config {
        skills_glob: SkillGlobs::Single(MULTI_GLOB_FIRST.to_string()),
        ..Config::default()
    };
    let root = build_fixture_path(CHECK_MULTI_GLOB_PATH);
    let scope = discover(&root, &config).expect("discover");
    let ids: Vec<&str> = scope.units[0]
        .skills
        .iter()
        .map(|skill| skill.id.as_str())
        .collect();
    assert_eq!(ids, vec![MULTI_GLOB_FIRST_SKILL_ID]);
}

#[test]
fn broad_glob_does_not_enter_excluded_directories() {
    let config = build_config_with_globs(&[EXCLUDED_GLOB_COPY_PATTERN]);
    let root = build_fixture_path(CHECK_EXCLUDED_GLOB_COPY_PATH);
    let scope = discover(&root, &config).expect("discover");
    assert_eq!(scope.units.len(), 1);
    let ids: Vec<&str> = scope.units[0]
        .skills
        .iter()
        .map(|skill| skill.id.as_str())
        .collect();
    assert_eq!(ids, vec![EXCLUDED_GLOB_COPY_SKILL_ID]);
    assert!(!ids.contains(&EXCLUDED_GLOB_COPY_HIDDEN_ID));
    assert!(scope.orphans.is_empty());
}

#[test]
fn globs_find_skills_inside_excluded_directories() {
    let mut config = build_config_with_globs(&[
        SKILLS_GLOB_LIST_FIRST,
        EXCLUDED_SKILL_GLOB_PUDU,
        EXCLUDED_SKILL_GLOB_OTTI,
    ]);
    config
        .exclude
        .push(EXCLUDED_SKILL_GLOB_DIRECTORY.to_string());
    let root = build_fixture_path(CHECK_EXCLUDED_SKILL_GLOB_PATH);
    let scope = discover(&root, &config).expect("discover");
    assert_eq!(scope.units.len(), 1);
    assert_eq!(scope.units[0].directory, ROOT_DISPLAY);
    let ids: Vec<&str> = scope.units[0]
        .skills
        .iter()
        .map(|skill| skill.id.as_str())
        .collect();
    assert_eq!(ids, EXCLUDED_SKILL_GLOB_IDS);
    assert!(scope.orphans.is_empty());
}

#[test]
fn excluded_glob_expands_from_non_unit_ancestor() {
    let config = build_config_with_globs(&[EXCLUDED_GLOB_ANCESTOR_GLOB]);
    let root = build_fixture_path(EXCLUDED_GLOB_ANCESTORS_PATH);
    let scope = discover(&root, &config).expect("discover");
    let orphans: Vec<(&str, &str)> = scope
        .orphans
        .iter()
        .map(|skill| (skill.id.as_str(), skill.path.as_str()))
        .collect();
    assert_eq!(
        orphans,
        vec![
            (EXCLUDED_GLOB_ROOT_ORPHAN_ID, EXCLUDED_GLOB_ROOT_ORPHAN_PATH),
            (EXCLUDED_GLOB_FOO_SKILL_ID, EXCLUDED_GLOB_SUB_ORPHAN_PATH),
        ]
    );
    assert_eq!(scope.units.len(), 1);
    assert_eq!(scope.units[0].directory, EXCLUDED_GLOB_UNIT_DIRECTORY);
}

#[test]
fn excluded_literal_file_glob_finds_non_unit_orphan() {
    let config = build_config_with_globs(&[EXCLUDED_GLOB_LITERAL_FILE_GLOB]);
    let root = build_fixture_path(EXCLUDED_GLOB_ANCESTORS_PATH);
    let scope = discover(&root, &config).expect("discover");
    let orphans: Vec<(&str, &str)> = scope
        .orphans
        .iter()
        .map(|skill| (skill.id.as_str(), skill.path.as_str()))
        .collect();
    assert_eq!(
        orphans,
        vec![(EXCLUDED_GLOB_FOO_SKILL_ID, EXCLUDED_GLOB_SUB_ORPHAN_PATH)]
    );
    assert_eq!(scope.units.len(), 1);
    assert_eq!(scope.units[0].directory, EXCLUDED_GLOB_UNIT_DIRECTORY);
    assert!(scope.units[0].skills.is_empty());
}

#[test]
fn excluded_glob_still_finds_root_and_unit_skills() {
    let config = build_config_with_globs(&[EXCLUDED_GLOB_ANCESTOR_GLOB]);
    let root = build_fixture_path(EXCLUDED_GLOB_ANCESTORS_PATH);
    let scope = discover(&root, &config).expect("discover");
    assert_eq!(scope.units.len(), 1);
    assert_eq!(scope.units[0].directory, EXCLUDED_GLOB_UNIT_DIRECTORY);
    let unit_skills: Vec<(&str, &str)> = scope.units[0]
        .skills
        .iter()
        .map(|skill| (skill.id.as_str(), skill.path.as_str()))
        .collect();
    assert_eq!(
        unit_skills,
        vec![(EXCLUDED_GLOB_UNIT_SKILL_ID, EXCLUDED_GLOB_UNIT_SKILL_PATH)]
    );
    assert!(scope.orphans.iter().any(|skill| {
        skill.id.as_str() == EXCLUDED_GLOB_ROOT_ORPHAN_ID
            && skill.path.as_str() == EXCLUDED_GLOB_ROOT_ORPHAN_PATH
    }));
}

#[test]
fn overlapping_excluded_globs_share_a_start() {
    let config = build_config_with_globs(&[
        EXCLUDED_GLOB_ANCESTOR_GLOB,
        EXCLUDED_GLOB_ANCESTOR_OVERLAP_GLOB,
        EXCLUDED_GLOB_ANCESTOR_NESTED_OVERLAP_GLOB,
    ]);
    let root = build_fixture_path(EXCLUDED_GLOB_ANCESTORS_PATH);
    let scope = discover(&root, &config).expect("discover");
    let orphans: Vec<(&str, &str)> = scope
        .orphans
        .iter()
        .map(|skill| (skill.id.as_str(), skill.path.as_str()))
        .collect();
    assert_eq!(
        orphans,
        vec![
            (EXCLUDED_GLOB_ROOT_ORPHAN_ID, EXCLUDED_GLOB_ROOT_ORPHAN_PATH),
            (EXCLUDED_GLOB_FOO_SKILL_ID, EXCLUDED_GLOB_SUB_ORPHAN_PATH),
        ]
    );
    assert_eq!(scope.units.len(), 1);
    assert_eq!(scope.units[0].directory, EXCLUDED_GLOB_UNIT_DIRECTORY);
    let unit_skills: Vec<(&str, &str)> = scope.units[0]
        .skills
        .iter()
        .map(|skill| (skill.id.as_str(), skill.path.as_str()))
        .collect();
    assert_eq!(
        unit_skills,
        vec![(EXCLUDED_GLOB_UNIT_SKILL_ID, EXCLUDED_GLOB_UNIT_SKILL_PATH)]
    );
}

#[test]
fn literal_excluded_glob_owner_is_not_stolen_by_broad_glob() {
    let config = build_config_with_globs(&[
        EXCLUDED_GLOB_OWNER_LITERAL_GLOB,
        EXCLUDED_GLOB_OWNER_BROAD_GLOB,
    ]);
    let root = build_fixture_path(CHECK_EXCLUDED_GLOB_OWNER_PATH);
    let scope = discover(&root, &config).expect("discover");
    assert_eq!(scope.units.len(), 2);
    assert_eq!(scope.units[0].directory, ROOT_DISPLAY);
    let root_skills: Vec<(&str, &str)> = scope.units[0]
        .skills
        .iter()
        .map(|skill| (skill.id.as_str(), skill.path.as_str()))
        .collect();
    assert_eq!(
        root_skills,
        vec![(EXCLUDED_GLOB_FOO_SKILL_ID, EXCLUDED_GLOB_OWNER_SKILL_PATH)]
    );
    assert_eq!(scope.units[1].directory, EXCLUDED_GLOB_OWNER_SUB_DIRECTORY);
    assert!(scope.units[1].skills.is_empty());
    assert!(scope.orphans.is_empty());
}

#[test]
fn excluded_glob_descent_is_case_sensitive() {
    let root = build_fixture_path(CHECK_EXCLUDED_GLOB_CASE_PATH);
    let wrong_case_config = build_config_with_globs(&[EXCLUDED_GLOB_CASE_WRONG_GLOB]);
    let scope = discover(&root, &wrong_case_config).expect("discover");
    assert_eq!(scope.units.len(), 1);
    assert!(scope.units[0].skills.is_empty());
    assert!(scope.orphans.is_empty());

    let config =
        build_config_with_globs(&[EXCLUDED_GLOB_CASE_WRONG_GLOB, EXCLUDED_GLOB_CASE_OTHER_GLOB]);
    let scope = discover(&root, &config).expect("discover");
    assert_eq!(scope.units.len(), 1);
    let skills: Vec<(&str, &str)> = scope.units[0]
        .skills
        .iter()
        .map(|skill| (skill.id.as_str(), skill.path.as_str()))
        .collect();
    assert_eq!(
        skills,
        vec![(
            EXCLUDED_GLOB_CASE_OTHER_SKILL_ID,
            EXCLUDED_GLOB_CASE_OTHER_SKILL_PATH
        )]
    );
    assert!(scope.orphans.is_empty());
}

#[test]
fn overlapping_globs_assign_skill_to_nearest_unit() {
    let config = build_config_with_globs(&[EXCLUDED_GLOB_ANCESTOR_GLOB, OVERLAPPING_SKILLS_GLOB]);
    let root = build_fixture_path(CHECK_OVERLAPPING_GLOB_PATH);
    let scope = discover(&root, &config).expect("discover");
    assert_eq!(scope.units.len(), 1);
    assert_eq!(scope.units[0].directory, ROOT_DISPLAY);
    let ids: Vec<&str> = scope.units[0]
        .skills
        .iter()
        .map(|skill| skill.id.as_str())
        .collect();
    assert_eq!(ids, vec![DUPLICATE_SKILL_ID]);
    assert!(scope.orphans.is_empty());
}

#[cfg(unix)]
#[test]
fn glob_start_symlink_outside_root_is_skipped() {
    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path().join(SYMLINK_ROOT_DIRECTORY);
    let outside = temp.path().join(SYMLINK_ESCAPE_LINK);
    let excluded_directory = root.join(SYMLINK_ESCAPE_DIRECTORY);
    let outside_skill = outside
        .join(SYMLINK_SKILL_DIRECTORY)
        .join(SYMLINK_ESCAPE_SKILL_ID);
    fs::create_dir_all(&excluded_directory).expect("create excluded directory");
    fs::create_dir_all(&outside_skill).expect("create outside skill directory");
    fs::write(root.join(AGENTS_FILE_NAME), AGENTS_SOURCE).expect("write agents file");
    fs::write(outside_skill.join(SKILL_FILE_NAME), SKILL_SOURCE).expect("write outside skill");
    symlink(&outside, excluded_directory.join(SYMLINK_ESCAPE_LINK)).expect("create symlink");
    let config = build_config_with_globs(&[SYMLINK_ESCAPE_GLOB]);
    let scope = discover(&root, &config).expect("discover");
    assert_eq!(scope.units.len(), 1);
    assert!(scope.units[0].skills.is_empty());
    assert!(scope.orphans.is_empty());
}

#[cfg(unix)]
#[test]
fn glob_start_symlink_loop_outside_root_is_skipped() {
    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path().join(SYMLINK_ROOT_DIRECTORY);
    let outside = temp.path().join(SYMLINK_ESCAPE_LINK);
    let excluded_directory = root.join(SYMLINK_ESCAPE_DIRECTORY);
    let skill_directory = root.join(SYMLINK_SKILL_DIRECTORY);
    fs::create_dir_all(&excluded_directory).expect("create excluded directory");
    fs::create_dir_all(&outside).expect("create outside directory");
    fs::create_dir_all(&skill_directory).expect("create skill directory");
    fs::write(root.join(AGENTS_FILE_NAME), AGENTS_SOURCE).expect("write agents file");
    fs::write(skill_directory.join(SKILL_FILE_NAME), SKILL_SOURCE).expect("write skill");
    symlink(&outside, excluded_directory.join(SYMLINK_LOOP_LINK)).expect("create outside symlink");
    symlink(&root, outside.join(SYMLINK_LOOP_BACK)).expect("create back symlink");
    let config = build_config_with_globs(&[SYMLINK_LOOP_GLOB]);
    let scope = discover(&root, &config).expect("discover");
    assert_eq!(scope.units.len(), 1);
    assert!(scope.units[0].skills.is_empty());
    assert!(scope.orphans.is_empty());
}

#[cfg(unix)]
fn build_literal_symlink_fixture() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path().join(SYMLINK_ROOT_DIRECTORY);
    let skill_directory = root
        .join(SYMLINK_ESCAPE_DIRECTORY)
        .join(SYMLINK_SKILL_DIRECTORY)
        .join(SYMLINK_LITERAL_SKILL_DIRECTORY);
    fs::create_dir_all(&skill_directory).expect("create skill directory");
    fs::write(root.join(AGENTS_FILE_NAME), AGENTS_SOURCE).expect("write agents file");
    (temp, root, skill_directory)
}

#[cfg(unix)]
#[test]
fn literal_glob_discovers_skill_symlink_with_other_target_name() {
    let (_temp, root, skill_directory) = build_literal_symlink_fixture();
    let actual_skill = skill_directory.join(SYMLINK_LITERAL_SKILL_TARGET);
    fs::write(&actual_skill, SKILL_SOURCE).expect("write target skill");
    symlink(&actual_skill, skill_directory.join(SKILL_FILE_NAME)).expect("create skill symlink");
    let config = build_config_with_globs(&[SYMLINK_LITERAL_SKILL_GLOB]);
    let scope = discover(&root, &config).expect("discover");
    assert_eq!(scope.units.len(), 1);
    let skills: Vec<(&str, &str)> = scope.units[0]
        .skills
        .iter()
        .map(|skill| (skill.id.as_str(), skill.path.as_str()))
        .collect();
    assert_eq!(
        skills,
        vec![(SYMLINK_LITERAL_SKILL_DIRECTORY, SYMLINK_LITERAL_SKILL_GLOB)]
    );
    assert!(scope.orphans.is_empty());
}

#[cfg(unix)]
#[test]
fn literal_glob_ignores_non_skill_symlink_to_skill_file() {
    let (_temp, root, skill_directory) = build_literal_symlink_fixture();
    let skill_file = skill_directory.join(SKILL_FILE_NAME);
    fs::write(&skill_file, SKILL_SOURCE).expect("write skill");
    symlink(
        &skill_file,
        skill_directory.join(SYMLINK_LITERAL_NON_SKILL_FILE),
    )
    .expect("create non-skill symlink");
    let config = build_config_with_globs(&[SYMLINK_LITERAL_NON_SKILL_GLOB]);
    let scope = discover(&root, &config).expect("discover");
    assert_eq!(scope.units.len(), 1);
    assert!(scope.units[0].skills.is_empty());
    assert!(scope.orphans.is_empty());
}

#[cfg(unix)]
#[test]
fn excluded_directory_symlink_under_non_unit_ancestor_is_discovered() {
    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path().join(SYMLINK_ROOT_DIRECTORY);
    let ancestor = root.join(SYMLINK_EXCLUDED_ANCESTOR);
    let target = root.join(SYMLINK_EXCLUDED_TARGET_DIRECTORY);
    let skill_directory = target.join(SYMLINK_EXCLUDED_SKILL_DIRECTORY);
    fs::create_dir_all(&ancestor).expect("create ancestor");
    fs::create_dir_all(&skill_directory).expect("create target skill directory");
    fs::write(root.join(AGENTS_FILE_NAME), AGENTS_SOURCE).expect("write agents file");
    fs::write(skill_directory.join(SKILL_FILE_NAME), SKILL_SOURCE).expect("write skill");
    symlink(
        PathBuf::from(PARENT_DIRECTORY_COMPONENT).join(SYMLINK_EXCLUDED_TARGET_DIRECTORY),
        ancestor.join(SYMLINK_ESCAPE_DIRECTORY),
    )
    .expect("create excluded directory symlink");
    let config = build_config_with_globs(&[SYMLINK_EXCLUDED_GLOB]);
    let scope = discover(&root, &config).expect("discover");
    let orphans: Vec<(&str, &str)> = scope
        .orphans
        .iter()
        .map(|skill| (skill.id.as_str(), skill.path.as_str()))
        .collect();
    assert_eq!(
        orphans,
        vec![(
            SYMLINK_EXCLUDED_SKILL_DIRECTORY,
            SYMLINK_EXCLUDED_SKILL_PATH
        )]
    );
    assert_eq!(scope.units.len(), 1);
    assert_eq!(scope.units[0].directory, ROOT_DISPLAY);
    assert!(scope.units[0].skills.is_empty());
}

#[cfg(unix)]
#[test]
fn excluded_directory_symlink_outside_root_is_skipped() {
    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path().join(SYMLINK_ROOT_DIRECTORY);
    let ancestor = root.join(SYMLINK_EXCLUDED_ANCESTOR);
    let outside = temp.path().join(SYMLINK_ESCAPE_LINK);
    let skill_directory = outside.join(SYMLINK_EXCLUDED_SKILL_DIRECTORY);
    fs::create_dir_all(&ancestor).expect("create ancestor");
    fs::create_dir_all(&skill_directory).expect("create outside skill directory");
    fs::write(root.join(AGENTS_FILE_NAME), AGENTS_SOURCE).expect("write agents file");
    fs::write(skill_directory.join(SKILL_FILE_NAME), SKILL_SOURCE).expect("write outside skill");
    symlink(&outside, ancestor.join(SYMLINK_ESCAPE_DIRECTORY))
        .expect("create excluded directory symlink");
    let config = build_config_with_globs(&[SYMLINK_EXCLUDED_GLOB]);
    let scope = discover(&root, &config).expect("discover");
    assert_eq!(scope.units.len(), 1);
    assert!(scope.units[0].skills.is_empty());
    assert!(scope.orphans.is_empty());
}

#[cfg(unix)]
#[test]
fn symlinked_prefix_before_excluded_directory_under_non_unit_ancestor_is_discovered() {
    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path().join(SYMLINK_ROOT_DIRECTORY);
    let ancestor = root.join(SYMLINK_EXCLUDED_ANCESTOR);
    let target = root
        .join(SYMLINK_PREFIX_TARGET_PARENT)
        .join(SYMLINK_PREFIX_TARGET_DIRECTORY);
    let skill_directory = target
        .join(SYMLINK_ESCAPE_DIRECTORY)
        .join(SYMLINK_PREFIX_SKILL_DIRECTORY);
    fs::create_dir_all(&ancestor).expect("create ancestor");
    fs::create_dir_all(&skill_directory).expect("create target skill directory");
    fs::write(root.join(AGENTS_FILE_NAME), AGENTS_SOURCE).expect("write agents file");
    fs::write(skill_directory.join(SKILL_FILE_NAME), SKILL_SOURCE).expect("write skill");
    symlink(
        PathBuf::from(PARENT_DIRECTORY_COMPONENT)
            .join(SYMLINK_PREFIX_TARGET_PARENT)
            .join(SYMLINK_PREFIX_TARGET_DIRECTORY),
        ancestor.join(SYMLINK_PREFIX_LINK),
    )
    .expect("create prefix symlink");
    let config = build_config_with_globs(&[SYMLINK_PREFIX_EXCLUDED_GLOB]);
    let scope = discover(&root, &config).expect("discover");
    let orphans: Vec<(&str, &str)> = scope
        .orphans
        .iter()
        .map(|skill| (skill.id.as_str(), skill.path.as_str()))
        .collect();
    assert_eq!(
        orphans,
        vec![(SYMLINK_PREFIX_SKILL_DIRECTORY, SYMLINK_PREFIX_SKILL_PATH)]
    );
    assert_eq!(scope.units.len(), 1);
    assert_eq!(scope.units[0].directory, ROOT_DISPLAY);
    assert!(scope.units[0].skills.is_empty());
}

#[cfg(unix)]
#[test]
fn symlinked_prefix_outside_root_is_skipped() {
    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path().join(SYMLINK_ROOT_DIRECTORY);
    let ancestor = root.join(SYMLINK_EXCLUDED_ANCESTOR);
    let outside = temp.path().join(SYMLINK_ESCAPE_LINK);
    let skill_directory = outside
        .join(SYMLINK_ESCAPE_DIRECTORY)
        .join(SYMLINK_PREFIX_SKILL_DIRECTORY);
    fs::create_dir_all(&ancestor).expect("create ancestor");
    fs::create_dir_all(&skill_directory).expect("create outside skill directory");
    fs::write(root.join(AGENTS_FILE_NAME), AGENTS_SOURCE).expect("write agents file");
    fs::write(skill_directory.join(SKILL_FILE_NAME), SKILL_SOURCE).expect("write outside skill");
    symlink(&outside, ancestor.join(SYMLINK_PREFIX_LINK)).expect("create prefix symlink");
    let config = build_config_with_globs(&[SYMLINK_PREFIX_EXCLUDED_GLOB]);
    let scope = discover(&root, &config).expect("discover");
    assert_eq!(scope.units.len(), 1);
    assert_eq!(scope.units[0].directory, ROOT_DISPLAY);
    assert!(scope.units[0].skills.is_empty());
    assert!(scope.orphans.is_empty());
}
