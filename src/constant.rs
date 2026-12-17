//! Fixed values shared across the crate.

/// Command name of the CLI.
pub const PACKAGE_NAME: &str = "pudu";

/// File name of the optional configuration, relative to the checked path.
pub const CONFIG_FILE_NAME: &str = "pudu.toml";

/// File name of a unit's rules file.
pub const AGENTS_FILE_NAME: &str = "AGENTS.md";

/// File name of a skill definition.
pub const SKILL_FILE_NAME: &str = "SKILL.md";

/// Default glob for skill files relative to a unit directory. The single `*`
/// component is the skill id.
pub const DEFAULT_SKILLS_GLOB: &str = ".opencode/skills/*/SKILL.md";

/// Directory names skipped during discovery unless configured otherwise.
pub const DEFAULT_EXCLUDES: &[&str] = &[".git", ".worktrees", "node_modules", "target"];

/// Blocks with fewer words are ignored.
pub const DEFAULT_MIN_WORDS: usize = 6;

/// Default similarity threshold between two skills.
pub const DEFAULT_SKILL_SKILL_THRESHOLD: f32 = 0.90;

/// Default similarity threshold between a unit's AGENTS.md and its skills.
pub const DEFAULT_AGENTS_SKILL_THRESHOLD: f32 = 0.80;

/// Id of the embedding model, part of every cache key.
pub const EMBEDDING_MODEL_ID: &str = "bge-small-en-v1.5";

/// Width of the embedding vectors produced by the model.
pub const EMBEDDING_DIMENSIONS: usize = 384;

/// Directory under the user cache directory that holds pudu data.
pub const CACHE_DIR_NAME: &str = PACKAGE_NAME;

/// Subdirectory that holds the downloaded model files.
pub const MODEL_CACHE_DIR_NAME: &str = "models";

/// File name of the embedding vector cache inside the cache directory.
pub const EMBEDDING_CACHE_FILE_NAME: &str = "embeddings-v1.json";

/// Environment variable that overrides the cache directory.
pub const CACHE_DIR_ENV: &str = "PUDU_CACHE_DIR";

/// Delimiter line of a YAML frontmatter block.
pub const FRONTMATTER_DELIMITER: &str = "---";

/// Maximum characters shown in a finding excerpt.
pub const EXCERPT_MAX_CHARS: usize = 96;

/// Suffix appended to a truncated excerpt.
pub const ELLIPSIS: &str = "…";

/// Rule id for exact duplicate blocks.
pub const RULE_DUPLICATE: &str = "dup";

/// Rule id for an AGENTS.md that names one of its own skills.
pub const RULE_NAMES_SKILL: &str = "names-skill";

/// Rule id for similar skill blocks.
pub const RULE_SKILL_SKILL: &str = "skill-skill";

/// Rule id for similar AGENTS.md and own-skill blocks.
pub const RULE_AGENTS_SKILL: &str = "agents-skill";

/// Rule id for an allowlist entry that matches nothing.
pub const RULE_STALE_ALLOW: &str = "stale-allow";

/// Process exit code when the run completed with no failing finding.
pub const EXIT_OK: u8 = 0;

/// Process exit code when errors, or denied warnings, were found.
pub const EXIT_FINDINGS: u8 = 1;

/// Process exit code for usage and runtime errors.
pub const EXIT_ERROR: u8 = 2;

/// Path separator used in display paths and glob matches.
pub const PATH_SEPARATOR: &str = "/";

/// Display path of the root directory.
pub const ROOT_DISPLAY: &str = ".";

/// Separator between the parts of a hash input.
pub const HASH_PART_SEPARATOR: &str = "\n";

/// Verbose marker for a finding pair in text output.
pub const PAIR_ARROW: &str = "↔";

/// Column header for the generated scope listing.
pub const SCOPE_UNITS_HEADER: &str = "units";

/// Column header for orphan skills in the scope listing.
pub const SCOPE_ORPHANS_HEADER: &str = "orphans";
