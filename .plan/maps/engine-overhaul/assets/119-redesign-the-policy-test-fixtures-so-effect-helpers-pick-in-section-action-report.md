# Ticket 119 decision report

## Decisions
1. Question: how do the effect helpers pick in `Section::Action` when the caster's baseline `zap` and `scorch` sit in `actions`?
   - Options: (a) push the effect into `actions` and call `choose` (baseline wins the pick); (b) replace `actions` with the effect (13 of 18 debuffs tests fail, since buff and mark values read the caster's best Action); (c) push into `actions` and call `Ctx::plan_for` directly (3 tests overflow at `threat.rs:29`, because the caster's own control Action recurses through `ranked_opponents_keeping` -> `threat`); (d) build the ability standalone and call `Ctx::plan_for` with `Section::Action`, leaving `block.actions` as the baseline only.
   - Choice: (d), one shared `effect_plan` in `tactics/tests.rs`, filtered to `score > 0`. Main thread.
   - Result: 200 tactics tests and 1161 bench-core lib tests pass.
2. Keep `choose` or bypass it? `choose` cannot return the effect while a stronger baseline sits beside it. The helper bypasses `choose` gating (`can_act`, `held_back`, `ability_ready`, `pick_best` limits); these tests check effect valuation, and Action selection is tested elsewhere.
3. Policy bug found, not fixed: threat nesting is unbounded on the `ranked_opponents_keeping` -> `threat` path when a combatant's own Action holds a control effect (repeat damage, save count). Surfaced as a ticket.

## Audit
Round 1: claude 6 (blocking: helper skips `choose`), gemini 8 (minor: same gap). Fix: helper keeps `can_act`, `no_actions`, `held_back` and empty-effects guards; rebutted that selection is under test here. Round 2: claude 7 (minor: long comment). Round 3: claude 8 APPROVE, gemini 8 APPROVE (its minor fixed after). gpt out of quota. Declined: `score > 0` only approximates `pick_best` (its other bars cannot apply to one standalone ability).
