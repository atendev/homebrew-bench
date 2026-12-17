# 052 batch.rs: tests, HTML report, SRD tables and party loading out

Result: `batch.rs` went from 3,256 lines to 1,515. Five commits on `t3/batch-split-tests-report-srd-party`. No numbers move, no regen.

## Decisions

| # | Question | Options | Choice | By |
|---|---|---|---|---|
| 1 | How to split 66 tests | one `tests.rs`; topic files | `batch/tests.rs` plus ten topic files in `batch/tests/` (fights, haste, assumptions, warnings, turns, summons, zones, legendary, report, lighting) | implementer |
| 2 | Where shared test helpers go | pub(super) in a topic file; into `tests.rs` | `tests.rs` holds `fixture`, `spec`, `level_five_fight`, `fight_with_a_summon`, `summon_owner`, `set_damage_dice`, `failure_rows`. Child modules see them through `use super::*`, so no visibility change | implementer |
| 3 | Test order | keep file order; group by topic | Grouped by topic. Three tests moved next to their helpers: the plan-cap tests and the teleporter test sit in `turns.rs` with `plan_casting`. Names unchanged | implementer |
| 4 | Party loading scope | loaders only; loaders and `parse_levels` | `standard_party`, `load_party_dir`, private `group_party` and `parse_levels` go to `party.rs`; `batch.rs` has `pub use` so the 29 call sites stay. `Party` and `BatchError` stay in the root | implementer |
| 5 | `cr_word` | move beside the SRD tables; leave in baseline | Left in `baseline.rs`. Five other callers use it. `report_html.rs` imports it | implementer |
| 6 | SRD visibility | make tables pub; pub(super) | `srd_facts`, `srd_xp`, `proficiency`, `thousands` are `pub(super)`. `budget_per_character` stays private | implementer |
| 7 | `render_html` split | helper objects; one fn per section pushing into `&mut String` | Nine functions (head, headline, results_by_level, cr_reference, findings, standing_assumptions, reproducibility, method, footer). Every `push_str` line unchanged | implementer |
| 8 | `Log` | move; keep | Kept in the root, as the ticket says. Ticket 053 gives it a home | ticket |

## Evidence

- `bench batch ogre --levels 5 --fights 20 --seed 1`: `report.html` is byte-identical before and after, checked after the move commits and after the split.
- 66 batch test names, topic segment stripped, match the list before the move. Workspace: bench-core lib 1060 pass, no failure.
- Per move commit, removed and added lines match once trimmed. The leftovers are `mod` and `use` lines, `pub(super)` on four fns, and a doc line.
- `deslop`: the diff holds no new logic, so there was nothing to remove.

## Audit

Council in single mode (claude seat, haiku). Round 1: APPROVE, score 9, no problems. gemini and gpt skipped, no quota. Minor problems declined: none.

## Gates skipped

Commit gate answered by the master brief (commit, no question). CI skipped by the master brief; the master runs CI on the merged batch.
