---
name: pudu
description: Find and remove rules written twice across AGENTS.md files and skills with the pudu CLI. Use when asked to deduplicate, clean up or audit agent instructions, when pudu is mentioned, or after moving a rule between an AGENTS.md and a skill.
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

## Fix by ownership

Give each rule one owner and delete every other copy.

| Rule | Owner |
| --- | --- |
| Applies to every task in a unit | that unit's AGENTS.md, the narrowest one that covers it |
| Belongs to one procedure | that procedure's skill |
| Repeated in two skills | the skill whose procedure it is |

- Don't reword a copy to get its score under the threshold. The duplicate is
  still there.
- `names-skill`: delete the skill reference from AGENTS.md. Agents find skills
  by their description.
- Before deleting a copy, check that the owner still has the rule after all
  the edits.
- Use `pudu allow <ID> --reason` only when the user agrees the two blocks serve
  different purposes.
- Moving rules changes agent behaviour. Propose a table (finding → owner →
  action) and wait for approval before editing.

## Verify

With all changes applied, run `pudu check --deny-warnings` from the same root
and report the before → after counts.
