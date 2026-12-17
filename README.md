# pudu

Checks `AGENTS.md` files and skills for duplicated and restated rules.

`pudu` walks a directory (nested repositories included) and maps each
`AGENTS.md` to the skills at its own level. A unit owns the skills matching
`skills_glob` relative to the directory holding its `AGENTS.md`; skills without
a same-level `AGENTS.md` are reported as orphans.

## Checks

| Rule | Compares | Method | Severity |
| --- | --- | --- | --- |
| `dup` | any block to any block | exact match after normalising | error |
| `names-skill` | a unit's `AGENTS.md` to its own skill ids | lexical | error |
| `skill-skill` | skills to skills | cosine similarity ≥ 0.90 | warning |
| `agents-skill` | a unit's `AGENTS.md` to its own skills | cosine similarity ≥ 0.80 | warning |
| `stale-allow` | allowlist entries that match nothing | — | warning |

Blocks are paragraphs, list-item paragraphs, table rows and code blocks (code
blocks take part in `dup` only). Headings, frontmatter and blocks shorter than
`min_words` are skipped. Embeddings use `bge-small-en-v1.5` through
[fastembed](https://crates.io/crates/fastembed) on the CPU; vectors are cached by
content hash under the user cache directory (`PUDU_CACHE_DIR` overrides it).

## Usage

```text
pudu [PATH]                    check PATH (default: current directory)
pudu check [PATH] [--config FILE] [--format text|json] [--no-embed] [--deny-warnings]
                               [--color auto|always|never]
pudu scope [PATH]              print units, owned skills and orphans
pudu init [PATH] [--force]     write the default pudu.toml
pudu allow <ID> --reason TEXT [--path PATH]   accept a semantic finding
```

Text output is colored when stdout is a terminal; `NO_COLOR` disables it and
`--color auto|always|never` overrides the default (`auto`). JSON output is never
colored.

In text output, findings that share a severity, rule and first location are
grouped under one header with their matches indented; a single finding keeps the
`left ↔ right` pair line. JSON output stays flat, one entry per finding.

Exit codes: `0` clean, `1` errors (or warnings with `--deny-warnings`), `2`
usage or runtime error. The first embedding run downloads the model (about
130 MB) into `<cache>/models`; the first build downloads the ONNX Runtime binary.

## Configuration

`pudu.toml` in the checked directory, or `--config FILE`. Defaults:

```toml
skills_glob = ".opencode/skills/*/SKILL.md"
exclude = [".git", ".worktrees", "node_modules", "target"]
min_words = 6

[thresholds]
skill_skill = 0.90
agents_skill = 0.80

[[allow]]
id = "<finding id>"
reason = "why the pair is accepted"
```

## Development

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --all --check
```
