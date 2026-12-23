# 074 Determinism checks replace golden outcome strings: decision report

Decisions made by the implementer (main thread). Audit: council of two seats (claude, gemini; gpt out of quota), two rounds.

## The helper
- Question: where does the "what moved" helper live, and what shape?
- Options: a macro; a function in `testing.rs`; one per test file.
- Choice: `testing::moved_rows`, `assert_unmoved` and `assert_unmoved_by` in `bench-core/src/testing.rs`. Rows are (label, value) pairs. It names every changed, missing and new row instead of stopping at the first. `assert_unmoved_by` takes the comparison, for rows whose recorded value is a range. Two unit tests cover it (the only test-count change: lib 1155 to 1157).

## Per item
| Item | Choice |
| --- | --- |
| Ogre 16 fights string (`batch/tests/summons.rs`) | Determinism check: run the 16 fights twice, compare per fight through the helper. Test renamed `a_fight_with_no_summon_draws_the_same_dice_every_run`. The pre-summons pin is gone, as the ticket asks. |
| Live replay goldens (`live/tests/saved_states.rs`, `refolds.rs`, `homebrew.rs`) | Helper. Committed-save divergence table, per-step lines of the pre-delayed and pre-clause saves, and final hp/end state rows. The replay checks run after the helper so the helper's report is what a drift shows. |
| `calibration.rs` difficulty bands | Helper with `assert_unmoved_by` (recorded value is the allowed set); one failure now lists every moved fixture/level. |
| `tactics` counter and heal policy-value strings (counters.rs, buffs.rs) | Invariant. `Price::of` reads the terms back from the reason; `check` asserts expected = value × chance + effects and taken exactly when expected beats reserve + use + cost. Tests assert the answer, the reactor and spell, and the specific term (chance, cost, reserve) each scenario is about. |
| `cli.rs` seed 11 goblin first | Invariant added (active turn is the first in initiative order); the goblin check stays with a message because the journey acts as the goblin. Declined: advancing turns (minor, one seat). |
| `batch/tests/fights.rs` countered cast, opportunity attack; `haste.rs`; `turns.rs` teleporter | Kept. Already invariants (counted equals logged; log relations) with a "proves nothing" guard. |
| `spell_lift.rs`, `movable_zone_repick.rs` | Kept. They assert rules on constructed scenarios, not pinned outcomes. |
| Haste statistics, count assertions, shallow tests | Left to ticket 079. |

## Audit
- Round 1: claude 6 (blocking: heal tests lacked an answer check), gemini 7 (blocking: replay asserts ran before the helper). Both fixed; also moved `number_after` to a shared place, widened the formula tolerance, reworded the moved-rows message, converted remaining `× 0.40` substring pins.
- Round 2: claude 8 APPROVE; gemini see report line.
- Declined minor: duplicate keys in `moved_rows` (labels unique by construction); `haste_and_marks.rs` exact reason string; cli turn advance.

## Tests
Lib 1157 pass, 2 ignored (was 1155 + 2 new helper tests). Calibration slow tier, cli, integration pass. No baseline change; no engine change.
