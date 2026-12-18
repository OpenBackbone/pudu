//! Values shared by the integration tests.

/// Fixture workspace tree used by discovery and CLI tests.
pub const FIXTURE_TREE_PATH: &str = "tests/data/tree";

/// Configuration fixture with a missing fields set.
pub const PARTIAL_CONFIG_TOML: &str = include_str!("../../data/config/partial.toml");

/// Path of the configuration fixture with an unknown field.
pub const UNKNOWN_FIELD_CONFIG_PATH: &str = "tests/data/config/unknown_field.toml";

/// Configuration fixture with an unknown field.
pub const UNKNOWN_FIELD_CONFIG_TOML: &str = include_str!("../../data/config/unknown_field.toml");

/// Markdown fixture with frontmatter, lists, a table and a code block.
pub const MARKDOWN_SAMPLE: &str = include_str!("../../data/markdown/sample.md");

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

/// Block carrying the shared sentence in repeated-sentence tests.
pub const REPEATED_SENTENCE_BLOCK: &str =
    "Alpha beta gamma delta epsilon zeta. Shared sentence here has many words.";

/// Block repeating the shared sentence in repeated-sentence tests.
pub const REPEATED_SENTENCE_OTHER_BLOCK: &str =
    "Shared sentence here has many words. Another sentence entirely different now.";

/// Sentence repeated across blocks in repeated-sentence tests.
pub const REPEATED_SENTENCE: &str = "Shared sentence here has many words.";

/// Normalised form of the repeated sentence.
pub const REPEATED_SENTENCE_NORMALIZED: &str = "shared sentence here has many words";

/// Long block for near-duplicate tests.
pub const NEAR_DUPLICATE_BLOCK: &str = "One two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen seventeen eighteen nineteen twenty.";

/// Long block differing in one word for near-duplicate tests.
pub const NEAR_DUPLICATE_CHANGED_BLOCK: &str = "One two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen seventeen eighteen nineteen changed.";

/// Blank-line separator between markdown blocks in CLI fixtures.
pub const MARKDOWN_BLOCK_SEPARATOR: &str = "\n\n";

/// Heading of the first section in sibling-heading CLI tests.
pub const FIRST_SECTION_HEADING: &str = "## First";

/// Heading of the second sibling section in sibling-heading CLI tests.
pub const SECOND_SECTION_HEADING: &str = "## Second";

/// Heading nested under the first section in non-sibling CLI tests.
pub const NESTED_SECTION_HEADING: &str = "### Nested";

/// Markdown fixture with nested headings for paragraph heading breadcrumbs.
pub const MARKDOWN_HEADING_NESTING: &str = include_str!("../../data/markdown/heading_nesting.md");

/// Markdown fixture with a list item inside a heading section.
pub const MARKDOWN_LIST_ITEM: &str = include_str!("../../data/markdown/list_item.md");

/// Markdown fixture with a table and a code block inside headings.
pub const MARKDOWN_TABLE_AND_CODE: &str = include_str!("../../data/markdown/table_and_code.md");

/// Markdown fixture with a heading inside a blockquote.
pub const MARKDOWN_BLOCKQUOTE: &str = include_str!("../../data/markdown/blockquote.md");

/// Markdown fixture with a sentence starting with inline code.
pub const MARKDOWN_INLINE_CODE: &str = include_str!("../../data/markdown/inline_code.md");

/// Fixture tree where a hyphenated skill id is mentioned in AGENTS.md.
pub const CHECK_SKILL_PHRASE_MENTION_PATH: &str = "tests/data/check/skill_phrase/mention";

/// Fixture tree where a hyphenated skill id is not mentioned in AGENTS.md.
pub const CHECK_SKILL_PHRASE_NON_MENTION_PATH: &str = "tests/data/check/skill_phrase/non_mention";

/// Fixture tree for single-word skill id matching.
pub const CHECK_SINGLE_WORD_PATH: &str = "tests/data/check/single_word";

/// Fixture tree with sibling headings and a repeated sentence.
pub const CHECK_SIBLING_HEADINGS_SIBLING_PATH: &str = "tests/data/check/sibling_headings/sibling";

/// Fixture tree with two blocks under the same heading and a repeated sentence.
pub const CHECK_SIBLING_HEADINGS_SAME_LEAF_PATH: &str =
    "tests/data/check/sibling_headings/same_leaf";

/// Fixture tree with parent and child headings and a repeated sentence.
pub const CHECK_SIBLING_HEADINGS_PARENT_CHILD_PATH: &str =
    "tests/data/check/sibling_headings/parent_child";

/// Fixture tree with two headingless blocks and a repeated sentence.
pub const CHECK_SIBLING_HEADINGS_EMPTY_EMPTY_PATH: &str =
    "tests/data/check/sibling_headings/empty_empty";

/// Fixture tree with one headingless block and one under a heading.
pub const CHECK_SIBLING_HEADINGS_EMPTY_GUIDE_PATH: &str =
    "tests/data/check/sibling_headings/empty_guide";

/// Fixture tree with a repeated sentence in two blocks of one document.
pub const CHECK_REPEATED_SENTENCE_PAIR_PATH: &str = "tests/data/check/repeated_sentence_pair";

/// Fixture tree with a repeated sentence below the minimum word count.
pub const CHECK_REPEATED_SENTENCE_BELOW_MIN_WORDS_PATH: &str =
    "tests/data/check/repeated_sentence_below_min_words";

/// Fixture tree with a repeated sentence starting with inline code.
pub const CHECK_REPEATED_SENTENCE_INLINE_CODE_PATH: &str =
    "tests/data/check/repeated_sentence_inline_code";

/// Fixture tree with equal blocks across two documents and a repeated sentence.
pub const CHECK_REPEATED_SENTENCE_EQUAL_PATH: &str = "tests/data/check/repeated_sentence_equal";

/// Fixture tree with a repeated sentence carried by the second document.
pub const CHECK_REPEATED_SENTENCE_CARRIER_PATH: &str = "tests/data/check/repeated_sentence_carrier";

/// Fixture tree with near-duplicate blocks differing in one word.
pub const CHECK_NEAR_DUPLICATE_CHANGED_WORD_PATH: &str =
    "tests/data/check/near_duplicate_changed_word";

/// Fixture tree with short blocks below the shingle width.
pub const CHECK_NEAR_DUPLICATE_SHORT_PATH: &str = "tests/data/check/near_duplicate_short";

/// Fixture tree with equal blocks across two documents.
pub const CHECK_NEAR_DUPLICATE_EQUAL_PATH: &str = "tests/data/check/near_duplicate_equal";

/// Fixture tree with near-duplicate blocks under sibling headings.
pub const CHECK_NEAR_DUPLICATE_SIBLING_PATH: &str = "tests/data/check/near_duplicate_sibling";

/// Fixture tree with near-duplicate blocks across documents under sibling headings.
pub const CHECK_NEAR_DUPLICATE_CROSS_DOCUMENT_SIBLINGS_PATH: &str =
    "tests/data/check/near_duplicate_cross_document_siblings";

/// Fixture tree with paragraphs, a table row and a code block.
pub const CHECK_PARAGRAPH_COLLECTION_PATH: &str = "tests/data/check/paragraph_collection";

/// Hyphenated skill id in the skill phrase fixture.
pub const CHECK_HYPHENATED_SKILL_ID: &str = "gitea-git";

/// Single-word skill id in the single-word fixture.
pub const CHECK_SINGLE_WORD_SKILL_ID: &str = "otti";

/// Sentence starting with inline code in the repeated-sentence fixture.
pub const INLINE_CODE_SENTENCE: &str = "`cargo fmt` must pass before every commit.";

/// Block carrying the inline-code sentence in the repeated-sentence fixture.
pub const INLINE_CODE_SECOND_BLOCK: &str =
    "Zeta sentence here starts first. `cargo fmt` must pass before every commit.";

/// Block in the first document carrying the shared sentence in the carrier fixture.
pub const CARRIER_PREFIX_BLOCK: &str = "Prefix words shared sentence here has many words.";

/// Left excerpt used when constructing findings in output tests.
pub const OUTPUT_LEFT_EXCERPT: &str = "left excerpt";

/// Right excerpt used when constructing findings in output tests.
pub const OUTPUT_RIGHT_EXCERPT: &str = "right excerpt";

/// First output test path.
pub const OUTPUT_PATH_A: &str = "a.md";

/// Second output test path.
pub const OUTPUT_PATH_B: &str = "b.md";

/// Third output test path.
pub const OUTPUT_PATH_C: &str = "c.md";

/// Fourth output test path.
pub const OUTPUT_PATH_D: &str = "d.md";

/// Right-side output test path.
pub const OUTPUT_PATH_RIGHT: &str = "r.md";

/// Last output test path.
pub const OUTPUT_PATH_Z: &str = "z.md";

/// First scored finding id in output tests.
pub const OUTPUT_FIRST_ID: &str = "first-id";

/// Second scored finding id in output tests.
pub const OUTPUT_SECOND_ID: &str = "second-id";

/// Group id for the low-score high group in the sort test.
pub const OUTPUT_ID_HIGH_GROUP_LOW: &str = "high-group-low";

/// Group id for the high-score high group in the sort test.
pub const OUTPUT_ID_HIGH_GROUP_HIGH: &str = "high-group-high";

/// Group id for the warning AGENTS block at b.md.
pub const OUTPUT_ID_WARNING_AGENTS_B: &str = "warning-agents-b";

/// Group id for the warning AGENTS block at c.md.
pub const OUTPUT_ID_WARNING_AGENTS_C: &str = "warning-agents-c";

/// Group id for the warning duplicate without a score.
pub const OUTPUT_ID_WARNING_DUPLICATE_NONE: &str = "warning-dup-none";

/// Group id for the warning skill block at a.md line 2.
pub const OUTPUT_ID_WARNING_SKILL_A2: &str = "warning-skill-a2";

/// Group id for the warning skill block at a.md line 5.
pub const OUTPUT_ID_WARNING_SKILL_A5: &str = "warning-skill-a5";

/// Group id for the warning skill block at b.md.
pub const OUTPUT_ID_WARNING_SKILL_B: &str = "warning-skill-b";

/// Group id for the error duplicate without a score.
pub const OUTPUT_ID_ERROR_DUPLICATE_NONE: &str = "error-dup-none";

/// Group id for the warning names-own-skill without a score.
pub const OUTPUT_ID_WARNING_NAMES_NONE: &str = "warning-names-none";

/// Display path of the first document in multi-document check fixtures.
pub const DOCUMENT_ONE_PATH: &str = "one/AGENTS.md";

/// Display path of the second document in multi-document check fixtures.
pub const DOCUMENT_TWO_PATH: &str = "two/AGENTS.md";

/// Tolerance for cosine similarity comparisons in tests.
pub const COSINE_TOLERANCE: f32 = 1e-6;

/// Score of the first finding in the rendered group test.
pub const OUTPUT_SCORE_FIRST: f32 = 0.85;

/// Score of the second finding in the rendered group test and a sort fixture.
pub const OUTPUT_SCORE_SECOND: f32 = 0.80;

/// Low score in the sort fixture.
pub const OUTPUT_SCORE_LOW: f32 = 0.70;

/// High score in the sort fixture.
pub const OUTPUT_SCORE_HIGH: f32 = 0.95;

/// Middle score in the sort fixture.
pub const OUTPUT_SCORE_MIDDLE: f32 = 0.90;

/// Normalised table-row text in the paragraph collection fixture.
pub const PARAGRAPH_TABLE_ROW_NORMALIZED: &str = "table alpha beta gamma delta epsilon zeta three";

/// Normalised code text in the paragraph collection fixture.
pub const PARAGRAPH_CODE_NORMALIZED: &str = "code alpha beta gamma delta epsilon zeta four";

/// Normalised skill text in the paragraph collection fixture.
pub const PARAGRAPH_SKILL_NORMALIZED: &str = "skill alpha beta gamma delta epsilon zeta five";
