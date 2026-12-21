//! Tests for querying existing rule blocks through the library and CLI.

use crate::common::constant::{
    ABOVE_THRESHOLD_VECTOR, BELOW_THRESHOLD_VECTOR, CONFIG_QUERY_THRESHOLD, COSINE_TOLERANCE,
    EMBEDDING_OTHER_BLOCK, EMBEDDING_QUERY, EMBEDDING_SHARED_BLOCK, EMPTY_PUNCTUATION_QUERY,
    EMPTY_WHITESPACE_QUERY, EXACT_CODE_BLOCK, EXACT_CODE_QUERY, EXACT_SHARED_BLOCK,
    EXACT_SHARED_QUERY, EXAMPLE_BLOCK_COUNT, EXAMPLE_EXACT_BLOCK, EXAMPLE_EXACT_LINE,
    EXAMPLE_FILE_COUNT, EXAMPLE_MATCH_COUNT, EXAMPLE_PHRASE_BLOCK, EXAMPLE_PHRASE_LINE,
    EXAMPLE_PHRASE_SCORE, EXAMPLE_QUERY, LONG_TEXT_BLOCK, MANY_MATCH_COUNT, MANY_QUERY,
    MATCHING_QUERY, NEAR_DUPLICATE_ABOVE_BLOCK, NEAR_DUPLICATE_ABOVE_SCORE,
    NEAR_DUPLICATE_BELOW_BLOCK, NO_MATCH_QUERY, ORDERING_ALPHA_PATH, ORDERING_BELOW_SEMANTIC_BLOCK,
    ORDERING_BETA_PATH, ORDERING_LONG_PHRASE_SCORE, ORDERING_PHRASE_BLOCK,
    ORDERING_PHRASE_LONG_BLOCK, ORDERING_PHRASE_SCORE, ORDERING_SEMANTIC_BLOCK,
    PHRASE_BLOCK_CONTAINS_QUERY, PHRASE_FORWARD_SCORE, PHRASE_LONG_QUERY, PHRASE_QUERY,
    PHRASE_REVERSE_SCORE, PHRASE_SHORT_BLOCK, QUERY_EMBEDDING_PATH, QUERY_EXACT_PATH,
    QUERY_EXAMPLE_PATH, QUERY_LONG_TEXT_PATH, QUERY_MANY_PATH, QUERY_NEAR_DUPLICATE_PATH,
    QUERY_ORDERING_PATH, QUERY_PHRASE_PATH, QUERY_SEMANTIC_PATH, QUERY_THRESHOLD_CONFIG_PATH,
    QUERY_VECTOR, SEMANTIC_ABOVE_BLOCK, SEMANTIC_ABOVE_SCORE, SEMANTIC_BELOW_BLOCK, SEMANTIC_QUERY,
    STRICT_NEAR_DUPLICATE_THRESHOLD, SUB_AGENTS_PATH,
};
use crate::common::embedding::{MappedEmbedder, ShortEmbedder};
use pudu::Error;
use pudu::config::{Config, read as read_config};
use pudu::constant::{
    AGENTS_FILE_NAME, BGE_QUERY_PREFIX, BLOCKS_LABEL, COLUMN_GAP, DEFAULT_QUERY_THRESHOLD,
    EMBEDDED_LABEL, EMBEDDING_VECTOR_COUNT_MESSAGE, ERROR_PREFIX, EXACT_MATCH_SCORE,
    EXCERPT_INDENT, FILES_LABEL, LOCATION_SEPARATOR, MATCH_KIND_EXACT_LABEL,
    MATCH_KIND_PHRASE_LABEL, MATCHES_LABEL, SCORE_DECIMALS, SPACE, SUMMARY_DETAIL_PREFIX,
    SUMMARY_DETAIL_SUFFIX, SUMMARY_LIST_SEPARATOR,
};
use pudu::markdown::normalize_text;
use pudu::query::{MatchKind, QueryMatch, QueryResult, search};
use std::path::{Path, PathBuf};
use std::process::Command;

fn build_fixture_path(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
}

fn build_query_embedding_key(query: &str) -> String {
    format!("{BGE_QUERY_PREFIX}{}", normalize_text(query))
}

fn search_fixture(relative: &str, query: &str) -> QueryResult {
    search(
        &build_fixture_path(relative),
        &Config::default(),
        query,
        DEFAULT_QUERY_THRESHOLD,
        None,
    )
    .expect("search fixture")
}

fn assert_match(query_match: &QueryMatch, kind: MatchKind, path: &str, line: usize) {
    assert_eq!(query_match.kind, kind);
    assert_eq!(query_match.location.path, path);
    assert_eq!(query_match.location.line, line);
}

fn assert_score(score: f32, expected: f32) {
    assert!(
        (score - expected).abs() < COSINE_TOLERANCE,
        "expected score {expected}, got {score}"
    );
}

fn assert_json_score(value: &serde_json::Value, expected: f32) {
    let score = value.as_f64().expect("json score");
    assert!((score - f64::from(expected)).abs() < f64::from(COSINE_TOLERANCE));
}

fn build_semantic_embedder() -> MappedEmbedder {
    MappedEmbedder::new()
        .with_vector(&build_query_embedding_key(SEMANTIC_QUERY), &QUERY_VECTOR)
        .with_vector(
            &normalize_text(SEMANTIC_ABOVE_BLOCK),
            &ABOVE_THRESHOLD_VECTOR,
        )
        .with_vector(
            &normalize_text(SEMANTIC_BELOW_BLOCK),
            &BELOW_THRESHOLD_VECTOR,
        )
}

fn binary() -> Command {
    Command::new(env!("CARGO_BIN_EXE_pudu"))
}

fn run_example_query(extra_args: &[&str]) -> std::process::Output {
    binary()
        .arg("check")
        .arg(build_fixture_path(QUERY_EXAMPLE_PATH))
        .args(["--no-embed", "--query", EXAMPLE_QUERY])
        .args(extra_args)
        .output()
        .expect("run example query")
}

fn build_expected_example_report() -> String {
    let exact_score = format!("{EXACT_MATCH_SCORE:.SCORE_DECIMALS$}");
    let phrase_score = format!("{EXAMPLE_PHRASE_SCORE:.SCORE_DECIMALS$}");
    let exact_location = format!("{AGENTS_FILE_NAME}{LOCATION_SEPARATOR}{EXAMPLE_EXACT_LINE}");
    let phrase_location = format!("{AGENTS_FILE_NAME}{LOCATION_SEPARATOR}{EXAMPLE_PHRASE_LINE}");
    format!(
        "{exact_score}{COLUMN_GAP}{MATCH_KIND_EXACT_LABEL}{COLUMN_GAP}{exact_location}\n{EXCERPT_INDENT}{EXAMPLE_EXACT_BLOCK}\n{phrase_score}{COLUMN_GAP}{MATCH_KIND_PHRASE_LABEL}{COLUMN_GAP}{phrase_location}\n{EXCERPT_INDENT}{EXAMPLE_PHRASE_BLOCK}\n\n{EXAMPLE_MATCH_COUNT}{SPACE}{MATCHES_LABEL}{SUMMARY_DETAIL_PREFIX}{EXAMPLE_FILE_COUNT}{SPACE}{FILES_LABEL}{SUMMARY_LIST_SEPARATOR}{EXAMPLE_BLOCK_COUNT}{SPACE}{BLOCKS_LABEL}{SUMMARY_LIST_SEPARATOR}0{SPACE}{EMBEDDED_LABEL}{SUMMARY_DETAIL_SUFFIX}\n"
    )
}

#[test]
fn exact_query_matches_paragraphs_and_code_blocks() {
    let shared = search_fixture(QUERY_EXACT_PATH, EXACT_SHARED_QUERY);
    assert_eq!(shared.files, 2);
    assert_eq!(shared.blocks, 4);
    assert_eq!(shared.embedded_blocks, 0);
    assert_eq!(shared.query, EXACT_SHARED_QUERY);
    assert_eq!(shared.matches.len(), 2);
    assert_match(&shared.matches[0], MatchKind::Exact, AGENTS_FILE_NAME, 3);
    assert_eq!(shared.matches[0].text, EXACT_SHARED_BLOCK);
    assert_eq!(shared.matches[0].score, EXACT_MATCH_SCORE);
    assert_match(&shared.matches[1], MatchKind::Exact, SUB_AGENTS_PATH, 1);
    assert_eq!(shared.matches[1].text, EXACT_SHARED_BLOCK);
    assert_eq!(shared.matches[1].score, EXACT_MATCH_SCORE);

    let code = search_fixture(QUERY_EXACT_PATH, EXACT_CODE_QUERY);
    assert_eq!(code.matches.len(), 1);
    assert_match(&code.matches[0], MatchKind::Exact, AGENTS_FILE_NAME, 5);
    assert_eq!(code.matches[0].text, EXACT_CODE_BLOCK);
    assert_eq!(code.matches[0].score, EXACT_MATCH_SCORE);
}

#[test]
fn phrase_query_matches_in_both_directions_with_word_ratio_score() {
    let forward = search_fixture(QUERY_PHRASE_PATH, PHRASE_QUERY);
    assert_eq!(forward.matches.len(), 1);
    assert_match(&forward.matches[0], MatchKind::Phrase, AGENTS_FILE_NAME, 3);
    assert_eq!(forward.matches[0].text, PHRASE_BLOCK_CONTAINS_QUERY);
    assert_score(forward.matches[0].score, PHRASE_FORWARD_SCORE);

    let reverse = search_fixture(QUERY_PHRASE_PATH, PHRASE_LONG_QUERY);
    assert_eq!(reverse.matches.len(), 1);
    assert_match(&reverse.matches[0], MatchKind::Phrase, AGENTS_FILE_NAME, 5);
    assert_eq!(reverse.matches[0].text, PHRASE_SHORT_BLOCK);
    assert_score(reverse.matches[0].score, PHRASE_REVERSE_SCORE);
}

#[test]
fn near_duplicate_respects_configured_shingle_threshold() {
    let fixture_path = build_fixture_path(QUERY_NEAR_DUPLICATE_PATH);
    let default_result = search_fixture(QUERY_NEAR_DUPLICATE_PATH, MATCHING_QUERY);
    assert_eq!(default_result.matches.len(), 1);
    assert_match(
        &default_result.matches[0],
        MatchKind::NearDuplicate,
        AGENTS_FILE_NAME,
        3,
    );
    assert_eq!(default_result.matches[0].text, NEAR_DUPLICATE_ABOVE_BLOCK);
    assert!(
        default_result
            .matches
            .iter()
            .all(|query_match| query_match.text != NEAR_DUPLICATE_BELOW_BLOCK)
    );
    assert_score(default_result.matches[0].score, NEAR_DUPLICATE_ABOVE_SCORE);

    let mut at_threshold_config = Config::default();
    at_threshold_config.thresholds.near_duplicate = NEAR_DUPLICATE_ABOVE_SCORE;
    let at_threshold = search(
        &fixture_path,
        &at_threshold_config,
        MATCHING_QUERY,
        DEFAULT_QUERY_THRESHOLD,
        None,
    )
    .expect("search at threshold");
    assert_eq!(at_threshold.matches.len(), 1);

    let mut strict_config = Config::default();
    strict_config.thresholds.near_duplicate = STRICT_NEAR_DUPLICATE_THRESHOLD;
    let strict = search(
        &fixture_path,
        &strict_config,
        MATCHING_QUERY,
        DEFAULT_QUERY_THRESHOLD,
        None,
    )
    .expect("search strict threshold");
    assert!(strict.matches.is_empty());
}

#[test]
fn semantic_matches_use_embedding_threshold() {
    let mut embedder = build_semantic_embedder();
    let result = search(
        &build_fixture_path(QUERY_SEMANTIC_PATH),
        &Config::default(),
        SEMANTIC_QUERY,
        DEFAULT_QUERY_THRESHOLD,
        Some(&mut embedder),
    )
    .expect("search semantic fixture");
    assert_eq!(result.embedded_blocks, 2);
    assert_eq!(embedder.get_calls().len(), 1);
    assert_eq!(
        embedder.get_calls()[0],
        vec![
            normalize_text(SEMANTIC_ABOVE_BLOCK),
            normalize_text(SEMANTIC_BELOW_BLOCK),
            build_query_embedding_key(SEMANTIC_QUERY),
        ]
    );
    assert_eq!(result.matches.len(), 1);
    assert_match(&result.matches[0], MatchKind::Semantic, AGENTS_FILE_NAME, 3);
    assert_eq!(result.matches[0].text, SEMANTIC_ABOVE_BLOCK);
    assert_score(result.matches[0].score, SEMANTIC_ABOVE_SCORE);
}

#[test]
fn short_embedding_response_is_an_error() {
    let mut embedder = ShortEmbedder;
    let result = search(
        &build_fixture_path(QUERY_SEMANTIC_PATH),
        &Config::default(),
        SEMANTIC_QUERY,
        DEFAULT_QUERY_THRESHOLD,
        Some(&mut embedder),
    );
    assert!(matches!(
        result,
        Err(Error::Embedding(ref message)) if message == EMBEDDING_VECTOR_COUNT_MESSAGE
    ));
}

#[test]
fn search_uses_given_threshold_instead_of_config_query_threshold() {
    let config = read_config(&build_fixture_path(QUERY_THRESHOLD_CONFIG_PATH))
        .expect("read query threshold config");
    assert_eq!(config.thresholds.query, CONFIG_QUERY_THRESHOLD);
    assert_eq!(Config::default().thresholds.query, DEFAULT_QUERY_THRESHOLD);

    let fixture_path = build_fixture_path(QUERY_SEMANTIC_PATH);
    let mut override_embedder = build_semantic_embedder();
    let overridden = search(
        &fixture_path,
        &config,
        SEMANTIC_QUERY,
        DEFAULT_QUERY_THRESHOLD,
        Some(&mut override_embedder),
    )
    .expect("search with override threshold");
    assert_eq!(overridden.matches.len(), 1);
    assert_eq!(overridden.matches[0].kind, MatchKind::Semantic);
    assert_score(overridden.matches[0].score, SEMANTIC_ABOVE_SCORE);

    let mut configured_embedder = build_semantic_embedder();
    let configured = search(
        &fixture_path,
        &config,
        SEMANTIC_QUERY,
        config.thresholds.query,
        Some(&mut configured_embedder),
    )
    .expect("search with config threshold");
    assert!(configured.matches.is_empty());
}

#[test]
fn empty_or_punctuation_only_query_is_rejected() {
    let fixture_path = build_fixture_path(QUERY_PHRASE_PATH);
    for query in [EMPTY_WHITESPACE_QUERY, EMPTY_PUNCTUATION_QUERY] {
        let result = search(
            &fixture_path,
            &Config::default(),
            query,
            DEFAULT_QUERY_THRESHOLD,
            None,
        );
        assert!(matches!(result, Err(Error::EmptyQuery)));
    }
}

#[test]
fn embedder_receives_unique_block_texts_then_prefixed_query() {
    let fixture_path = build_fixture_path(QUERY_EMBEDDING_PATH);
    let without_embedder = search(
        &fixture_path,
        &Config::default(),
        EMBEDDING_QUERY,
        DEFAULT_QUERY_THRESHOLD,
        None,
    )
    .expect("search without embedder");
    assert_eq!(without_embedder.files, 2);
    assert_eq!(without_embedder.blocks, 4);
    assert_eq!(without_embedder.embedded_blocks, 0);
    assert_eq!(without_embedder.matches.len(), 2);

    let mut embedder = MappedEmbedder::new();
    let with_embedder = search(
        &fixture_path,
        &Config::default(),
        EMBEDDING_QUERY,
        DEFAULT_QUERY_THRESHOLD,
        Some(&mut embedder),
    )
    .expect("search with embedder");
    assert_eq!(with_embedder.embedded_blocks, 2);
    assert_eq!(embedder.get_calls().len(), 1);
    assert_eq!(
        embedder.get_calls()[0],
        vec![
            normalize_text(EMBEDDING_SHARED_BLOCK),
            normalize_text(EMBEDDING_OTHER_BLOCK),
            build_query_embedding_key(EMBEDDING_QUERY),
        ]
    );
    assert_eq!(with_embedder.matches.len(), 2);
}

#[test]
fn matches_sort_by_kind_score_path_and_line_with_one_match_per_block() {
    let mut embedder = MappedEmbedder::new()
        .with_vector(&build_query_embedding_key(MATCHING_QUERY), &QUERY_VECTOR)
        .with_vector(&normalize_text(ORDERING_PHRASE_BLOCK), &QUERY_VECTOR)
        .with_vector(
            &normalize_text(ORDERING_SEMANTIC_BLOCK),
            &ABOVE_THRESHOLD_VECTOR,
        )
        .with_vector(
            &normalize_text(ORDERING_BELOW_SEMANTIC_BLOCK),
            &BELOW_THRESHOLD_VECTOR,
        );
    let result = search(
        &build_fixture_path(QUERY_ORDERING_PATH),
        &Config::default(),
        MATCHING_QUERY,
        DEFAULT_QUERY_THRESHOLD,
        Some(&mut embedder),
    )
    .expect("search ordering fixture");
    assert_eq!(result.embedded_blocks, 7);
    assert_eq!(result.matches.len(), 7);
    assert_match(&result.matches[0], MatchKind::Exact, ORDERING_ALPHA_PATH, 3);
    assert_match(&result.matches[1], MatchKind::Exact, ORDERING_ALPHA_PATH, 5);
    assert_match(&result.matches[2], MatchKind::Exact, ORDERING_BETA_PATH, 5);
    assert_match(&result.matches[3], MatchKind::Phrase, ORDERING_BETA_PATH, 3);
    assert_match(&result.matches[4], MatchKind::Phrase, ORDERING_BETA_PATH, 7);
    assert_match(
        &result.matches[5],
        MatchKind::NearDuplicate,
        ORDERING_ALPHA_PATH,
        7,
    );
    assert_match(
        &result.matches[6],
        MatchKind::Semantic,
        ORDERING_BETA_PATH,
        9,
    );
    for exact_match in &result.matches[0..3] {
        assert_eq!(exact_match.score, EXACT_MATCH_SCORE);
    }
    assert_score(result.matches[3].score, ORDERING_PHRASE_SCORE);
    assert_score(result.matches[4].score, ORDERING_LONG_PHRASE_SCORE);
    assert_score(result.matches[5].score, NEAR_DUPLICATE_ABOVE_SCORE);
    assert_score(result.matches[6].score, SEMANTIC_ABOVE_SCORE);
    assert_eq!(result.matches[3].text, ORDERING_PHRASE_BLOCK);
    assert_eq!(result.matches[4].text, ORDERING_PHRASE_LONG_BLOCK);
    assert_eq!(result.matches[5].text, NEAR_DUPLICATE_ABOVE_BLOCK);
    assert_eq!(result.matches[6].text, ORDERING_SEMANTIC_BLOCK);
}

#[test]
fn query_lists_every_match_without_a_cap() {
    let result = search_fixture(QUERY_MANY_PATH, MANY_QUERY);
    assert_eq!(result.files, 1);
    assert_eq!(result.blocks, MANY_MATCH_COUNT);
    assert_eq!(result.matches.len(), MANY_MATCH_COUNT);
    assert!(
        result
            .matches
            .iter()
            .all(|query_match| query_match.kind == MatchKind::Phrase)
    );
    assert!(result.matches.windows(2).all(|pair| {
        pair[0].location.path == pair[1].location.path
            && pair[0].location.line < pair[1].location.line
    }));
}

#[test]
fn query_text_output_matches_constant_rendering() {
    let output = run_example_query(&[]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        build_expected_example_report()
    );

    let bare = binary()
        .arg(build_fixture_path(QUERY_EXAMPLE_PATH))
        .args(["--no-embed", "--query", EXAMPLE_QUERY])
        .output()
        .expect("run query without check subcommand");
    assert_eq!(bare.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&bare.stdout),
        build_expected_example_report()
    );
}

#[test]
fn query_json_has_query_matches_and_summary() {
    let output = run_example_query(&["--format", "json"]);
    assert_eq!(output.status.code(), Some(0));
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).expect("json output");
    assert_eq!(value["query"].as_str(), Some(EXAMPLE_QUERY));
    let matches = value["matches"].as_array().expect("matches array");
    assert_eq!(matches.len(), EXAMPLE_MATCH_COUNT);
    assert_eq!(matches[0]["kind"].as_str(), Some(MATCH_KIND_EXACT_LABEL));
    assert_json_score(&matches[0]["score"], EXACT_MATCH_SCORE);
    assert_eq!(
        matches[0]["location"]["path"].as_str(),
        Some(AGENTS_FILE_NAME)
    );
    assert_eq!(
        matches[0]["location"]["line"].as_u64(),
        Some(EXAMPLE_EXACT_LINE as u64)
    );
    assert_eq!(matches[0]["text"].as_str(), Some(EXAMPLE_EXACT_BLOCK));
    assert_eq!(matches[1]["kind"].as_str(), Some(MATCH_KIND_PHRASE_LABEL));
    assert_json_score(&matches[1]["score"], EXAMPLE_PHRASE_SCORE);
    assert_eq!(
        matches[1]["location"]["path"].as_str(),
        Some(AGENTS_FILE_NAME)
    );
    assert_eq!(
        matches[1]["location"]["line"].as_u64(),
        Some(EXAMPLE_PHRASE_LINE as u64)
    );
    assert_eq!(matches[1]["text"].as_str(), Some(EXAMPLE_PHRASE_BLOCK));

    let summary = &value["summary"];
    assert_eq!(
        summary["matches"].as_u64(),
        Some(EXAMPLE_MATCH_COUNT as u64)
    );
    assert_eq!(summary["files"].as_u64(), Some(EXAMPLE_FILE_COUNT as u64));
    assert_eq!(summary["blocks"].as_u64(), Some(EXAMPLE_BLOCK_COUNT as u64));
    assert_eq!(summary["embedded_blocks"].as_u64(), Some(0));
}

#[test]
fn long_query_match_is_printed_in_full_in_text_and_json_output() {
    let fixture = build_fixture_path(QUERY_LONG_TEXT_PATH);
    let text = binary()
        .arg("check")
        .arg(&fixture)
        .args(["--no-embed", "--query", LONG_TEXT_BLOCK])
        .output()
        .expect("run long query");
    assert_eq!(text.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&text.stdout);
    assert!(stdout.contains(&format!("{EXCERPT_INDENT}{LONG_TEXT_BLOCK}")));

    let json = binary()
        .arg("check")
        .arg(&fixture)
        .args(["--no-embed", "--query", LONG_TEXT_BLOCK, "--format", "json"])
        .output()
        .expect("run long query json");
    assert_eq!(json.status.code(), Some(0));
    let value: serde_json::Value = serde_json::from_slice(&json.stdout).expect("json output");
    assert_eq!(value["matches"][0]["text"].as_str(), Some(LONG_TEXT_BLOCK));
}

#[test]
fn query_deny_warnings_fails_only_when_matches_exist() {
    let denied = run_example_query(&["--deny-warnings"]);
    assert_eq!(denied.status.code(), Some(1));
    let clean = binary()
        .arg("check")
        .arg(build_fixture_path(QUERY_EXAMPLE_PATH))
        .args(["--no-embed", "--query", NO_MATCH_QUERY, "--deny-warnings"])
        .output()
        .expect("run clean denied query");
    assert_eq!(clean.status.code(), Some(0));
}

#[test]
fn threshold_requires_query_and_is_accepted_with_query() {
    let threshold_text = CONFIG_QUERY_THRESHOLD.to_string();
    let missing_query = binary()
        .arg("check")
        .arg(build_fixture_path(QUERY_EXAMPLE_PATH))
        .args(["--no-embed", "--threshold"])
        .arg(&threshold_text)
        .output()
        .expect("run threshold without query");
    assert_eq!(missing_query.status.code(), Some(2));

    let with_query = binary()
        .arg("check")
        .arg(build_fixture_path(QUERY_EXAMPLE_PATH))
        .args(["--no-embed", "--query", EXAMPLE_QUERY, "--threshold"])
        .arg(&threshold_text)
        .output()
        .expect("run threshold with query");
    assert_eq!(with_query.status.code(), Some(0));
}

#[test]
fn empty_query_exits_with_usage_error_prefix() {
    for query in [EMPTY_WHITESPACE_QUERY, EMPTY_PUNCTUATION_QUERY] {
        let output = binary()
            .arg("check")
            .arg(build_fixture_path(QUERY_EXAMPLE_PATH))
            .args(["--no-embed", "--query", query])
            .output()
            .expect("run empty query");
        assert_eq!(output.status.code(), Some(2));
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.starts_with(ERROR_PREFIX), "stderr was {stderr}");
    }
}
