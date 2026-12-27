# 051 decision report

| Question | Options | Choice | Who |
|---|---|---|---|
| Module name for the override arm | `override.rs` (reserved word), `overrides.rs` | `overrides.rs`, holding `apply_override` | implementer |
| Where `band_word` and `remaining_speed` live | move with `start`, stay in root | stay in root: `roster.rs` and `apply` use them | implementer |
| Where `digest_of` and `roll_expression` live | move, or stay | stay in root, which ends at 324 lines | implementer |
| Visibility of moved items | widen to `pub`, `pub(super)` | `pub(super)`; `Held` fields, `fold`, `Folded`, `stored_request`, `write_entry` | implementer |
| Test imports | re-export from root, import in `tests.rs` | import in `tests.rs` (`fold`, `stored_request`, `event_line`, `OpportunityAttack`, `encounter`) | implementer |
| `push_events` signature | free function, method on `Applied` | method `push_events(&mut self, &EncounterState, impl IntoIterator<EngineEvent>)`; two call sites bind the events to a local first to satisfy the borrow checker | implementer |
| Test for `push_events` | none, test first | test first (tdd), in `live/tests/replay.rs` | implementer |
| `step` to `step_events` proof | replay tests only, plus a same-tree journey | both | implementer, then council |

Moves are four commits (start, history, overrides, prompt). The logic change is a fifth.

Evidence:
- `cargo test --profile fast -p bench-core -p bench`: all pass (1061 lib tests).
- Live journey checks (start, attack, undo, end-turn, replay, log, end) pass.
- Same-tree comparison: a binary with `engine::step(..).events` and one with `step_events`, run in the same directory. Log text, every state hash and replay `matches` are identical.

Audit: single-mode claude seat (haiku). Round 1 DISAPPROVE 7: the first journey comparison used a stale binary. Fixed by the same-tree comparison. Round 2 APPROVE 8.

Declined: `live.rs` is 324 lines against "about 300". The remainder is the public types, `Applied`, `apply` and `roll_expression`.

Skipped: the deslop pass found nothing to remove (the moves are verbatim and the logic diff is 30 lines). `scripts/slow-tests.sh` skipped: the new test is a unit test with no fight.
