# 227 Open resistance windows for remove saves: decision report

| Question | Choice | Other options | Who |
|---|---|---|---|
| What is held? | The whole `bench remove`, as the same held command `add` and `override` use. It reruns from the start on each answer. | Hold only the save; the old inner `end_turn` prompt let the removal finish first. | implementer |
| Old saves | New `RemoveWindows` rules vintage step. No epoch bump: batch never runs `bench remove`. | No step, and let old replays diverge. | implementer, ADR 0035 |
| PC dice in the turn a remove ends | Asked in ask mode, death saves included, as for any command. | Keep the engine rolling them silently. | implementer, following 224 |

Audit: council round 1, claude (claude-opus-5-6) 9 APPROVE, gemini (gemini-4-neon) 8 APPROVE. gpt skipped (Copilot credits 17).

Gemini's one minor problem, no test for the ask-mode die or for the old turn-end path, was fixed with two tests.

## Proof

- `cargo test --workspace` passed before the two audit tests; `cargo test -p bench-core --lib` passed after (1498 tests).
- The built `bench` binary was driven through add, remove, `respond --take`, replay and undo (18 checks passed).
- Clippy reports warnings only in files this change did not touch.
