# Checks

What pudu finds and how to tune it. Commands and options are in `pudu --help`.

## Checks

| Rule | Finds | Compares | Method | Severity |
| --- | --- | --- | --- | --- |
| `duplicate` | the same text in two places | any block to any block | exact match after normalising | error |
| `names-own-skill` | an `AGENTS.md` that names its own skill | a unit's `AGENTS.md` to its own skill ids | lexical | error |
| `duplicate-skill-id` | a skill id that appears in more than one skill directory | discovered skills across skill directories | exact skill id match | error |
| `repeated-sentence` | a sentence repeated in another block | any pair of non-code blocks | a sentence of at least `min_words` words contained as a phrase in the other block's normalised text; equal blocks and sibling sections of one document are skipped | warning |
| `near-duplicate` | blocks that are nearly the same | any pair of non-code blocks | 8-word shingle Jaccard ≥ 0.60; blocks under 8 words, equal blocks and sibling sections are skipped | warning |
| `repeated-in-skills` | two skills saying the same thing | skills to skills | cosine similarity ≥ 0.90 | warning |
| `agents-restates-skill` | an `AGENTS.md` restating its own skill | a unit's `AGENTS.md` to its own skills | cosine similarity ≥ 0.80 | warning |
| `repeated-in-file` | similar paragraphs within one document | paragraphs of one document to each other | cosine similarity ≥ 0.90; equal blocks and sibling sections are skipped | warning |
| `stale-allow` | allowlist entries that no longer match | the allowlist to the findings | — | warning |

Code blocks only take part in `duplicate`. `repeated-in-file` compares
paragraphs within one document and skips code blocks and table rows.
`repeated-sentence` and `near-duplicate` run without embeddings; `--no-embed`
skips the embedding checks (`repeated-in-skills`, `agents-restates-skill`,
`repeated-in-file`).

## Output and exit codes

- Text findings that share a severity, rule and first location are grouped under
  one header with their matches indented. A single finding keeps the
  `left ↔ right` line.
- Findings show the full compared text with whitespace collapsed to single
  spaces; query matches show the full block text.
- JSON output is flat, one entry per finding, and never colored.

| Exit code | Meaning |
| --- | --- |
| `0` | clean, or query matches without `--deny-warnings` |
| `1` | errors, warnings with `--deny-warnings`, or query matches with `--deny-warnings` |
| `2` | usage or runtime error |

## Query

`pudu check --query TEXT` (or `pudu --query TEXT`) lists existing rule blocks
that already state `TEXT` instead of running the checks.

| Kind | Match |
| --- | --- |
| `exact` | block and query are equal after normalising (code blocks included) |
| `phrase` | block and query contain one another as a whole-word phrase, in either direction; score is shorter over longer word count |
| `near-duplicate` | 8-word shingle Jaccard similarity at or above `thresholds.near_duplicate` |
| `semantic` | cosine similarity between block and query embeddings at or above the query threshold (`thresholds.query`, or `--threshold`) |

Matches sort by kind (in the order above), then score descending, then path
and line. Duplicate texts at different locations are separate matches. Every
match at or above the threshold is listed (exact, phrase and near-duplicate
matches are not thresholded), with no cap on the number of matches. With
embeddings, the normalised query is embedded with the BGE retrieval prefix.
`--no-embed` lists only exact, phrase and near-duplicate matches.

Query mode exits `0` after printing matches, `1` with `--deny-warnings` when any
match is found, and `2` on a usage or runtime error, including a whitespace or
punctuation-only query.

Example on the synthetic fixture `tests/data/query/example`:

```sh
pudu check --query "Deploy only through the pipeline workflow" --no-embed tests/data/query/example
```

```text
1.00  exact  AGENTS.md:3
    Deploy only through the pipeline workflow.
0.55  phrase  AGENTS.md:5
    Deploy only through the pipeline workflow when a release is ready.

2 matches (1 files, 3 blocks, 0 embedded)
```

## Configuration

`pudu.toml` in the checked directory, or `--config FILE`. Defaults:

```toml
skills_glob = ".opencode/skills/*/SKILL.md"
exclude = [".git", ".worktrees", "node_modules", "target"]
min_words = 6

[thresholds]
skill_skill = 0.90
agents_skill = 0.80
near_duplicate = 0.60
repeated_in_file = 0.90
query = 0.70

[[allow]]
id = "<finding id>"
reason = "why the pair is accepted"
```

The existing `skill_skill` and `agents_skill` keys keep their names.

`skills_glob` takes one glob string or a list of globs, for example
`skills_glob = ["playbook/skills/*/SKILL.md", "apps/pudu/skills/*/SKILL.md"]`.
Every glob is matched relative to each unit directory. Directories in `exclude`
are skipped during discovery; a skill inside an excluded directory is found only
when the glob names the excluded directory literally.

Each finding prints an `id`. When a semantic match (`repeated-in-skills`,
`agents-restates-skill`, `repeated-in-file`) is intended, accept it with
`pudu allow <ID> --reason TEXT`; an entry that stops matching is reported as
`stale-allow`. `repeated-sentence` and `near-duplicate` are not allow-listable;
fix them directly. Errors can't be allowed; fix them.


## Model and cache

The first build downloads the ONNX Runtime binary. The first embedding run
downloads the `bge-small-en-v1.5` model (about 130 MB). Vectors are cached under
the user cache directory; `PUDU_CACHE_DIR` overrides it.
