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
