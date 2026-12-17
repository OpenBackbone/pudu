<p align="center">
  <img src="assets/pudu.svg" width="128" height="128" alt="pudu">
</p>

<h1 align="center">pudu</h1>

<p align="center">Finds rules that are written twice across <code>AGENTS.md</code> files and skills.</p>

## Why

Agent instructions grow by copy and paste. The same rule ends up in an
`AGENTS.md` and in a skill, or in two skills, and the copies drift apart until
the agent gets two answers. `pudu` finds those repeats so each rule lives in one
place.

## Install

```sh
cargo install --git https://github.com/OpenBackbone/pudu
```

The first build downloads the ONNX Runtime binary. The first embedding run
downloads the `bge-small-en-v1.5` model (about 130 MB).

### Agent skill

[`skills/pudu`](skills/pudu/SKILL.md) teaches an agent to run `pudu` and fix
findings by giving each rule one owner. Install it into your agents with:

```sh
npx skills add OpenBackbone/pudu
```

## Quick start

```sh
pudu                 # check the current directory
pudu scope           # show which skills each AGENTS.md owns
pudu --no-embed      # exact and lexical checks only, no model download
```

Example output (ids shortened):

```text
error  dup  .opencode/skills/alpha-skill/SKILL.md:8  (2 matches)  id d310c52c…
    Deploy only through the pipeline workflow.
  AGENTS.md:5
      Deploy only through the pipeline workflow.
  sub/AGENTS.md:3
      Deploy only through the pipeline workflow.
error  names-skill  AGENTS.md:3 ↔ .opencode/skills/alpha-skill/SKILL.md:1  id f5ed2310…
    Use the skill alpha-skill to run the pipeline.
    names skill `alpha-skill`

3 errors, 0 warnings (5 files, 8 blocks, 0 embedded)
```

## How it works

`pudu` walks the directory, nested repositories included. Each `AGENTS.md`
forms a **unit** with the skills at its own level (matched by `skills_glob`,
relative to the `AGENTS.md` directory). A skill with no `AGENTS.md` at its level
is an **orphan**.

```mermaid
flowchart LR
  subgraph unit["unit: repo/"]
    A["repo/AGENTS.md"] -- owns --> S1["repo/.opencode/skills/*/SKILL.md"]
  end
  O["other/.opencode/skills/x/SKILL.md<br/>(no other/AGENTS.md)"] --> orphan([orphan])
```

Each file is split into blocks: paragraphs, list-item paragraphs, table rows
and code blocks. Headings, frontmatter and blocks shorter than `min_words` are
skipped. The blocks then go through the checks:

```mermaid
flowchart LR
  F[Markdown files] --> B[blocks]
  B --> D[exact match] --> R[errors]
  B --> L[skill-name match] --> R
  B --> E["embeddings<br/>(fastembed, CPU, cached)"] --> C[cosine similarity] --> AL{in allowlist?}
  AL -- no --> W[warnings]
  R & W --> OUT[report]
```

Embeddings use `bge-small-en-v1.5` through
[fastembed](https://crates.io/crates/fastembed). Vectors are cached by content
hash under the user cache directory; `PUDU_CACHE_DIR` overrides it.

## Checks

| Rule | Finds | Compares | Method | Severity |
| --- | --- | --- | --- | --- |
| `dup` | the same text in two places | any block to any block | exact match after normalising | error |
| `names-skill` | an `AGENTS.md` that names its own skill | a unit's `AGENTS.md` to its own skill ids | lexical | error |
| `skill-skill` | two skills saying the same thing | skills to skills | cosine similarity ≥ 0.90 | warning |
| `agents-skill` | an `AGENTS.md` restating its own skill | a unit's `AGENTS.md` to its own skills | cosine similarity ≥ 0.80 | warning |
| `stale-allow` | allowlist entries that no longer match | the allowlist to the findings | — | warning |

Code blocks only take part in `dup`.

## Commands

| Command | Does |
| --- | --- |
| `pudu [PATH]` | Same as `pudu check [PATH]` (default: current directory) |
| `pudu check [PATH]` | Run the checks |
| `pudu scope [PATH]` | Print units, their owned skills and orphans |
| `pudu init [PATH] [--force]` | Write the default `pudu.toml` |
| `pudu allow <ID> --reason TEXT [--path PATH]` | Accept a semantic finding by adding it to the allowlist |

`check` options:

| Option | Effect |
| --- | --- |
| `--config FILE` | Use this config instead of `PATH/pudu.toml` |
| `--format text\|json` | Text for people (default), one JSON object for tools |
| `--no-embed` | Skip the embedding checks |
| `--deny-warnings` | Fail on warnings too |
| `--color auto\|always\|never` | Color text output; `auto` colors a terminal unless `NO_COLOR` is set |

## Output

- Text findings that share a severity, rule and first location are grouped under
  one header with their matches indented. A single finding keeps the
  `left ↔ right` line.
- JSON output is flat, one entry per finding, and never colored.

| Exit code | Meaning |
| --- | --- |
| `0` | clean |
| `1` | errors, or warnings with `--deny-warnings` |
| `2` | usage or runtime error |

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

Each finding prints an `id`. When a semantic match (`skill-skill`,
`agents-skill`) is intended, accept it with `pudu allow <ID> --reason TEXT`; an
entry that stops matching is reported as `stale-allow`. Errors can't be allowed;
fix them.

## Development

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --all --check
```
