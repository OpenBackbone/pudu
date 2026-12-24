//! Fixed values shared across the crate.

use anstyle::{AnsiColor, Style};

/// Command name of the CLI.
pub const PACKAGE_NAME: &str = "pudu";

/// One-line description shown by `--help`.
pub const CLI_ABOUT: &str = "Check AGENTS.md files and skills for repeated rules";

/// Display name of the path argument in help output.
pub const PATH_ARGUMENT_NAME: &str = "PATH";

/// File name of the optional configuration, relative to the checked path.
pub const CONFIG_FILE_NAME: &str = "pudu.toml";

/// File name of a unit's rules file.
pub const AGENTS_FILE_NAME: &str = "AGENTS.md";

/// File name of a skill definition.
pub const SKILL_FILE_NAME: &str = "SKILL.md";

/// Default glob for skill files relative to a unit directory. The single `*`
/// component is the skill id.
pub const DEFAULT_SKILLS_GLOB: &str = ".opencode/skills/*/SKILL.md";

/// Error message for a `skills_glob` list with no glob patterns.
pub const EMPTY_SKILLS_GLOBS_MESSAGE: &str = "skills_glob must contain at least one glob pattern";

/// Error message for a glob pattern containing a parent-directory component.
pub const GLOB_PARENT_DIRECTORY_MESSAGE: &str = "skills_glob must not contain '..' path components";

/// Error message for an absolute glob pattern.
pub const GLOB_ABSOLUTE_MESSAGE: &str = "skills_glob must not be an absolute path";

/// Path component that refers to the parent directory.
pub const PARENT_DIRECTORY_COMPONENT: &str = "..";

/// Characters that make a glob path component need expansion.
pub const GLOB_SPECIAL_CHARACTERS: &[char] = &['*', '?', '[', ']', '{', '}', '\\'];

/// Directory names skipped during discovery unless configured otherwise.
pub const DEFAULT_EXCLUDES: &[&str] = &[".git", ".worktrees", "node_modules", "target"];

/// Blocks with fewer words are ignored.
pub const DEFAULT_MIN_WORDS: usize = 6;

/// Default similarity threshold between two skills.
pub const DEFAULT_SKILL_SKILL_THRESHOLD: f32 = 0.90;

/// Default similarity threshold between a unit's AGENTS.md and its skills.
pub const DEFAULT_AGENTS_SKILL_THRESHOLD: f32 = 0.80;

/// Default shingle Jaccard similarity threshold between two blocks for `near-duplicate`.
pub const DEFAULT_NEAR_DUPLICATE_THRESHOLD: f32 = 0.60;

/// Default cosine similarity threshold between two paragraphs of one document
/// for `repeated-in-file`.
pub const DEFAULT_REPEATED_IN_FILE_THRESHOLD: f32 = 0.90;

/// Default cosine similarity threshold between a query and a block for
/// `pudu check --query`.
pub const DEFAULT_QUERY_THRESHOLD: f32 = 0.70;

/// Similarity score of an exact block match.
pub const EXACT_MATCH_SCORE: f32 = 1.0;

/// Instruction prefix added to query text before embedding with the model.
pub const BGE_QUERY_PREFIX: &str = "Represent this sentence for searching relevant passages: ";

/// Display name of the query argument in help output.
pub const QUERY_ARGUMENT_NAME: &str = "TEXT";

/// Display name of the query threshold argument in help output.
pub const THRESHOLD_ARGUMENT_NAME: &str = "FLOAT";

/// Number of words in each word shingle used for near-duplicate detection.
pub const SHINGLE_WORDS: usize = 8;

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

/// Dot character that separates the parts of dotted abbreviations.
pub const DOT: char = '.';

/// Characters other than `DOT` that can end a sentence.
pub const SENTENCE_TERMINATORS: &[char] = &['?', '!'];

/// Abbreviations that stay inside a sentence when followed by a word.
pub const NON_TERMINAL_ABBREVIATIONS: &[&str] = &[
    "e.g.", "i.e.", "vs.", "mr.", "mrs.", "ms.", "dr.", "prof.", "fig.",
];

/// Rule id for exact duplicate blocks.
pub const RULE_DUPLICATE: &str = "duplicate";

/// Rule id for an AGENTS.md that names one of its own skills.
pub const RULE_NAMES_OWN_SKILL: &str = "names-own-skill";

/// Rule id for a skill id that appears in more than one skill directory.
pub const RULE_DUPLICATE_SKILL_ID: &str = "duplicate-skill-id";

/// Rule id for similar skill blocks.
pub const RULE_REPEATED_IN_SKILLS: &str = "repeated-in-skills";

/// Rule id for similar AGENTS.md and own-skill blocks.
pub const RULE_AGENTS_RESTATES_SKILL: &str = "agents-restates-skill";

/// Rule id for a sentence repeated in another non-code block, within or
/// across documents.
pub const RULE_REPEATED_SENTENCE: &str = "repeated-sentence";

/// Rule id for near-duplicate blocks, within or across documents.
pub const RULE_NEAR_DUPLICATE: &str = "near-duplicate";

/// Rule id for similar paragraphs within one document.
pub const RULE_REPEATED_IN_FILE: &str = "repeated-in-file";

/// Rule id for an allowlist entry that matches nothing.
pub const RULE_STALE_ALLOW: &str = "stale-allow";

/// First line of a file, used for file-level locations.
pub const FIRST_LINE: usize = 1;

/// Single space; the separator between words and phrases.
pub const SPACE: &str = " ";

/// The word that marks a reference to a single-word skill id.
pub const SKILL_WORD: &str = "skill";

/// Opening and closing delimiter of inline code in block texts.
pub const BACKTICK: &str = "`";

/// Prefix of a finding text that names a skill.
pub const NAMES_SKILL_LABEL: &str = "names skill";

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

/// Marker between the two locations of a finding in text output.
pub const PAIR_ARROW: &str = " ↔ ";

/// Label of the error severity in text output.
pub const SEVERITY_ERROR_LABEL: &str = "error";

/// Label of the warning severity in text output.
pub const SEVERITY_WARNING_LABEL: &str = "warning";

/// Gap between columns of a text output line.
pub const COLUMN_GAP: &str = "  ";

/// Separator between a path and a line number.
pub const LOCATION_SEPARATOR: &str = ":";

/// Number of decimals shown for a similarity score.
pub const SCORE_DECIMALS: usize = 2;

/// Label before a finding id in text output.
pub const FINDING_ID_LABEL: &str = "id ";

/// Indentation of a block text line under a finding.
pub const EXCERPT_INDENT: &str = "    ";

/// Indentation of a match line under a grouped finding header.
pub const GROUP_INDENT: &str = "  ";

/// Prefix of the match count on a grouped finding header.
pub const GROUP_MATCH_COUNT_PREFIX: &str = "(";

/// Suffix of the match count on a grouped finding header.
pub const GROUP_MATCH_COUNT_SUFFIX: &str = " matches)";

/// Opening bracket around the score of a grouped match line.
pub const GROUP_SCORE_PREFIX: &str = "[";

/// Closing bracket around the score of a grouped match line.
pub const GROUP_SCORE_SUFFIX: &str = "]";

/// Indentation of a unit line in `scope` output.
pub const UNIT_INDENT: &str = "  ";

/// Indentation of a skill line in `scope` output.
pub const SKILL_INDENT: &str = "    ";

/// Label for errors in the text summary.
pub const ERRORS_LABEL: &str = "errors";

/// Label for warnings in the text summary.
pub const WARNINGS_LABEL: &str = "warnings";

/// Label for files in the text summary.
pub const FILES_LABEL: &str = "files";

/// Label for blocks in the text summary.
pub const BLOCKS_LABEL: &str = "blocks";

/// Label for embedded blocks in the text summary.
pub const EMBEDDED_LABEL: &str = "embedded";

/// Separator between entries on the summary line.
pub const SUMMARY_LIST_SEPARATOR: &str = ", ";

/// Prefix of the parenthesised details on the summary line.
pub const SUMMARY_DETAIL_PREFIX: &str = " (";

/// Suffix of the parenthesised details on the summary line.
pub const SUMMARY_DETAIL_SUFFIX: &str = ")";

/// Prefix of every CLI error message on stderr.
pub const ERROR_PREFIX: &str = "pudu: ";

/// Message when JSON output cannot be serialised.
pub const CANNOT_ENCODE_JSON_MESSAGE: &str = "cannot encode json: ";

/// Header of the units section in `scope` output.
pub const SCOPE_UNITS_HEADER: &str = "units";

/// Header of the orphans section in `scope` output.
pub const SCOPE_ORPHANS_HEADER: &str = "orphans";

/// Label of a match that equals the query after normalising.
pub const MATCH_KIND_EXACT_LABEL: &str = "exact";

/// Label of a match that contains the query as a phrase.
pub const MATCH_KIND_PHRASE_LABEL: &str = "phrase";

/// Label of a match that shares most shingles with the query.
pub const MATCH_KIND_NEAR_DUPLICATE_LABEL: &str = "near-duplicate";

/// Label of a match whose embedding is similar to the query embedding.
pub const MATCH_KIND_SEMANTIC_LABEL: &str = "semantic";

/// Label for matches in the query text summary.
pub const MATCHES_LABEL: &str = "matches";

/// Prefix of the message printed after writing `pudu.toml`.
pub const INIT_WROTE_PREFIX: &str = "wrote ";

/// Message when the embedder returns a different number of vectors than texts.
pub const EMBEDDING_VECTOR_COUNT_MESSAGE: &str =
    "embedding returned a different number of vectors than texts";

/// Prefix of the message printed when an allowlist entry exists.
pub const ALLOW_EXISTS_PREFIX: &str = "already allowed: ";

/// Prefix of the message printed after adding an allowlist entry.
pub const ALLOW_WROTE_PREFIX: &str = "allowed ";

/// Connector in the message printed after adding an allowlist entry.
pub const ALLOW_WROTE_CONNECTOR: &str = " in ";

/// Environment variable that disables colour when set to a non-empty value.
pub const NO_COLOR_ENV: &str = "NO_COLOR";

/// Style of an error severity label and the error prefix.
pub const STYLE_ERROR: Style = AnsiColor::Red.on_default().bold();

/// Style of a warning severity label.
pub const STYLE_WARNING: Style = AnsiColor::Yellow.on_default().bold();

/// Style of file paths and locations.
pub const STYLE_PATH: Style = AnsiColor::Cyan.on_default();

/// Style of rule ids and skill ids.
pub const STYLE_RULE: Style = AnsiColor::Blue.on_default().bold();

/// Style of similarity scores.
pub const STYLE_SCORE: Style = AnsiColor::Magenta.on_default();

/// Style of dimmed metadata, block texts and finding ids.
pub const STYLE_DIM: Style = Style::new().dimmed();

/// Style of section headers and unit directories.
pub const STYLE_HEADER: Style = Style::new().bold();

/// Style of success messages.
pub const STYLE_SUCCESS: Style = AnsiColor::Green.on_default();

/// Style of orphan skill ids.
pub const STYLE_ORPHAN: Style = AnsiColor::Yellow.on_default();
