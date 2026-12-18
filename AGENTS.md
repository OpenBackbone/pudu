# Agent instructions for pudu

## Layout

- One crate. `src/main.rs` only parses arguments and calls `pudu::cli`; all logic
  lives in the library modules.
- Constants: `src/constant.rs` (public module). Test-only values:
  `tests/it/common/constant.rs`.
- Tests: one binary, `tests/it/main.rs`, with one file per module under `tests/it/`.
  `src/` holds no `#[cfg(test)]`; CI's `layout` job enforces it.
- Embedding is behind the `Embed` trait; tests pass a fake from `tests/it/common/`
  and never download the model.

## Test data

- `tests/data/check/`: one fixture tree per check behaviour.
- `tests/data/tree/`: the sample tree behind the README's example output. Change
  the README output when you change the tree.
- Fixtures are synthetic: no real hosts, names or paths.
