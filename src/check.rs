//! Runs the lexical and embedding checks on a discovered workspace.

use crate::Error;
use crate::config::Config;
use crate::constant::{
    BACKTICK, CONFIG_FILE_NAME, FIRST_LINE, NAMES_SKILL_LABEL, RULE_AGENTS_RESTATES_SKILL,
    RULE_DUPLICATE, RULE_NAMES_OWN_SKILL, RULE_NEAR_DUPLICATE, RULE_REPEATED_IN_FILE,
    RULE_REPEATED_IN_SKILLS, RULE_REPEATED_SENTENCE, RULE_STALE_ALLOW, SHINGLE_WORDS, SKILL_WORD,
    SPACE,
};
use crate::discovery::{Scope, Unit, discover};
use crate::embedding::{compute_cosine_similarity, embed_unique};
use crate::markdown::{
    Block, BlockKind, SkillFrontmatter, build_excerpt, normalize_text, parse_blocks,
    parse_frontmatter, split_sentences,
};
use crate::report::{Finding, Location, Severity, build_pair_id};
use crate::shingle::{build_shingle_set, compute_shingle_jaccard};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Parsed content of one `AGENTS.md` or `SKILL.md` file.
#[derive(Debug, Clone)]
pub struct Document {
    /// Display path relative to the checked root.
    pub path: String,
    /// Blocks that pass the minimum word count.
    pub blocks: Vec<Block>,
    /// Frontmatter of a `SKILL.md`.
    pub frontmatter: Option<SkillFrontmatter>,
}

/// Result of one analysis of a workspace.
#[derive(Debug, Clone)]
pub struct Analysis {
    /// Findings, errors first.
    pub findings: Vec<Finding>,
    /// Discovered units and orphans.
    pub scope: Scope,
    /// Number of markdown files parsed.
    pub files: usize,
    /// Number of blocks considered after the word filter.
    pub blocks: usize,
    /// Number of unique blocks sent to the embedding lookup.
    pub embedded_blocks: usize,
}

/// One block with the file it came from.
#[derive(Debug, Clone)]
struct BlockReference<'a> {
    path: &'a str,
    block: &'a Block,
}

/// One sentence eligible for the repeated-sentence check.
#[derive(Debug, Clone)]
struct EligibleSentence {
    /// Original sentence text for the finding excerpt.
    text: String,
    /// Normalised sentence text for matching and the finding id.
    normalized: String,
}

fn read_document(root: &Path, display: &str, config: &Config) -> Result<Document, Error> {
    let path = root.join(display);
    let source = std::fs::read_to_string(&path).map_err(|source| Error::Io {
        path: path.clone(),
        source,
    })?;
    let frontmatter = parse_frontmatter(&source);
    let blocks = parse_blocks(&source)
        .into_iter()
        .filter(|block| block.word_count >= config.min_words)
        .collect();
    Ok(Document {
        path: display.to_string(),
        blocks,
        frontmatter,
    })
}

fn build_location(block_reference: &BlockReference<'_>) -> Location {
    Location {
        path: block_reference.path.to_string(),
        line: block_reference.block.line,
    }
}

fn build_block_finding(
    rule: &'static str,
    severity: Severity,
    score: Option<f32>,
    left: &BlockReference<'_>,
    right: &BlockReference<'_>,
) -> Finding {
    Finding {
        id: build_pair_id(&left.block.normalized, &right.block.normalized),
        rule,
        severity,
        score,
        left: build_location(left),
        right: build_location(right),
        left_excerpt: build_excerpt(&left.block.text),
        right_excerpt: build_excerpt(&right.block.text),
    }
}

fn contains_phrase(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return false;
    }
    let padded_haystack = format!("{SPACE}{haystack}{SPACE}");
    let padded_needle = format!("{SPACE}{needle}{SPACE}");
    padded_haystack.contains(&padded_needle)
}

/// A skill id that appears in a block. Hyphenated ids match as a phrase;
/// single-word ids only count when the word `skill` sits next to them, because
/// a single word like `otti` is also a product name.
fn mentions_skill(block: &Block, skill_id: &str) -> bool {
    let needle = normalize_text(skill_id);
    if needle.contains(SPACE) {
        return contains_phrase(&block.normalized, &needle);
    }
    contains_phrase(&block.normalized, &format!("{SKILL_WORD}{SPACE}{needle}"))
        || contains_phrase(&block.normalized, &format!("{needle}{SPACE}{SKILL_WORD}"))
}

fn collect_skill_needles(unit: &Unit) -> Vec<(String, String)> {
    let mut needles: Vec<(String, String)> = Vec::new();
    for skill in &unit.skills {
        if !needles.iter().any(|(_, existing)| existing == &skill.id) {
            needles.push((skill.path.clone(), skill.id.clone()));
        }
    }
    needles
}

fn find_duplicates(documents: &BTreeMap<String, Document>) -> Vec<Finding> {
    let mut seen: BTreeMap<&str, BlockReference<'_>> = BTreeMap::new();
    let mut findings = Vec::new();
    for document in documents.values() {
        for block in &document.blocks {
            let current = BlockReference {
                path: &document.path,
                block,
            };
            match seen.get(block.normalized.as_str()) {
                Some(first)
                    if first.path != current.path || first.block.line != current.block.line =>
                {
                    findings.push(build_block_finding(
                        RULE_DUPLICATE,
                        Severity::Error,
                        None,
                        first,
                        &current,
                    ));
                }
                Some(_) => {}
                None => {
                    seen.insert(&block.normalized, current);
                }
            }
        }
    }
    findings
}

fn headings_are_siblings(left: &Block, right: &Block) -> bool {
    let (Some((left_last, left_parents)), Some((right_last, right_parents))) =
        (left.headings.split_last(), right.headings.split_last())
    else {
        return false;
    };
    left_last != right_last && left_parents == right_parents
}

fn should_skip_pair(left: &BlockReference<'_>, right: &BlockReference<'_>) -> bool {
    if left.block.normalized == right.block.normalized {
        return true;
    }
    left.path == right.path && headings_are_siblings(left.block, right.block)
}

fn build_repeated_sentence_finding(
    carrier: &BlockReference<'_>,
    other: &BlockReference<'_>,
    sentence: &str,
    sentence_normalized: &str,
) -> Finding {
    Finding {
        id: build_pair_id(sentence_normalized, &other.block.normalized),
        rule: RULE_REPEATED_SENTENCE,
        severity: Severity::Warning,
        score: None,
        left: build_location(carrier),
        right: build_location(other),
        left_excerpt: build_excerpt(sentence),
        right_excerpt: build_excerpt(&other.block.text),
    }
}

fn collect_eligible_sentences(block: &Block, config: &Config) -> Vec<EligibleSentence> {
    let mut sentences = Vec::new();
    for sentence in split_sentences(&block.text) {
        let normalized = normalize_text(&sentence);
        if normalized.is_empty() || normalized.split_whitespace().count() < config.min_words {
            continue;
        }
        sentences.push(EligibleSentence {
            text: sentence,
            normalized,
        });
    }
    sentences
}

fn find_repeated_sentence(
    carrier: &BlockReference<'_>,
    other: &BlockReference<'_>,
    sentences: &[EligibleSentence],
) -> Option<Finding> {
    for sentence in sentences {
        if !contains_phrase(&other.block.normalized, &sentence.normalized) {
            continue;
        }
        return Some(build_repeated_sentence_finding(
            carrier,
            other,
            &sentence.text,
            &sentence.normalized,
        ));
    }
    None
}

fn find_repeated_sentences(
    documents: &BTreeMap<String, Document>,
    config: &Config,
) -> Vec<Finding> {
    let blocks = collect_semantic_blocks(documents);
    let sentences: Vec<Vec<EligibleSentence>> = blocks
        .iter()
        .map(|block_reference| collect_eligible_sentences(block_reference.block, config))
        .collect();
    let mut findings = Vec::new();
    for (first_index, left) in blocks.iter().enumerate() {
        for (second_index, right) in blocks.iter().enumerate().skip(first_index + 1) {
            if should_skip_pair(left, right) {
                continue;
            }
            if let Some(finding) = find_repeated_sentence(left, right, &sentences[first_index]) {
                findings.push(finding);
                continue;
            }
            if let Some(finding) = find_repeated_sentence(right, left, &sentences[second_index]) {
                findings.push(finding);
            }
        }
    }
    findings
}

fn find_near_duplicates(documents: &BTreeMap<String, Document>, config: &Config) -> Vec<Finding> {
    let blocks = collect_semantic_blocks(documents);
    let shingle_sets: Vec<BTreeSet<String>> = blocks
        .iter()
        .map(|block_reference| build_shingle_set(&block_reference.block.normalized, SHINGLE_WORDS))
        .collect();
    let mut findings = Vec::new();
    for (first_index, left) in blocks.iter().enumerate() {
        let left_shingles = &shingle_sets[first_index];
        if left_shingles.is_empty() {
            continue;
        }
        for (right, right_shingles) in blocks.iter().zip(&shingle_sets).skip(first_index + 1) {
            if right_shingles.is_empty() || should_skip_pair(left, right) {
                continue;
            }
            let score = compute_shingle_jaccard(left_shingles, right_shingles);
            if score < config.thresholds.near_duplicate {
                continue;
            }
            findings.push(build_similarity_finding(
                RULE_NEAR_DUPLICATE,
                score,
                left,
                right,
            ));
        }
    }
    findings
}

fn find_skill_name_mentions(scope: &Scope, documents: &BTreeMap<String, Document>) -> Vec<Finding> {
    let mut findings = Vec::new();
    for unit in &scope.units {
        let Some(agents) = documents.get(&unit.agents) else {
            continue;
        };
        for (skill_path, skill_id) in collect_skill_needles(unit) {
            for block in &agents.blocks {
                if !mentions_skill(block, &skill_id) {
                    continue;
                }
                let skill_location = Location {
                    path: skill_path.clone(),
                    line: FIRST_LINE,
                };
                findings.push(Finding {
                    id: build_pair_id(&block.normalized, &skill_id),
                    rule: RULE_NAMES_OWN_SKILL,
                    severity: Severity::Error,
                    score: None,
                    left: Location {
                        path: agents.path.clone(),
                        line: block.line,
                    },
                    right: skill_location,
                    left_excerpt: build_excerpt(&block.text),
                    right_excerpt: format!(
                        "{NAMES_SKILL_LABEL}{SPACE}{BACKTICK}{skill_id}{BACKTICK}"
                    ),
                });
            }
        }
    }
    findings
}

fn collect_semantic_blocks(documents: &BTreeMap<String, Document>) -> Vec<BlockReference<'_>> {
    let mut blocks = Vec::new();
    for document in documents.values() {
        for block in &document.blocks {
            if block.kind == BlockKind::Code {
                continue;
            }
            blocks.push(BlockReference {
                path: &document.path,
                block,
            });
        }
    }
    blocks
}

fn collect_document_semantic_blocks(document: &Document) -> Vec<BlockReference<'_>> {
    document
        .blocks
        .iter()
        .filter(|block| block.kind != BlockKind::Code)
        .map(|block| BlockReference {
            path: &document.path,
            block,
        })
        .collect()
}

fn collect_document_paragraph_blocks(document: &Document) -> Vec<BlockReference<'_>> {
    document
        .blocks
        .iter()
        .filter(|block| block.kind == BlockKind::Paragraph)
        .map(|block| BlockReference {
            path: &document.path,
            block,
        })
        .collect()
}

fn build_similarity_finding(
    rule: &'static str,
    score: f32,
    left: &BlockReference<'_>,
    right: &BlockReference<'_>,
) -> Finding {
    build_block_finding(rule, Severity::Warning, Some(score), left, right)
}

fn find_semantic_findings(
    scope: &Scope,
    documents: &BTreeMap<String, Document>,
    config: &Config,
) -> Result<(Vec<Finding>, Vec<Finding>, usize), Error> {
    let blocks = collect_semantic_blocks(documents);
    let mut texts: Vec<String> = Vec::new();
    for block_reference in &blocks {
        let text = block_reference.block.normalized.clone();
        if texts.contains(&text) {
            continue;
        }
        texts.push(text);
    }
    let vectors = embed_unique(&texts)?;
    let embedded_blocks = texts.len();

    let allow_ids: BTreeSet<&str> = config.allow.iter().map(|entry| entry.id.as_str()).collect();
    let mut used_allow: BTreeSet<String> = BTreeSet::new();
    let mut warnings: Vec<Finding> = Vec::new();

    let score = |left_normalized: &str, right_normalized: &str| -> f32 {
        match (vectors.get(left_normalized), vectors.get(right_normalized)) {
            (Some(left), Some(right)) => compute_cosine_similarity(left, right),
            _ => 0.0,
        }
    };
    let mut record = |finding: Finding, used_allow: &mut BTreeSet<String>| {
        if allow_ids.contains(finding.id.as_str()) {
            used_allow.insert(finding.id.clone());
            return;
        }
        warnings.push(finding);
    };

    let skill_documents: Vec<(&Document, Vec<BlockReference<'_>>)> = scope
        .units
        .iter()
        .flat_map(|unit| unit.skills.iter().map(|skill| skill.path.as_str()))
        .chain(scope.orphans.iter().map(|skill| skill.path.as_str()))
        .filter_map(|path| {
            documents
                .get(path)
                .map(|document| (document, collect_document_semantic_blocks(document)))
        })
        .collect();
    for first_index in 0..skill_documents.len() {
        for second_index in (first_index + 1)..skill_documents.len() {
            let (_, first_blocks) = &skill_documents[first_index];
            let (_, second_blocks) = &skill_documents[second_index];
            for left in first_blocks {
                for right in second_blocks {
                    let similarity = score(&left.block.normalized, &right.block.normalized);
                    if similarity < config.thresholds.skill_skill {
                        continue;
                    }
                    let finding =
                        build_similarity_finding(RULE_REPEATED_IN_SKILLS, similarity, left, right);
                    record(finding, &mut used_allow);
                }
            }
        }
    }

    for unit in &scope.units {
        let Some(agents) = documents.get(&unit.agents) else {
            continue;
        };
        let agents_blocks = collect_document_semantic_blocks(agents);
        for skill in &unit.skills {
            let Some(skill_document) = documents.get(&skill.path) else {
                continue;
            };
            for right in collect_document_semantic_blocks(skill_document) {
                for left in &agents_blocks {
                    let similarity = score(&left.block.normalized, &right.block.normalized);
                    if similarity < config.thresholds.agents_skill {
                        continue;
                    }
                    let finding = build_similarity_finding(
                        RULE_AGENTS_RESTATES_SKILL,
                        similarity,
                        left,
                        &right,
                    );
                    record(finding, &mut used_allow);
                }
            }
        }
    }

    for document in documents.values() {
        let paragraphs = collect_document_paragraph_blocks(document);
        for (first_index, left) in paragraphs.iter().enumerate() {
            for right in paragraphs.iter().skip(first_index + 1) {
                if should_skip_pair(left, right) {
                    continue;
                }
                let similarity = score(&left.block.normalized, &right.block.normalized);
                if similarity < config.thresholds.repeated_in_file {
                    continue;
                }
                let finding =
                    build_similarity_finding(RULE_REPEATED_IN_FILE, similarity, left, right);
                record(finding, &mut used_allow);
            }
        }
    }

    let mut stale_findings = Vec::new();
    for entry in &config.allow {
        if used_allow.contains(&entry.id) {
            continue;
        }
        stale_findings.push(Finding {
            id: build_pair_id(&entry.id, RULE_STALE_ALLOW),
            rule: RULE_STALE_ALLOW,
            severity: Severity::Warning,
            score: None,
            left: Location {
                path: CONFIG_FILE_NAME.to_string(),
                line: FIRST_LINE,
            },
            right: Location {
                path: CONFIG_FILE_NAME.to_string(),
                line: FIRST_LINE,
            },
            left_excerpt: entry.id.clone(),
            right_excerpt: build_excerpt(&entry.reason),
        });
    }
    Ok((warnings, stale_findings, embedded_blocks))
}

fn sort_findings(findings: &mut [Finding]) {
    findings.sort_by(|left, right| {
        left.severity
            .cmp(&right.severity)
            .then_with(|| match (left.score, right.score) {
                (Some(left_score), Some(right_score)) => right_score.total_cmp(&left_score),
                _ => std::cmp::Ordering::Equal,
            })
            .then_with(|| left.rule.cmp(right.rule))
            .then_with(|| left.left.path.cmp(&right.left.path))
            .then_with(|| left.left.line.cmp(&right.left.line))
            .then_with(|| left.right.path.cmp(&right.right.path))
            .then_with(|| left.right.line.cmp(&right.right.line))
    });
}

/// Runs every check against the workspace rooted at `root`.
pub fn analyze(root: &Path, config: &Config, embed: bool) -> Result<Analysis, Error> {
    let scope = discover(root, config)?;
    let mut documents: BTreeMap<String, Document> = BTreeMap::new();
    for unit in &scope.units {
        documents.insert(
            unit.agents.clone(),
            read_document(root, &unit.agents, config)?,
        );
        for skill in &unit.skills {
            documents.insert(
                skill.path.clone(),
                read_document(root, &skill.path, config)?,
            );
        }
    }
    for skill in &scope.orphans {
        documents.insert(
            skill.path.clone(),
            read_document(root, &skill.path, config)?,
        );
    }

    let mut findings = find_duplicates(&documents);
    findings.extend(find_repeated_sentences(&documents, config));
    findings.extend(find_near_duplicates(&documents, config));
    findings.extend(find_skill_name_mentions(&scope, &documents));
    let files = documents.len();
    let blocks = documents
        .values()
        .map(|document| document.blocks.len())
        .sum();
    let embedded_blocks = match embed {
        true => {
            let (mut warnings, stale_findings, embedded_blocks) =
                find_semantic_findings(&scope, &documents, config)?;
            findings.extend(stale_findings);
            findings.append(&mut warnings);
            embedded_blocks
        }
        false => 0,
    };
    sort_findings(&mut findings);
    Ok(Analysis {
        findings,
        scope,
        files,
        blocks,
        embedded_blocks,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_block(text: &str) -> Block {
        Block {
            line: 1,
            kind: BlockKind::Paragraph,
            text: text.to_string(),
            normalized: normalize_text(text),
            word_count: 1,
            headings: Vec::new(),
        }
    }

    #[test]
    fn hyphenated_skill_id_matches_as_phrase() {
        assert!(mentions_skill(
            &build_block("Run the gitea-git steps."),
            "gitea-git"
        ));
        assert!(!mentions_skill(
            &build_block("Run the other steps."),
            "gitea-git"
        ));
    }

    #[test]
    fn single_word_skill_id_needs_the_word_skill() {
        assert!(!mentions_skill(
            &build_block("Consume Otti as a release."),
            "otti"
        ));
        assert!(mentions_skill(
            &build_block("Use the skill otti first."),
            "otti"
        ));
        assert!(mentions_skill(
            &build_block("The otti skill explains it."),
            "otti"
        ));
    }

    const LONG_TEXT: &str = "one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen seventeen eighteen nineteen twenty";
    const LONG_TEXT_ONE_CHANGED: &str = "one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen seventeen eighteen nineteen changed";
    const SHARED_SENTENCE: &str = "Shared sentence here has many words.";

    fn build_block_at_line(line: usize, text: &str) -> Block {
        Block {
            line,
            ..build_block(text)
        }
    }

    fn build_block_with_headings(text: &str, headings: &[&str]) -> Block {
        Block {
            headings: headings
                .iter()
                .map(|heading| (*heading).to_string())
                .collect(),
            ..build_block(text)
        }
    }

    fn build_block_of_kind(kind: BlockKind, text: &str) -> Block {
        Block {
            kind,
            ..build_block(text)
        }
    }

    fn build_document(path: &str, blocks: Vec<Block>) -> Document {
        Document {
            path: path.to_string(),
            blocks,
            frontmatter: None,
        }
    }

    fn build_documents(documents: Vec<Document>) -> BTreeMap<String, Document> {
        documents
            .into_iter()
            .map(|document| (document.path.clone(), document))
            .collect()
    }

    #[test]
    fn sibling_headings_share_parent_and_differ_at_leaf() {
        assert!(headings_are_siblings(
            &build_block_with_headings("Text one.", &["guide", "first"]),
            &build_block_with_headings("Text two.", &["guide", "second"])
        ));
        assert!(!headings_are_siblings(
            &build_block_with_headings("Text one.", &["guide", "first"]),
            &build_block_with_headings("Text two.", &["guide", "first"])
        ));
        assert!(!headings_are_siblings(
            &build_block_with_headings("Text one.", &["guide"]),
            &build_block_with_headings("Text two.", &["guide", "first"])
        ));
        assert!(!headings_are_siblings(
            &build_block_with_headings("Text one.", &[]),
            &build_block_with_headings("Text two.", &[])
        ));
        assert!(!headings_are_siblings(
            &build_block_with_headings("Text one.", &[]),
            &build_block_with_headings("Text two.", &["guide"])
        ));
    }

    #[test]
    fn repeated_sentence_reports_once_per_unordered_pair() {
        let documents = build_documents(vec![build_document(
            "one/AGENTS.md",
            vec![
                build_block_at_line(
                    3,
                    "Alpha beta gamma delta epsilon zeta. Shared sentence here has many words.",
                ),
                build_block_at_line(
                    9,
                    "Shared sentence here has many words. Another sentence entirely different now.",
                ),
            ],
        )]);
        let findings = find_repeated_sentences(&documents, &Config::default());
        assert_eq!(findings.len(), 1);
        let finding = &findings[0];
        assert_eq!(finding.rule, RULE_REPEATED_SENTENCE);
        assert_eq!(finding.severity, Severity::Warning);
        assert_eq!(finding.score, None);
        assert_eq!(finding.left.path, "one/AGENTS.md");
        assert_eq!(finding.left.line, 3);
        assert_eq!(finding.right.line, 9);
        assert_eq!(finding.left_excerpt, SHARED_SENTENCE);
        assert_eq!(
            finding.right_excerpt,
            "Shared sentence here has many words. Another sentence entirely different now."
        );
        assert_eq!(
            finding.id,
            build_pair_id(
                "shared sentence here has many words",
                &normalize_text(
                    "Shared sentence here has many words. Another sentence entirely different now."
                )
            )
        );
    }

    #[test]
    fn repeated_sentence_ignores_sentences_below_min_words() {
        let documents = build_documents(vec![
            build_document("one/AGENTS.md", vec![build_block("Short one.")]),
            build_document(
                "two/AGENTS.md",
                vec![build_block(
                    "Another block with short one. Many other words here to make it long.",
                )],
            ),
        ]);
        assert!(find_repeated_sentences(&documents, &Config::default()).is_empty());
    }

    #[test]
    fn repeated_sentence_reports_sentence_starting_with_inline_code() {
        let inline_sentence = "`cargo fmt` must pass before every commit.";
        let documents = build_documents(vec![build_document(
            "one/AGENTS.md",
            vec![
                build_block(&format!(
                    "Alpha beta gamma delta epsilon zeta. {inline_sentence}"
                )),
                build_block(&format!(
                    "Zeta sentence here starts first. {inline_sentence}"
                )),
            ],
        )]);
        let findings = find_repeated_sentences(&documents, &Config::default());
        assert_eq!(findings.len(), 1);
        let finding = &findings[0];
        assert_eq!(finding.rule, RULE_REPEATED_SENTENCE);
        assert_eq!(finding.left_excerpt, inline_sentence);
        assert_eq!(
            finding.id,
            build_pair_id(
                &normalize_text(inline_sentence),
                &normalize_text(&format!(
                    "Zeta sentence here starts first. {inline_sentence}"
                ))
            )
        );
    }

    #[test]
    fn repeated_sentence_skips_equal_blocks_and_sibling_sections() {
        let equal_documents = build_documents(vec![
            build_document(
                "one/AGENTS.md",
                vec![build_block(
                    "Shared sentence here has many words. Another sentence entirely different now.",
                )],
            ),
            build_document(
                "two/AGENTS.md",
                vec![build_block(
                    "Shared sentence here has many words. Another sentence entirely different now.",
                )],
            ),
        ]);
        assert!(find_repeated_sentences(&equal_documents, &Config::default()).is_empty());

        let sibling_documents = build_documents(vec![build_document(
            "one/AGENTS.md",
            vec![
                build_block_with_headings(
                    "Alpha beta gamma delta epsilon zeta. Shared sentence here has many words.",
                    &["guide", "first"],
                ),
                build_block_with_headings(
                    "Shared sentence here has many words. Another sentence entirely different now.",
                    &["guide", "second"],
                ),
            ],
        )]);
        assert!(find_repeated_sentences(&sibling_documents, &Config::default()).is_empty());
    }

    #[test]
    fn repeated_sentence_matches_across_documents_and_marks_carrier() {
        let documents = build_documents(vec![
            build_document(
                "one/AGENTS.md",
                vec![build_block_with_headings(
                    "Prefix words shared sentence here has many words.",
                    &["guide", "first"],
                )],
            ),
            build_document(
                "two/AGENTS.md",
                vec![build_block_with_headings(
                    "Shared sentence here has many words. Another sentence entirely different now.",
                    &["guide", "second"],
                )],
            ),
        ]);
        let findings = find_repeated_sentences(&documents, &Config::default());
        assert_eq!(findings.len(), 1);
        let finding = &findings[0];
        assert_eq!(finding.left.path, "two/AGENTS.md");
        assert_eq!(finding.right.path, "one/AGENTS.md");
        assert_eq!(finding.left_excerpt, SHARED_SENTENCE);
        assert_eq!(
            finding.id,
            build_pair_id(
                "shared sentence here has many words",
                &normalize_text("Prefix words shared sentence here has many words.")
            )
        );
    }

    #[test]
    fn near_duplicate_reports_long_blocks_with_one_changed_word() {
        let documents = build_documents(vec![
            build_document("one/AGENTS.md", vec![build_block_at_line(4, LONG_TEXT)]),
            build_document(
                "two/AGENTS.md",
                vec![build_block_at_line(7, LONG_TEXT_ONE_CHANGED)],
            ),
        ]);
        let findings = find_near_duplicates(&documents, &Config::default());
        assert_eq!(findings.len(), 1);
        let finding = &findings[0];
        assert_eq!(finding.rule, RULE_NEAR_DUPLICATE);
        assert_eq!(finding.severity, Severity::Warning);
        let score = finding.score.expect("near duplicate carries a score");
        assert!(score >= Config::default().thresholds.near_duplicate);
        assert_eq!(finding.left.path, "one/AGENTS.md");
        assert_eq!(finding.left.line, 4);
        assert_eq!(finding.right.path, "two/AGENTS.md");
        assert_eq!(finding.right.line, 7);
        assert_eq!(finding.left_excerpt, build_excerpt(LONG_TEXT));
        assert_eq!(
            finding.id,
            build_pair_id(
                &normalize_text(LONG_TEXT),
                &normalize_text(LONG_TEXT_ONE_CHANGED)
            )
        );
    }

    #[test]
    fn near_duplicate_skips_short_equal_and_sibling_pairs() {
        let short_documents = build_documents(vec![
            build_document(
                "one/AGENTS.md",
                vec![build_block("one two three four five six seven")],
            ),
            build_document(
                "two/AGENTS.md",
                vec![build_block("one two three four five six changed")],
            ),
        ]);
        assert!(find_near_duplicates(&short_documents, &Config::default()).is_empty());

        let equal_documents = build_documents(vec![
            build_document("one/AGENTS.md", vec![build_block(LONG_TEXT)]),
            build_document("two/AGENTS.md", vec![build_block(LONG_TEXT)]),
        ]);
        assert!(find_near_duplicates(&equal_documents, &Config::default()).is_empty());

        let sibling_documents = build_documents(vec![build_document(
            "one/AGENTS.md",
            vec![
                build_block_with_headings(LONG_TEXT, &["guide", "first"]),
                build_block_with_headings(LONG_TEXT_ONE_CHANGED, &["guide", "second"]),
            ],
        )]);
        assert!(find_near_duplicates(&sibling_documents, &Config::default()).is_empty());
    }

    #[test]
    fn near_duplicate_matches_across_documents_under_sibling_headings() {
        let documents = build_documents(vec![
            build_document(
                "one/AGENTS.md",
                vec![build_block_with_headings(LONG_TEXT, &["guide", "first"])],
            ),
            build_document(
                "two/AGENTS.md",
                vec![build_block_with_headings(
                    LONG_TEXT_ONE_CHANGED,
                    &["guide", "second"],
                )],
            ),
        ]);
        assert_eq!(
            find_near_duplicates(&documents, &Config::default()).len(),
            1
        );
    }

    #[test]
    fn paragraph_collection_excludes_code_and_table_rows() {
        let document = build_document(
            "one/AGENTS.md",
            vec![
                build_block("Paragraph words here."),
                build_block_of_kind(BlockKind::TableRow, "Table row words here."),
                build_block_of_kind(BlockKind::Code, "Code block words here."),
            ],
        );
        let paragraphs = collect_document_paragraph_blocks(&document);
        assert_eq!(paragraphs.len(), 1);
        assert_eq!(paragraphs[0].block.kind, BlockKind::Paragraph);

        let semantic_blocks = collect_document_semantic_blocks(&document);
        assert_eq!(semantic_blocks.len(), 2);
        assert!(
            semantic_blocks
                .iter()
                .all(|block_reference| block_reference.block.kind != BlockKind::Code)
        );
    }
}
