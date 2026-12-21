//! Searches existing rule blocks for text that already states a rule.

use crate::Error;
use crate::check::{
    BlockReference, build_location, collect_semantic_blocks, contains_phrase, load_documents,
};
use crate::config::Config;
use crate::constant::{
    BGE_QUERY_PREFIX, EMBEDDING_VECTOR_COUNT_MESSAGE, EXACT_MATCH_SCORE, SHINGLE_WORDS,
};
use crate::embedding::{Embed, compute_cosine_similarity};
use crate::markdown::{Block, BlockKind, build_excerpt, normalize_text};
use crate::report::Location;
use crate::shingle::{build_shingle_set, compute_shingle_jaccard};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// How a query matched a block.
///
/// Variant order is the match priority and the sort order of matches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum MatchKind {
    /// The block text equals the query after normalising.
    Exact,
    /// The query and the block contain one another as a whole-word phrase,
    /// in either direction.
    Phrase,
    /// The block shares most of its shingles with the query.
    NearDuplicate,
    /// The block embedding is similar to the query embedding.
    Semantic,
}

/// One existing block that matches a query.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct QueryMatch {
    /// How the block matched the query.
    pub kind: MatchKind,
    /// Similarity score of the match.
    pub score: f32,
    /// File and line of the block.
    pub location: Location,
    /// Short excerpt from the block.
    pub excerpt: String,
}

/// Matches of a query against the rule blocks of a tree.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct QueryResult {
    /// The query text.
    pub query: String,
    /// Every block at or above the threshold, best first.
    pub matches: Vec<QueryMatch>,
    /// Number of files searched.
    pub files: usize,
    /// Number of blocks examined.
    pub blocks: usize,
    /// Number of blocks embedded.
    pub embedded_blocks: usize,
}

/// Searches the rule blocks under `root` for matches to `query`.
pub fn search(
    root: &Path,
    config: &Config,
    query: &str,
    threshold: f32,
    embedder: Option<&mut dyn Embed>,
) -> Result<QueryResult, Error> {
    let normalized_query = normalize_text(query);
    if normalized_query.is_empty() {
        return Err(Error::EmptyQuery);
    }
    let (_, documents) = load_documents(root, config)?;
    let files = documents.len();
    let blocks = documents
        .values()
        .map(|document| document.blocks.len())
        .sum();
    let semantic_blocks = collect_semantic_blocks(&documents);
    let semantic_scores = build_semantic_scores(&semantic_blocks, &normalized_query, embedder)?;
    let embedded_blocks = semantic_scores
        .as_ref()
        .map_or(0, |scores| scores.embedded_blocks);
    let query_shingles = build_shingle_set(&normalized_query, SHINGLE_WORDS);
    let mut matches = Vec::new();
    for document in documents.values() {
        for block in &document.blocks {
            let block_reference = BlockReference {
                path: &document.path,
                block,
            };
            let Some((kind, score)) = match_block(
                &block_reference,
                &normalized_query,
                &query_shingles,
                config,
                semantic_scores.as_ref(),
                threshold,
            ) else {
                continue;
            };
            matches.push(build_query_match(&block_reference, kind, score));
        }
    }
    sort_matches(&mut matches);
    Ok(QueryResult {
        query: query.to_string(),
        matches,
        files,
        blocks,
        embedded_blocks,
    })
}

/// Semantic similarities of unique block texts to a query.
struct SemanticScores<'a> {
    /// Cosine similarity for each unique normalised block text.
    scores: BTreeMap<&'a str, f32>,
    /// Number of unique block texts embedded.
    embedded_blocks: usize,
}

/// Embeds the unique non-code block texts and the query in one model call and
/// returns each block text's cosine similarity to the query.
fn build_semantic_scores<'a>(
    blocks: &[BlockReference<'a>],
    normalized_query: &str,
    embedder: Option<&mut dyn Embed>,
) -> Result<Option<SemanticScores<'a>>, Error> {
    let Some(embedder) = embedder else {
        return Ok(None);
    };
    let mut unique_texts: Vec<&'a str> = Vec::new();
    for block_reference in blocks {
        let text = block_reference.block.normalized.as_str();
        if unique_texts.contains(&text) {
            continue;
        }
        unique_texts.push(text);
    }
    let embedded_blocks = unique_texts.len();
    let mut request: Vec<String> = unique_texts
        .iter()
        .map(|text| (*text).to_string())
        .collect();
    request.push(format!("{BGE_QUERY_PREFIX}{normalized_query}"));
    let embeddings = embedder.embed(&request)?;
    if embeddings.len() != request.len() {
        return Err(Error::Embedding(EMBEDDING_VECTOR_COUNT_MESSAGE.to_string()));
    }
    let (query_embedding, block_embeddings) = embeddings
        .split_last()
        .ok_or_else(|| Error::Embedding(EMBEDDING_VECTOR_COUNT_MESSAGE.to_string()))?;
    let query_vector = query_embedding.as_slice();
    let scores = unique_texts
        .iter()
        .zip(block_embeddings.iter())
        .map(|(text, vector)| (*text, compute_cosine_similarity(vector, query_vector)))
        .collect();
    Ok(Some(SemanticScores {
        scores,
        embedded_blocks,
    }))
}

/// Picks the highest-priority match kind for one block, if any.
fn match_block(
    block_reference: &BlockReference<'_>,
    normalized_query: &str,
    query_shingles: &BTreeSet<String>,
    config: &Config,
    semantic_scores: Option<&SemanticScores<'_>>,
    threshold: f32,
) -> Option<(MatchKind, f32)> {
    let block = block_reference.block;
    if block.normalized == normalized_query {
        return Some((MatchKind::Exact, EXACT_MATCH_SCORE));
    }
    if block.kind == BlockKind::Code {
        return None;
    }
    if let Some(score) = compute_phrase_score(&block.normalized, normalized_query) {
        return Some((MatchKind::Phrase, score));
    }
    if let Some(score) = compute_near_duplicate_score(block, query_shingles, config) {
        return Some((MatchKind::NearDuplicate, score));
    }
    let semantic_score = *semantic_scores?.scores.get(block.normalized.as_str())?;
    if semantic_score < threshold {
        return None;
    }
    Some((MatchKind::Semantic, semantic_score))
}

/// Returns the phrase score when either text contains the other as a phrase.
fn compute_phrase_score(block_normalized: &str, query_normalized: &str) -> Option<f32> {
    let is_phrase = contains_phrase(block_normalized, query_normalized)
        || contains_phrase(query_normalized, block_normalized);
    if !is_phrase {
        return None;
    }
    let block_words = block_normalized.split_whitespace().count();
    let query_words = query_normalized.split_whitespace().count();
    let longer = block_words.max(query_words);
    let shorter = block_words.min(query_words);
    Some(shorter as f32 / longer as f32)
}

/// Returns the shingle Jaccard score when it reaches the near-duplicate threshold.
fn compute_near_duplicate_score(
    block: &Block,
    query_shingles: &BTreeSet<String>,
    config: &Config,
) -> Option<f32> {
    if query_shingles.is_empty() {
        return None;
    }
    let block_shingles = build_shingle_set(&block.normalized, SHINGLE_WORDS);
    if block_shingles.is_empty() {
        return None;
    }
    let score = compute_shingle_jaccard(&block_shingles, query_shingles);
    if score < config.thresholds.near_duplicate {
        return None;
    }
    Some(score)
}

/// Builds the reported match for one block.
fn build_query_match(
    block_reference: &BlockReference<'_>,
    kind: MatchKind,
    score: f32,
) -> QueryMatch {
    QueryMatch {
        kind,
        score,
        location: build_location(block_reference),
        excerpt: build_excerpt(&block_reference.block.text),
    }
}

/// Sorts matches by kind priority, score, path and line.
fn sort_matches(matches: &mut [QueryMatch]) {
    matches.sort_by(|left, right| {
        left.kind
            .cmp(&right.kind)
            .then_with(|| right.score.total_cmp(&left.score))
            .then_with(|| left.location.path.cmp(&right.location.path))
            .then_with(|| left.location.line.cmp(&right.location.line))
    });
}
