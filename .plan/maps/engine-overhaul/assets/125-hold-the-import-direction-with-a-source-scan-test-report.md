# Hold the import direction: decision report

Verdict: APPROVE after 4 council rounds (two seats, GPT out of quota). claude 8, gemini 9.

## What changed

- `StartSpec` and `Entrant` moved from `live` to `encounter`. `live` re-exports both, so `bench` needed no change for them.
- `encounter::{setup, build, prepare, Template::start}` return `EngineError`, not `LiveError`. `LiveError` converts from it one to one.
- `Party` moved from `batch` to `party`. `batch` re-exports it. The party loaders return `EngineError`, and `BatchError` converts from it. Three `bench` call sites in `batch_cmd.rs` and one in `reference_cmd.rs` convert with `.into()`, plus `party show`.
- `encounter` calls `engine::lasts`, which `pre_cast` only re-exported.
- New test: `bench-core/tests/import_direction.rs`.

## Decisions

| # | Question | Options | Choice | Who |
|---|---|---|---|---|
| 1 | Where do `StartSpec` and `Entrant` live? | `encounter`; a new module | `encounter`, beside `setup` and `Template` | main thread |
| 2 | Which error does encounter building return? | move `LiveError` down; a new type; `EngineError` | `EngineError`: same variants, same messages | main thread |
| 3 | Which error do the party loaders return? | a new `PartyError`; `EngineError` | `EngineError` | main thread |
| 4 | What does the test list? | module-to-module edges; layer edges with a layer per module | Layers. A new module fails until it gets one | main thread |
| 5 | Are test-only imports checked? | yes; no | No. Test files and `#[cfg(test)]` items are exempt, as engine and batch tests reach upward on purpose | main thread |
| 6 | How is the `engine::pre_cast` edge named? | layer rule alone; an explicit rule | Only `pre_cast.rs` may import it from above the rules, grouped and glob forms included | main thread; glob form from the claude seat |
| 7 | Lib test or integration test? | a module in `lib.rs`; `bench-core/tests/` | `bench-core/tests/` | main thread |

Audit findings fixed: a one-line `#[cfg(test)]` item could swallow shipped code, `mod.rs` depth was off by one, grouped and glob imports of `engine::pre_cast` were missed (all gemini or claude), and the first `mod.rs` test case did not exercise its fix (gemini).

## Declined minor problems

- `//` inside a string literal cuts the line: needs an upward import on the same line after it.
- Block comments are not stripped: can only over-report.
- `lib.rs` and `testing.rs` are not scanned: one holds module declarations, the other is test-gated.
- `super::*` in an inline `mod` of a top-level file would be flagged: none exists, and it fails loudly.
- A directory whose name ends in `tests` is skipped: none exists besides the test folders.

## Evidence

- Before the source change the test listed `batch/fight.rs`, `encounter.rs` (to `live` and to `pre_cast`), `live.rs` to `pre_cast` and `party.rs`. `batch.rs`'s import was test-only, and it moved too.
- `cargo test --workspace`: 1279 passed, 0 failed.
- `bench baseline status`: 0 stale. `bench baseline verify --sample 12 --seed 125`: 36 rows, 16220 fights, all equal. No regen.

## Skipped gates

The runner's commit question and CI steps were skipped on the master's instructions. No PR.
