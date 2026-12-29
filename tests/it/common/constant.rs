//! Values shared by the integration tests.

/// Fixture workspace tree used by discovery and CLI tests.
pub const FIXTURE_TREE_PATH: &str = "tests/data/tree";

/// Configuration fixture with a missing fields set.
pub const PARTIAL_CONFIG_TOML: &str = include_str!("../../data/config/partial.toml");

/// Path of the configuration fixture with an unknown field.
pub const UNKNOWN_FIELD_CONFIG_PATH: &str = "tests/data/config/unknown_field.toml";

/// Configuration fixture with an unknown field.
pub const UNKNOWN_FIELD_CONFIG_TOML: &str = include_str!("../../data/config/unknown_field.toml");

/// Path of the configuration fixture with a list of skill globs.
pub const SKILLS_GLOB_LIST_CONFIG_PATH: &str = "tests/data/config/skills_glob_list.toml";

/// Configuration fixture with a list of skill globs.
pub const SKILLS_GLOB_LIST_CONFIG_TOML: &str =
    include_str!("../../data/config/skills_glob_list.toml");

/// First glob in the multi-glob configuration fixture.
pub const SKILLS_GLOB_LIST_FIRST: &str = "playbook/skills/*/SKILL.md";

/// Configuration fixture with an empty skill glob list.
pub const SKILLS_GLOB_EMPTY_CONFIG_TOML: &str =
    include_str!("../../data/config/skills_glob_empty.toml");

/// Path of the configuration fixture with an empty skill glob list.
pub const SKILLS_GLOB_EMPTY_CONFIG_PATH: &str = "tests/data/config/skills_glob_empty.toml";

/// Path of the configuration fixture with a parent-directory glob.
pub const SKILLS_GLOB_PARENT_CONFIG_PATH: &str = "tests/data/config/skills_glob_parent.toml";

/// Path of the configuration fixture with an absolute glob.
pub const SKILLS_GLOB_ABSOLUTE_CONFIG_PATH: &str = "tests/data/config/skills_glob_absolute.toml";

/// Path of the configuration fixture with two skill globs.
pub const MULTI_GLOB_CONFIG_PATH: &str = "tests/data/config/multi_glob.toml";

/// First glob in multi-glob discovery tests.
pub const MULTI_GLOB_FIRST: &str = "first/skills/*/SKILL.md";

/// Second glob in multi-glob discovery tests.
pub const MULTI_GLOB_SECOND: &str = "second/skills/*/SKILL.md";

/// Third glob in multi-glob duplicate-id tests.
pub const THIRD_SKILL_GLOB: &str = "third/skills/*/SKILL.md";

/// First skill id discovered by the multi-glob fixture.
pub const MULTI_GLOB_FIRST_SKILL_ID: &str = "alpha";

/// Second skill id discovered by the multi-glob fixture.
pub const MULTI_GLOB_SECOND_SKILL_ID: &str = "beta";

/// Path of the first skill discovered by the multi-glob fixture.
pub const MULTI_GLOB_FIRST_SKILL_PATH: &str = "first/skills/alpha/SKILL.md";

/// Path of the second skill discovered by the multi-glob fixture.
pub const MULTI_GLOB_SECOND_SKILL_PATH: &str = "second/skills/beta/SKILL.md";

/// Fixture tree with skills under two separate directories.
pub const CHECK_MULTI_GLOB_PATH: &str = "tests/data/check/multi_glob";

/// Fixture tree with the same skill id under three directories.
pub const CHECK_DUPLICATE_SKILL_ID_THREE_PATH: &str = "tests/data/check/duplicate_skill_id_three";

/// Skill id duplicated by the duplicate-skill-id fixtures.
pub const DUPLICATE_SKILL_ID: &str = "shared";

/// Path of the first skill with the duplicated id.
pub const DUPLICATE_SKILL_FIRST_PATH: &str = "first/skills/shared/SKILL.md";

/// Path of the second skill with the duplicated id.
pub const DUPLICATE_SKILL_SECOND_PATH: &str = "second/skills/shared/SKILL.md";

/// Path of the third skill with the duplicated id.
pub const DUPLICATE_SKILL_THIRD_PATH: &str = "third/skills/shared/SKILL.md";

/// Fixture tree with skill globs pointing into an excluded directory.
pub const CHECK_EXCLUDED_SKILL_GLOB_PATH: &str = "tests/data/check/excluded_skill_glob";

/// Pudu glob in the excluded skill glob fixture.
pub const EXCLUDED_SKILL_GLOB_PUDU: &str = "apps/pudu/skills/*/SKILL.md";

/// Otti glob in the excluded skill glob fixture.
pub const EXCLUDED_SKILL_GLOB_OTTI: &str = "apps/otti/skills/*/SKILL.md";

/// Excluded directory name in the excluded skill glob fixture.
pub const EXCLUDED_SKILL_GLOB_DIRECTORY: &str = "apps";

/// Skill ids discovered in the excluded skill glob fixture, in display order.
pub const EXCLUDED_SKILL_GLOB_IDS: &[&str] = &["guide", "otti", "pudu"];

/// Fixture tree with a broad glob and a copy inside node_modules.
pub const CHECK_EXCLUDED_GLOB_COPY_PATH: &str = "tests/data/check/excluded_glob_copy";

/// Directory named `sub` shared by test fixtures.
pub const SUB_DIRECTORY: &str = "sub";

/// Directory and skill name outside excluded directories in test fixtures.
pub const VISIBLE_NAME: &str = "visible";

/// Broad glob used to check excluded copies stay hidden.
pub const EXCLUDED_GLOB_COPY_PATTERN: &str = "*/skills/*/SKILL.md";

/// Skill id outside excluded directories in the excluded glob copy fixture.
pub const EXCLUDED_GLOB_COPY_SKILL_ID: &str = VISIBLE_NAME;

/// Skill id inside node_modules in the excluded glob copy fixture.
pub const EXCLUDED_GLOB_COPY_HIDDEN_ID: &str = "hidden";

/// Fixture tree with excluded glob matches below root and non-unit ancestors.
pub const EXCLUDED_GLOB_ANCESTORS_PATH: &str = "tests/data/check/excluded_glob_ancestors";

/// Glob matching skills inside node_modules relative to an ancestor.
pub const EXCLUDED_GLOB_ANCESTOR_GLOB: &str = "node_modules/skills/*/SKILL.md";

/// Glob overlapping `EXCLUDED_GLOB_ANCESTOR_GLOB` with the same literal start.
pub const EXCLUDED_GLOB_ANCESTOR_OVERLAP_GLOB: &str = "node_modules/skills/*/*.md";

/// Nested glob overlapping `EXCLUDED_GLOB_ANCESTOR_GLOB` with the same literal start.
pub const EXCLUDED_GLOB_ANCESTOR_NESTED_OVERLAP_GLOB: &str = "node_modules/skills/**/SKILL.md";

/// Orphan skill id directly under the root's node_modules.
pub const EXCLUDED_GLOB_ROOT_ORPHAN_ID: &str = "root-skill";

/// Display path of the orphan skill under the root's node_modules.
pub const EXCLUDED_GLOB_ROOT_ORPHAN_PATH: &str = "node_modules/skills/root-skill/SKILL.md";

/// Skill id under node_modules in excluded glob fixtures.
pub const EXCLUDED_GLOB_FOO_SKILL_ID: &str = "foo";

/// Literal file glob matching the orphan under a non-unit ancestor's node_modules.
pub const EXCLUDED_GLOB_LITERAL_FILE_GLOB: &str = "node_modules/skills/foo/SKILL.md";

/// Fixture tree testing case-sensitive excluded glob matching.
pub const CHECK_EXCLUDED_GLOB_CASE_PATH: &str = "tests/data/check/excluded_glob_case";

/// Glob naming `Skills` with wrong case for the fixture's `skills` directory.
pub const EXCLUDED_GLOB_CASE_WRONG_GLOB: &str = "node_modules/Skills/*/SKILL.md";

/// Glob matching the correctly cased sibling directory in the case fixture.
pub const EXCLUDED_GLOB_CASE_OTHER_GLOB: &str = "node_modules/other/*/SKILL.md";

/// Skill id found through the correctly cased glob in the case fixture.
pub const EXCLUDED_GLOB_CASE_OTHER_SKILL_ID: &str = "bar";

/// Display path of the skill found through the correctly cased glob.
pub const EXCLUDED_GLOB_CASE_OTHER_SKILL_PATH: &str = "node_modules/other/bar/SKILL.md";

/// Display path of the orphan skill under a non-unit ancestor's node_modules.
pub const EXCLUDED_GLOB_SUB_ORPHAN_PATH: &str = "sub/node_modules/skills/foo/SKILL.md";

/// Directory of the unit in the excluded glob ancestors fixture.
pub const EXCLUDED_GLOB_UNIT_DIRECTORY: &str = "unit";

/// Skill id owned by a unit from its node_modules directory.
pub const EXCLUDED_GLOB_UNIT_SKILL_ID: &str = "unit-skill";

/// Display path of the skill owned by a unit from its node_modules directory.
pub const EXCLUDED_GLOB_UNIT_SKILL_PATH: &str = "unit/node_modules/skills/unit-skill/SKILL.md";

/// Fixture tree with root and sub units and a skill under nested excluded directories.
pub const CHECK_EXCLUDED_GLOB_OWNER_PATH: &str = "tests/data/check/excluded_glob_owner";

/// Literal excluded-prefix glob from the root to the nested skill.
pub const EXCLUDED_GLOB_OWNER_LITERAL_GLOB: &str = "sub/a/node_modules/skills/*/SKILL.md";

/// Broad glob that cannot cross the excluded directory.
pub const EXCLUDED_GLOB_OWNER_BROAD_GLOB: &str = "**/SKILL.md";

/// Display path of the skill owned by the root unit in the excluded glob owner fixture.
pub const EXCLUDED_GLOB_OWNER_SKILL_PATH: &str = "sub/a/node_modules/skills/foo/SKILL.md";

/// Directory of the sub unit in the excluded glob owner fixture.
pub const EXCLUDED_GLOB_OWNER_SUB_DIRECTORY: &str = SUB_DIRECTORY;

/// Excluded directory holding a symlink in symlink escape tests.
pub const SYMLINK_ESCAPE_DIRECTORY: &str = "node_modules";

/// Name shared by the outside directory and the symlink pointing to it in symlink tests.
pub const SYMLINK_ESCAPE_LINK: &str = "outside";

/// Name of the checked root directory in symlink test temp trees.
pub const SYMLINK_ROOT_DIRECTORY: &str = "root";

/// Name of the directory holding symlink test skills.
pub const SYMLINK_SKILL_DIRECTORY: &str = "skills";

/// Glob following a symlink inside an excluded directory.
pub const SYMLINK_ESCAPE_GLOB: &str = "node_modules/outside/skills/*/SKILL.md";

/// Skill id stored outside the root in symlink escape tests.
pub const SYMLINK_ESCAPE_SKILL_ID: &str = "escaped";

/// Symlink name inside node_modules pointing outside the root in symlink loop tests.
pub const SYMLINK_LOOP_LINK: &str = "link";

/// Symlink name outside the root pointing back inside in symlink loop tests.
pub const SYMLINK_LOOP_BACK: &str = "back";

/// Glob following the symlink loop path.
pub const SYMLINK_LOOP_GLOB: &str = "node_modules/link/back/*/SKILL.md";

/// Directory holding symlinked skill files under an excluded prefix in tests.
pub const SYMLINK_LITERAL_SKILL_DIRECTORY: &str = "linked-skill";

/// Fully literal glob naming a symlinked SKILL.md under an excluded prefix.
pub const SYMLINK_LITERAL_SKILL_GLOB: &str = "node_modules/skills/linked-skill/SKILL.md";

/// Target filename for a SKILL.md symlink in literal glob tests.
pub const SYMLINK_LITERAL_SKILL_TARGET: &str = "actual.md";

/// Fully literal glob naming a non-skill symlink to SKILL.md in tests.
pub const SYMLINK_LITERAL_NON_SKILL_GLOB: &str = "node_modules/skills/linked-skill/README.md";

/// Non-skill filename symlinked to SKILL.md in literal glob tests.
pub const SYMLINK_LITERAL_NON_SKILL_FILE: &str = "README.md";

/// Glob matching skills inside an excluded directory from any ancestor.
pub const SYMLINK_EXCLUDED_GLOB: &str = "node_modules/*/SKILL.md";

/// Non-unit ancestor directory containing a symlinked excluded directory in tests.
pub const SYMLINK_EXCLUDED_ANCESTOR: &str = "plain";

/// Directory inside the root targeted by a symlinked excluded directory in tests.
pub const SYMLINK_EXCLUDED_TARGET_DIRECTORY: &str = VISIBLE_NAME;

/// Skill directory stored inside the target of a symlinked excluded directory.
pub const SYMLINK_EXCLUDED_SKILL_DIRECTORY: &str = "linked";

/// Display path of the orphan reached through a symlinked excluded directory.
pub const SYMLINK_EXCLUDED_SKILL_PATH: &str = "plain/node_modules/linked/SKILL.md";

/// Name of the symlink forming a literal prefix in symlink tests.
pub const SYMLINK_PREFIX_LINK: &str = "alias";

/// Parent directory reached by a symlinked prefix in symlink tests.
pub const SYMLINK_PREFIX_TARGET_PARENT: &str = SUB_DIRECTORY;

/// Child directory reached by a symlinked prefix in symlink tests.
pub const SYMLINK_PREFIX_TARGET_DIRECTORY: &str = "a";

/// Glob traversing a symlinked prefix before an excluded directory.
pub const SYMLINK_PREFIX_EXCLUDED_GLOB: &str = "alias/node_modules/*/SKILL.md";

/// Skill directory under the excluded directory reached through a symlinked prefix.
pub const SYMLINK_PREFIX_SKILL_DIRECTORY: &str = "x";

/// Display path of the orphan reached through a symlinked prefix and excluded directory.
pub const SYMLINK_PREFIX_SKILL_PATH: &str = "plain/alias/node_modules/x/SKILL.md";

/// Name of a self-referential symlink in symlink tests.
pub const SYMLINK_SELF_LINK: &str = "self";

/// Display path of the skill under an excluded directory in self-symlink tests.
pub const SYMLINK_SELF_SKILL_PATH: &str = "node_modules/shared/SKILL.md";

/// Fixture tree with overlapping globs and one root unit.
pub const CHECK_OVERLAPPING_GLOB_PATH: &str = "tests/data/check/overlapping_glob";

/// Glob matching skills under skills from any directory.
pub const OVERLAPPING_SKILLS_GLOB: &str = "skills/*/SKILL.md";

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

/// Minimal AGENTS.md content in tests.
pub const AGENTS_SOURCE: &str = "# Rules\n";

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

/// Fixture tree with identical long wrapped blocks with extra spaces.
pub const CHECK_LONG_TEXT_PATH: &str = "tests/data/check/long_text";

/// Collapsed full text of the long wrapped block in the long-text fixtures.
pub const LONG_TEXT_BLOCK: &str = "Amber beacon cedar drift ember flint grove harbor ivory jasper kelp linen mahogany lemon lime melon nutmeg olive peach pear plum quince raspberry.";

/// Fixture tree with a long wrapped query block.
pub const QUERY_LONG_TEXT_PATH: &str = "tests/data/query/long_text";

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

/// Left text used when constructing findings in output tests.
pub const OUTPUT_LEFT_TEXT: &str = "left excerpt";

/// Right text used when constructing findings in output tests.
pub const OUTPUT_RIGHT_TEXT: &str = "right excerpt";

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

/// Fixture tree for the docs/checks.md query example and CLI query tests.
pub const QUERY_EXAMPLE_PATH: &str = "tests/data/query/example";

/// Fixture tree with exact-match paragraphs and code blocks.
pub const QUERY_EXACT_PATH: &str = "tests/data/query/exact";

/// Fixture tree with phrase matches in both directions.
pub const QUERY_PHRASE_PATH: &str = "tests/data/query/phrase";

/// Fixture tree with near-duplicate blocks above and below the threshold.
pub const QUERY_NEAR_DUPLICATE_PATH: &str = "tests/data/query/near_duplicate";

/// Fixture tree with semantic-match blocks.
pub const QUERY_SEMANTIC_PATH: &str = "tests/data/query/semantic";

/// Fixture tree covering every match kind and ordering tie-breakers.
pub const QUERY_ORDERING_PATH: &str = "tests/data/query/ordering";

/// Fixture tree with duplicate, unique and code blocks for embedding calls.
pub const QUERY_EMBEDDING_PATH: &str = "tests/data/query/embedding";

/// Fixture tree with many phrase matches.
pub const QUERY_MANY_PATH: &str = "tests/data/query/many";

/// Config fixture setting thresholds.query above the semantic fixture score.
pub const QUERY_THRESHOLD_CONFIG_PATH: &str = "tests/data/query/config/query_threshold.toml";

/// Query matching the example fixture's exact and phrase blocks.
pub const EXAMPLE_QUERY: &str = "Deploy only through the pipeline workflow";

/// Exact block in the example fixture.
pub const EXAMPLE_EXACT_BLOCK: &str = "Deploy only through the pipeline workflow.";

/// Phrase block in the example fixture.
pub const EXAMPLE_PHRASE_BLOCK: &str =
    "Deploy only through the pipeline workflow when a release is ready.";

/// Phrase score of the example fixture's longer block.
pub const EXAMPLE_PHRASE_SCORE: f32 = 6.0 / 11.0;

/// Number of matches for `EXAMPLE_QUERY` in the example fixture.
pub const EXAMPLE_MATCH_COUNT: usize = 2;

/// Number of files in the example fixture.
pub const EXAMPLE_FILE_COUNT: usize = 1;

/// Number of blocks in the example fixture.
pub const EXAMPLE_BLOCK_COUNT: usize = 3;

/// Line of the exact block in the example fixture.
pub const EXAMPLE_EXACT_LINE: usize = 3;

/// Line of the phrase block in the example fixture.
pub const EXAMPLE_PHRASE_LINE: usize = 5;

/// Query matching the shared exact paragraph in the exact fixture.
pub const EXACT_SHARED_QUERY: &str = "Shared exact rule stays right here";

/// Shared exact paragraph in the exact fixture.
pub const EXACT_SHARED_BLOCK: &str = "Shared exact rule stays right here.";

/// Query matching the fenced code block in the exact fixture.
pub const EXACT_CODE_QUERY: &str = "Fenced exact rule lives only in code";

/// Fenced code block in the exact fixture.
pub const EXACT_CODE_BLOCK: &str = "Fenced exact rule lives only in code.";

/// Query contained as a phrase in the first phrase fixture block.
pub const PHRASE_QUERY: &str = "Delta phrase appears";

/// Block containing the phrase query in the phrase fixture.
pub const PHRASE_BLOCK_CONTAINS_QUERY: &str = "Delta phrase appears within this longer block text.";

/// Score of the phrase contained inside a longer block.
pub const PHRASE_FORWARD_SCORE: f32 = 3.0 / 8.0;

/// Longer query containing the second phrase fixture block.
pub const PHRASE_LONG_QUERY: &str =
    "Please carefully find only hidden marker stays right here in that sentence";

/// Block contained inside the long phrase query.
pub const PHRASE_SHORT_BLOCK: &str = "Only hidden marker stays right here.";

/// Score of the shorter block contained inside a longer query.
pub const PHRASE_REVERSE_SCORE: f32 = 6.0 / 12.0;

/// Query shared by the near-duplicate and ordering fixtures.
pub const MATCHING_QUERY: &str =
    "Amber beacon cedar drift ember flint grove harbor ivory jasper kelp linen";

/// Near-duplicate block at or above the default threshold.
pub const NEAR_DUPLICATE_ABOVE_BLOCK: &str =
    "Amber beacon cedar drift ember flint grove harbor ivory jasper kelp mahogany.";

/// Near-duplicate block below the default threshold.
pub const NEAR_DUPLICATE_BELOW_BLOCK: &str =
    "Amber beacon cedar drift ember flint grove harbor walnut birch maple willow.";

/// Jaccard score of the near-duplicate block at or above the default threshold.
pub const NEAR_DUPLICATE_ABOVE_SCORE: f32 = 4.0 / 6.0;

/// Near-duplicate threshold that excludes the above-threshold fixture block.
pub const STRICT_NEAR_DUPLICATE_THRESHOLD: f32 = 0.75;

/// Query used by the semantic fixture tests.
pub const SEMANTIC_QUERY: &str = "How do we deploy the service safely";

/// Semantic fixture block above the default query threshold.
pub const SEMANTIC_ABOVE_BLOCK: &str = "Release pipeline ships artifacts every morning.";

/// Semantic fixture block below the default query threshold.
pub const SEMANTIC_BELOW_BLOCK: &str = "Database backup schedule runs each night.";

/// Cosine similarity of the above-threshold semantic vector to the query vector.
pub const SEMANTIC_ABOVE_SCORE: f32 = 0.8;

/// Cosine similarity of the below-threshold semantic vector to the query vector.
pub const SEMANTIC_BELOW_SCORE: f32 = 0.6;

/// Query embedding vector used by semantic tests.
pub const QUERY_VECTOR: [f32; 2] = [1.0, 0.0];

/// Embedding vector above the default query threshold.
pub const ABOVE_THRESHOLD_VECTOR: [f32; 2] = [SEMANTIC_ABOVE_SCORE, SEMANTIC_BELOW_SCORE];

/// Embedding vector below the default query threshold.
pub const BELOW_THRESHOLD_VECTOR: [f32; 2] = [SEMANTIC_BELOW_SCORE, SEMANTIC_ABOVE_SCORE];

/// Display path of the first ordering fixture file.
pub const ORDERING_ALPHA_PATH: &str = "alpha/AGENTS.md";

/// Display path of the second ordering fixture file.
pub const ORDERING_BETA_PATH: &str = "beta/AGENTS.md";

/// Phrase block contained inside the ordering query.
pub const ORDERING_PHRASE_BLOCK: &str =
    "Amber beacon cedar drift ember flint grove harbor ivory jasper.";

/// Longer phrase block containing the ordering query.
pub const ORDERING_PHRASE_LONG_BLOCK: &str = "Extra words amber beacon cedar drift ember flint grove harbor ivory jasper kelp linen more words here.";

/// Phrase score of the shorter ordering phrase block.
pub const ORDERING_PHRASE_SCORE: f32 = 10.0 / 12.0;

/// Phrase score of the longer ordering phrase block.
pub const ORDERING_LONG_PHRASE_SCORE: f32 = 12.0 / 17.0;

/// Semantic ordering block above the default threshold.
pub const ORDERING_SEMANTIC_BLOCK: &str = "Pi rho sigma tau upsilon phi.";

/// Semantic ordering block below the default threshold.
pub const ORDERING_BELOW_SEMANTIC_BLOCK: &str = "Kappa lambda mu nu xi omicron.";

/// Query matching the shared exact block in the embedding fixture.
pub const EMBEDDING_QUERY: &str = "Unique rule alpha states its words clearly";

/// Duplicated non-code block in the embedding fixture.
pub const EMBEDDING_SHARED_BLOCK: &str = "Unique rule alpha states its words clearly.";

/// Unique non-code block in the embedding fixture.
pub const EMBEDDING_OTHER_BLOCK: &str = "Unique rule beta states its words clearly.";

/// Query phrase in the many-matches fixture.
pub const MANY_QUERY: &str = "many matches listed";

/// Number of matching blocks in the many-matches fixture.
pub const MANY_MATCH_COUNT: usize = 30;

/// Whitespace-only query for empty-query tests.
pub const EMPTY_WHITESPACE_QUERY: &str = "   ";

/// Punctuation-only query for empty-query tests.
pub const EMPTY_PUNCTUATION_QUERY: &str = "?!.;,";

/// Threshold configured in the query threshold config fixture.
pub const CONFIG_QUERY_THRESHOLD: f32 = 0.85;

/// Query matching no block in the example fixture.
pub const NO_MATCH_QUERY: &str = "This sentence matches no fixture block at all";

/// Golden text stdout for checking `tests/data/tree` with `--no-embed`.
pub const GOLDEN_TREE_NO_EMBED_TEXT: &str = include_str!("../../data/golden/tree_no_embed.txt");

/// Golden JSON stdout for checking `tests/data/tree` with `--no-embed --format json`.
pub const GOLDEN_TREE_NO_EMBED_JSON: &str = include_str!("../../data/golden/tree_no_embed.json");

/// Exit code emitted when `pudu` finds at least one error-severity finding.
pub const EXIT_CODE_FINDINGS: i32 = 1;
