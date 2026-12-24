//! Runs the lexical and embedding checks on a discovered workspace.

use crate::Error;
use crate::config::Config;
use crate::constant::{
    BACKTICK, CONFIG_FILE_NAME, FIRST_LINE, NAMES_SKILL_LABEL, RULE_AGENTS_RESTATES_SKILL,
    RULE_DUPLICATE, RULE_DUPLICATE_SKILL_ID, RULE_NAMES_OWN_SKILL, RULE_NEAR_DUPLICATE,
    RULE_REPEATED_IN_FILE, RULE_REPEATED_IN_SKILLS, RULE_REPEATED_SENTENCE, RULE_STALE_ALLOW,
    SHINGLE_WORDS, SKILL_WORD, SPACE,
};
use crate::discovery::{Scope, Skill, Unit, discover};
use crate::embedding::{Embed, compute_cosine_similarity};
use crate::markdown::{
    Block, BlockKind, SkillFrontmatter, collapse_whitespace, normalize_text, parse_blocks,
    parse_frontmatter, split_sentences,
};
use crate::report::{Finding, Location, Severity, build_pair_id};
use crate::shingle::{build_shingle_set, compute_near_duplicate_score};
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
pub(crate) struct BlockReference<'a> {
    /// Display path of the file the block came from.
    pub(crate) path: &'a str,
    /// The referenced block.
    pub(crate) block: &'a Block,
}

/// One sentence eligible for the repeated-sentence check.
#[derive(Debug, Clone)]
struct EligibleSentence {
    /// Original sentence text for the finding.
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

/// Builds the report location of a block reference.
pub(crate) fn build_location(block_reference: &BlockReference<'_>) -> Location {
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
        left_text: left.block.text.clone(),
        right_text: right.block.text.clone(),
    }
}

/// Returns whether `needle` occurs in `haystack` as a whole-word phrase.
pub(crate) fn contains_phrase(haystack: &str, needle: &str) -> bool {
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
        left_text: collapse_whitespace(sentence),
        right_text: other.block.text.clone(),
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
        for (right, right_shingles) in blocks.iter().zip(&shingle_sets).skip(first_index + 1) {
            if should_skip_pair(left, right) {
                continue;
            }
            let Some(score) = compute_near_duplicate_score(
                left_shingles,
                right_shingles,
                config.thresholds.near_duplicate,
            ) else {
                continue;
            };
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
                    left_text: block.text.clone(),
                    right_text: format!("{NAMES_SKILL_LABEL}{SPACE}{BACKTICK}{skill_id}{BACKTICK}"),
                });
            }
        }
    }
    findings
}

/// Iterates over skills owned by units and orphan skills.
fn iter_scope_skills(scope: &Scope) -> impl Iterator<Item = &Skill> {
    scope
        .units
        .iter()
        .flat_map(|unit| unit.skills.iter())
        .chain(scope.orphans.iter())
}

fn build_duplicate_skill_id_finding(first: &Skill, second: &Skill) -> Finding {
    Finding {
        id: build_pair_id(&first.path, &second.path),
        rule: RULE_DUPLICATE_SKILL_ID,
        severity: Severity::Error,
        score: None,
        left: Location {
            path: first.path.clone(),
            line: FIRST_LINE,
        },
        right: Location {
            path: second.path.clone(),
            line: FIRST_LINE,
        },
        left_text: first.id.clone(),
        right_text: second.id.clone(),
    }
}

/// Reports skill ids that appear in more than one discovered skill directory.
fn find_duplicate_skill_ids(scope: &Scope) -> Vec<Finding> {
    let mut skills_by_id: BTreeMap<&str, Vec<&Skill>> = BTreeMap::new();
    for skill in iter_scope_skills(scope) {
        skills_by_id
            .entry(skill.id.as_str())
            .or_default()
            .push(skill);
    }
    let mut findings = Vec::new();
    for skills in skills_by_id.values() {
        let [first, rest @ ..] = skills.as_slice() else {
            continue;
        };
        for second in rest {
            findings.push(build_duplicate_skill_id_finding(first, second));
        }
    }
    findings
}

/// Counts the blocks in the documents after the word filter.
pub(crate) fn count_blocks(documents: &BTreeMap<String, Document>) -> usize {
    documents
        .values()
        .map(|document| document.blocks.len())
        .sum()
}

/// Collects the normalised text of each block once, in first-seen order.
pub(crate) fn collect_unique_texts<'a>(blocks: &[BlockReference<'a>]) -> Vec<&'a str> {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut texts = Vec::new();
    for block_reference in blocks {
        let text = block_reference.block.normalized.as_str();
        if seen.insert(text) {
            texts.push(text);
        }
    }
    texts
}

/// Collects every non-code block of the documents in path order.
pub(crate) fn collect_semantic_blocks(
    documents: &BTreeMap<String, Document>,
) -> Vec<BlockReference<'_>> {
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
    embedder: &mut dyn Embed,
) -> Result<(Vec<Finding>, Vec<Finding>, usize), Error> {
    let blocks = collect_semantic_blocks(documents);
    let texts = collect_unique_texts(&blocks);
    let request: Vec<String> = texts.iter().map(|text| (*text).to_string()).collect();
    let embeddings = embedder.embed(&request)?;
    let vectors: BTreeMap<&str, &[f32]> = texts
        .iter()
        .zip(embeddings.iter())
        .map(|(text, vector)| (*text, vector.as_slice()))
        .collect();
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

    let skill_documents: Vec<(&Document, Vec<BlockReference<'_>>)> = iter_scope_skills(scope)
        .map(|skill| skill.path.as_str())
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
            left_text: entry.id.clone(),
            right_text: collapse_whitespace(&entry.reason),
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

/// Discovers a workspace and reads every rule document under `root`.
pub(crate) fn load_documents(
    root: &Path,
    config: &Config,
) -> Result<(Scope, BTreeMap<String, Document>), Error> {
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
    Ok((scope, documents))
}

/// Runs every check against the workspace rooted at `root`; `embedder` adds the
/// semantic checks when provided.
pub fn analyze(
    root: &Path,
    config: &Config,
    embedder: Option<&mut dyn Embed>,
) -> Result<Analysis, Error> {
    let (scope, documents) = load_documents(root, config)?;

    let mut findings = find_duplicates(&documents);
    findings.extend(find_repeated_sentences(&documents, config));
    findings.extend(find_near_duplicates(&documents, config));
    findings.extend(find_skill_name_mentions(&scope, &documents));
    findings.extend(find_duplicate_skill_ids(&scope));
    let files = documents.len();
    let blocks = count_blocks(&documents);
    let embedded_blocks = match embedder {
        Some(embedder) => {
            let (mut warnings, stale_findings, embedded_blocks) =
                find_semantic_findings(&scope, &documents, config, embedder)?;
            findings.extend(stale_findings);
            findings.append(&mut warnings);
            embedded_blocks
        }
        None => 0,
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
