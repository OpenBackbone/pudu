---
name: pudu
description: Find and remove rules written twice across AGENTS.md files and skills with the pudu CLI. Use when asked to deduplicate, clean up or audit agent instructions, before adding a rule to an AGENTS.md or skill, when pudu is mentioned, or after moving a rule between an AGENTS.md and a skill.
---

## Run

- Run `pudu check` from the root that holds every AGENTS.md and skill,
  nested repos included. A checkout or worktree of one repo misses
  cross-repo findings and reports wrong counts.
- Pull every nested repo first. Stale checkouts report findings that are
  already fixed upstream.
- `pudu scope` shows which AGENTS.md owns which skill. `--format json` gives
  one entry per finding for parsing.
- Not installed: `cargo install --git https://github.com/OpenBackbone/pudu`.

## Before adding a rule

- Run `pudu check --query "<rule>"` from the same root as `pudu check`. Each
  match is a block that already states the rule.
- On a match, edit that block at its owner (table below) instead of adding a
  copy. No match means the rule is new.
- Don't pass `--no-embed`: it misses reworded rules.

## Fix by ownership

Give each rule one owner and delete every other copy.

| Rule | Owner |
| --- | --- |
| Applies to every task in a unit | that unit's AGENTS.md, the narrowest one that covers it |
| Belongs to one procedure | that procedure's skill |
| Repeated in two skills | the skill whose procedure it is |
| `repeated-sentence`, `near-duplicate`, `repeated-in-file` | the owner above: the narrowest `AGENTS.md` if it applies to every task, the procedure's skill if it belongs to one procedure |

- Don't reword a copy to get its score under the threshold. The duplicate is
  still there.
- `names-own-skill`: delete the skill reference from AGENTS.md. Agents find
  skills by their description.
- `repeated-sentence`, `near-duplicate` and `repeated-in-file`: keep one copy
  at the owner and delete or merge the repeated sentence or block. Don't
  reword it.
- Before deleting a copy, check that the owner still has the rule after all
  the edits.
- Accept a semantic match (`repeated-in-skills`, `agents-restates-skill`,
  `repeated-in-file`) with `pudu allow <ID> --reason` only when the user
  agrees the two blocks serve different purposes. Fix `repeated-sentence` and
  `near-duplicate` directly.
- Moving rules changes agent behaviour. Propose a table (finding → owner →
  action) and wait for approval before editing.

## Verify

With all changes applied, run `pudu check --deny-warnings` from the same root
and report the before → after counts.
