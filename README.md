<p align="center">
  <img src="assets/pudu.png" width="128" height="128" alt="pudu">
</p>

<h1 align="center">pudu</h1>

<p align="center">Finds rules that are written twice across <code>AGENTS.md</code> files and skills.</p>

## Why

Agent instructions grow by copy and paste. The same rule ends up in an
`AGENTS.md` and in a skill, or in two skills, and the copies drift apart until
your agent gets two different answers and picks one. `pudu` finds the repeats
so each rule lives in one place, and your agents follow what you actually
meant.

## Get started

1. Install the pudu skill into your coding agent:

   ```sh
   npx skills add OpenBackbone/pudu
   ```

2. Install the tool, or ask your agent to:

   ```sh
   cargo install --git https://github.com/OpenBackbone/pudu
   ```

3. Ask your agent: *"Run pudu and give each repeated rule one home."*

The first run downloads a small language model (about 130 MB) to spot rules
that say the same thing in different words; `pudu --no-embed` skips it.

## What it reports

Example output (ids shortened):

```text
error  duplicate  .opencode/skills/alpha-skill/SKILL.md:8  (2 matches)  id d310c52c…
    Deploy only through the pipeline workflow.
  AGENTS.md:5
      Deploy only through the pipeline workflow.
  sub/AGENTS.md:3
      Deploy only through the pipeline workflow.
error  names-own-skill  AGENTS.md:3 ↔ .opencode/skills/alpha-skill/SKILL.md:1  id f5ed2310…
    Use the skill alpha-skill to run the pipeline.
    names skill `alpha-skill`

3 errors, 0 warnings (5 files, 8 blocks, 0 embedded)
```

## Learn more

- [Checks](docs/checks.md): what each check finds, exit codes, queries and
  configuration.
- `pudu --help` for commands and options.
- [Otti](https://github.com/OpenBackbone/otti): the infrastructure these agents
  run.

## Development

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --all --check
```
