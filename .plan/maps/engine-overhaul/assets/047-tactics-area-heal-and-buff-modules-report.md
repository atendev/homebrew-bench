# 047 tactics.rs: area, heal and buff modules: decision report

Branch t3/tactics-area-heal-buff-modules. Pure move; folds in ticket 097.

## Decisions

1. **Which methods go where.** Area: `area_plan`, `zone_repick` to `tactics/area.rs`. Heal: `heal_plan`, `revived_threat`, `heal_amount` to `tactics/heal.rs`. Buff, teleport and mark: `extra_action_source`, `teleport_plan`, `modifier_plan`, `rank_buff_bearers` to `tactics/buff.rs`. Made by the main thread from the ticket's table, re-found by method name because line numbers had shifted.
2. **Overlap with ticket 097.** `bearer_value`, `rider_value`, `modifier_term`, `buff_score`, `extra_action_value` and `mark_per_round` sit in the buff cluster and in 097's list. 097's destination wins: they went to `tactics/value.rs`, not `buff.rs`. Main thread.
3. **Types stay.** `BearerValue`, `Term` and `BuffOutlook` stay in `tactics.rs`. Moving them is outside the listed clusters, and private items in the parent stay visible to every child module. Main thread.
4. **Visibility and re-exports.** Moved methods became `pub(super)`. `zone_repick` stays `pub` and `rank_buff_bearers` stays `pub(crate)`; `tactics.rs` re-exports both (`pub use area::zone_repick`, `pub(crate) use buff::rank_buff_bearers`) so `pre_cast.rs` and other callers are unchanged. Main thread.
5. **Copies untouched.** The score formula and area-by-class copies stay as they are (ticket 049).
6. **Deslop.** Skipped as a no-op: the diff moves code verbatim, so there is nothing new to clean.

## Evidence

- `cargo check --tests`: no warnings.
- `cargo test -p bench-core --lib`: 1,059 passed, 2 ignored. No test touched.
- `git diff --cached --color-moved=zebra`: only moved blocks, `mod`/`use` lines, `impl` headers and `pub(super)`.
- `bench baseline verify --sample 8` (fast build): 24 rows over 10,820 fights, status ok.

## Audit

Single-mode (Claude seat only; gemini and gpt out of quota). Round 1: APPROVE, score 9, no problems. Declined minor problems: 0.
