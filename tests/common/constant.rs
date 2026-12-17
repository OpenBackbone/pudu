//! Values shared by the integration tests.

/// Fixture workspace tree used by discovery and CLI tests.
pub const FIXTURE_TREE_PATH: &str = "tests/data/tree";

/// Configuration fixture with a missing fields set.
pub const PARTIAL_CONFIG_TOML: &str = include_str!("../data/config/partial.toml");

/// Configuration fixture with an unknown field.
pub const UNKNOWN_FIELD_CONFIG_PATH: &str = "tests/data/config/unknown_field.toml";
pub const UNKNOWN_FIELD_CONFIG_TOML: &str = include_str!("../data/config/unknown_field.toml");

/// Markdown fixture with frontmatter, lists, a table and a code block.
pub const MARKDOWN_SAMPLE: &str = include_str!("../data/markdown/sample.md");

/// Block duplicated across unit files in CLI grouping tests.
pub const DUPLICATE_BLOCK: &str = "Shared duplicate rule appears in every unit here.";

/// Display path of the sub unit's AGENTS.md in CLI grouping tests.
pub const SUB_AGENTS_PATH: &str = "sub/AGENTS.md";

/// Display path of the other unit's AGENTS.md in CLI grouping tests.
pub const OTHER_AGENTS_PATH: &str = "other/AGENTS.md";

/// AGENTS.md block naming two owned skills in CLI grouping tests.
pub const SKILL_MENTION_BLOCK: &str =
    "Use the skill alpha-skill and the skill beta-skill for pipeline work.";

/// First skill id owned by the root unit in CLI grouping tests.
pub const ALPHA_SKILL_ID: &str = "alpha-skill";

/// Second skill id owned by the root unit in CLI grouping tests.
pub const BETA_SKILL_ID: &str = "beta-skill";

/// Display path of the first owned skill in CLI grouping tests.
pub const ALPHA_SKILL_PATH: &str = ".opencode/skills/alpha-skill/SKILL.md";

/// Display path of the second owned skill in CLI grouping tests.
pub const BETA_SKILL_PATH: &str = ".opencode/skills/beta-skill/SKILL.md";

/// Minimal skill file content in CLI grouping tests.
pub const SKILL_SOURCE: &str = "# Skill\n";
