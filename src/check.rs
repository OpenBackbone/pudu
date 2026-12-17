//! Runs the lexical and embedding checks on a discovered workspace.

use crate::Error;
use crate::config::Config;
use crate::constant::{
    CONFIG_FILE_NAME, RULE_AGENTS_SKILL, RULE_DUPLICATE, RULE_NAMES_SKILL, RULE_SKILL_SKILL,
    RULE_STALE_ALLOW,
};
use crate::discovery::{Scope, Unit, discover};
use crate::embedding::{cosine_similarity, embed_unique};
use crate::markdown::{
    Block, BlockKind, SkillFrontmatter, excerpt, normalize_text, parse_blocks, parse_frontmatter,
};
use crate::report::{Finding, Location, Severity, pair_id};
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
struct BlockRef<'a> {
    path: &'a str,
    block: &'a Block,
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

fn location(block_ref: &BlockRef<'_>) -> Location {
    Location {
        path: block_ref.path.to_string(),
        line: block_ref.block.line,
    }
}

fn block_finding(
    rule: &'static str,
    severity: Severity,
    score: Option<f32>,
    left: &BlockRef<'_>,
    right: &BlockRef<'_>,
) -> Finding {
    Finding {
        id: pair_id(&left.block.normalized, &right.block.normalized),
        rule,
        severity,
        score,
        left: location(left),
        right: location(right),
        left_excerpt: excerpt(&left.block.text),
        right_excerpt: excerpt(&right.block.text),
    }
}

fn contains_phrase(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return false;
    }
    let padded_haystack = format!(" {haystack} ");
    let padded_needle = format!(" {needle} ");
    padded_haystack.contains(&padded_needle)
}

/// A skill id that appears in a block. Hyphenated ids match as a phrase;
/// single-word ids only count when the word `skill` sits next to them, because
/// a single word like `otti` is also a product name.
fn mentions_skill(block: &Block, skill_id: &str) -> bool {
    let needle = normalize_text(skill_id);
    if needle.contains(' ') {
        return contains_phrase(&block.normalized, &needle);
    }
    contains_phrase(&block.normalized, &format!("skill {needle}"))
        || contains_phrase(&block.normalized, &format!("{needle} skill"))
}

fn skill_needles(unit: &Unit) -> Vec<(String, String)> {
    let mut needles: Vec<(String, String)> = Vec::new();
    for skill in &unit.skills {
        if !needles.iter().any(|(_, existing)| existing == &skill.id) {
            needles.push((skill.path.clone(), skill.id.clone()));
        }
    }
    needles
}

fn duplicate_findings(docs: &BTreeMap<String, Document>) -> Vec<Finding> {
    let mut seen: BTreeMap<&str, BlockRef<'_>> = BTreeMap::new();
    let mut findings = Vec::new();
    for document in docs.values() {
        for block in &document.blocks {
            let current = BlockRef {
                path: &document.path,
                block,
            };
            match seen.get(block.normalized.as_str()) {
                Some(first)
                    if first.path != current.path || first.block.line != current.block.line =>
                {
                    findings.push(block_finding(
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

fn names_skill_findings(scope: &Scope, docs: &BTreeMap<String, Document>) -> Vec<Finding> {
    let mut findings = Vec::new();
    for unit in &scope.units {
        let Some(agents) = docs.get(&unit.agents) else {
            continue;
        };
        for (skill_path, skill_id) in skill_needles(unit) {
            for block in &agents.blocks {
                if !mentions_skill(block, &skill_id) {
                    continue;
                }
                let skill_location = Location {
                    path: skill_path.clone(),
                    line: 1,
                };
                findings.push(Finding {
                    id: pair_id(&block.normalized, &skill_id),
                    rule: RULE_NAMES_SKILL,
                    severity: Severity::Error,
                    score: None,
                    left: Location {
                        path: agents.path.clone(),
                        line: block.line,
                    },
                    right: skill_location,
                    left_excerpt: excerpt(&block.text),
                    right_excerpt: format!("names skill `{skill_id}`"),
                });
            }
        }
    }
    findings
}

fn non_code_blocks<'a>(docs: &'a BTreeMap<String, Document>) -> Vec<BlockRef<'a>> {
    let mut blocks = Vec::new();
    for document in docs.values() {
        for block in &document.blocks {
            if block.kind != BlockKind::Code {
                blocks.push(BlockRef {
                    path: &document.path,
                    block,
                });
            }
        }
    }
    blocks
}

fn blocks_of<'a>(document: &'a Document) -> Vec<BlockRef<'a>> {
    document
        .blocks
        .iter()
        .filter(|block| block.kind != BlockKind::Code)
        .map(|block| BlockRef {
            path: &document.path,
            block,
        })
        .collect()
}

fn similarity_finding(
    rule: &'static str,
    score: f32,
    left: &BlockRef<'_>,
    right: &BlockRef<'_>,
) -> Finding {
    block_finding(rule, Severity::Warning, Some(score), left, right)
}

fn semantic_findings(
    scope: &Scope,
    docs: &BTreeMap<String, Document>,
    config: &Config,
) -> Result<(Vec<Finding>, Vec<Finding>, usize), Error> {
    let blocks = non_code_blocks(docs);
    let mut texts: Vec<String> = Vec::new();
    for block_ref in &blocks {
        let text = block_ref.block.normalized.clone();
        if !texts.contains(&text) {
            texts.push(text);
        }
    }
    let vectors = embed_unique(&texts)?;
    let embedded_blocks = texts.len();

    let allow_ids: BTreeSet<&str> = config.allow.iter().map(|entry| entry.id.as_str()).collect();
    let mut used_allow: BTreeSet<String> = BTreeSet::new();
    let mut warnings: Vec<Finding> = Vec::new();

    let score = |left_norm: &str, right_norm: &str| -> f32 {
        match (vectors.get(left_norm), vectors.get(right_norm)) {
            (Some(left), Some(right)) => cosine_similarity(left, right),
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

    // Skill <-> skill across every skill file in the tree.
    let skill_docs: Vec<(&Document, Vec<BlockRef<'_>>)> = scope
        .units
        .iter()
        .flat_map(|unit| unit.skills.iter().map(|skill| skill.path.as_str()))
        .chain(scope.orphans.iter().map(|skill| skill.path.as_str()))
        .filter_map(|path| {
            docs.get(path)
                .map(|document| (document, blocks_of(document)))
        })
        .collect();
    for first_index in 0..skill_docs.len() {
        for second_index in (first_index + 1)..skill_docs.len() {
            let (_, first_blocks) = &skill_docs[first_index];
            let (_, second_blocks) = &skill_docs[second_index];
            for left in first_blocks {
                for right in second_blocks {
                    let similarity = score(&left.block.normalized, &right.block.normalized);
                    if similarity < config.thresholds.skill_skill {
                        continue;
                    }
                    let finding = similarity_finding(RULE_SKILL_SKILL, similarity, left, right);
                    record(finding, &mut used_allow);
                }
            }
        }
    }

    // Each unit's AGENTS.md <-> its own skills only.
    for unit in &scope.units {
        let Some(agents) = docs.get(&unit.agents) else {
            continue;
        };
        let agents_blocks = blocks_of(agents);
        for skill in &unit.skills {
            let Some(skill_doc) = docs.get(&skill.path) else {
                continue;
            };
            for right in blocks_of(skill_doc) {
                for left in &agents_blocks {
                    let similarity = score(&left.block.normalized, &right.block.normalized);
                    if similarity < config.thresholds.agents_skill {
                        continue;
                    }
                    let finding = similarity_finding(RULE_AGENTS_SKILL, similarity, left, &right);
                    record(finding, &mut used_allow);
                }
            }
        }
    }

    let mut stale = Vec::new();
    for entry in &config.allow {
        if used_allow.contains(&entry.id) {
            continue;
        }
        stale.push(Finding {
            id: pair_id(&entry.id, RULE_STALE_ALLOW),
            rule: RULE_STALE_ALLOW,
            severity: Severity::Warning,
            score: None,
            left: Location {
                path: CONFIG_FILE_NAME.to_string(),
                line: 1,
            },
            right: Location {
                path: CONFIG_FILE_NAME.to_string(),
                line: 1,
            },
            left_excerpt: entry.id.clone(),
            right_excerpt: excerpt(&entry.reason),
        });
    }
    Ok((warnings, stale, embedded_blocks))
}

fn sort_findings(findings: &mut [Finding]) {
    findings.sort_by(|left, right| {
        left.severity
            .cmp(&right.severity)
            .then_with(|| match (left.score, right.score) {
                (Some(a), Some(b)) => b.total_cmp(&a),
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
    let mut docs: BTreeMap<String, Document> = BTreeMap::new();
    for unit in &scope.units {
        docs.insert(
            unit.agents.clone(),
            read_document(root, &unit.agents, config)?,
        );
        for skill in &unit.skills {
            docs.insert(
                skill.path.clone(),
                read_document(root, &skill.path, config)?,
            );
        }
    }
    for skill in &scope.orphans {
        docs.insert(
            skill.path.clone(),
            read_document(root, &skill.path, config)?,
        );
    }

    let mut findings = duplicate_findings(&docs);
    findings.extend(names_skill_findings(&scope, &docs));
    let files = docs.len();
    let blocks = docs.values().map(|document| document.blocks.len()).sum();
    let embedded_blocks = match embed {
        true => {
            let (mut warnings, stale, embedded_blocks) = semantic_findings(&scope, &docs, config)?;
            findings.extend(stale);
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

    fn block(text: &str) -> Block {
        Block {
            line: 1,
            kind: BlockKind::Paragraph,
            text: text.to_string(),
            normalized: normalize_text(text),
            word_count: 1,
        }
    }

    #[test]
    fn hyphenated_skill_id_matches_as_phrase() {
        assert!(mentions_skill(
            &block("Run the gitea-git steps."),
            "gitea-git"
        ));
        assert!(!mentions_skill(&block("Run the other steps."), "gitea-git"));
    }

    #[test]
    fn single_word_skill_id_needs_the_word_skill() {
        assert!(!mentions_skill(
            &block("Consume Otti as a release."),
            "otti"
        ));
        assert!(mentions_skill(&block("Use the skill otti first."), "otti"));
        assert!(mentions_skill(
            &block("The otti skill explains it."),
            "otti"
        ));
    }
}
