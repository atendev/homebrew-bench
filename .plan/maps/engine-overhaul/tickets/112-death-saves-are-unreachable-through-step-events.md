---
id: 112
title: "Engine: death saves are unreachable through step_events"
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

`start_next_turn` skips every Unconscious creature before `roll_death_saves` runs, and `roll_death_saves` returns at once unless the creature is Unconscious. So no real turn rolls a death save: a retarget attempt through `start_turn_of` found no `death_save` event. Decide and fix: is the skip right and the death-save path dead code to delete, or should a dying creature roll its death save at the start of its turn? Either way, the four direct `roll_death_saves` tests must then go through `step_events` or leave with the dead code.

## Done when

- [ ] The decision is recorded with the reason, and the path is either reachable through `engine::step_events` or removed.
- [ ] If fight outcomes move, `RULES_EPOCH` is bumped in `bench-core/src/row_fingerprint.rs` (ADR 0033) and a rules vintage step is added (ADR 0035), and only the affected rows are regenerated through `scripts/regen.sh` with the user's say-so, never `--full` without it.
- [ ] The four direct `roll_death_saves` tests go through `step_events`, or are deleted with the dead path.
- [ ] Tests pass, and `bench baseline status` shows 0 stale after.

## Notes

- Source: surfaced by [Engine tests: retarget the remaining private calls](110-engine-tests-retarget-the-remaining-private-calls.md). Report: `assets/110-engine-tests-retarget-the-remaining-private-calls-report.md`.
- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.

## Resolution

## Handoff

Branch `t3/death-saves-unreachable-step-events`. Audit round 1 done (claude 6, gemini 4); round 2 is next (cap 5, two seats claude+gemini, 112.diff in scratchpad is stale: redo with `git diff e7c47e11`).

Decision: make death saves reachable. ADR 0010 says PCs roll them. New `RulesVintage::DeathSaveTurns` (rules_vintage.rs, key `death_save_turns`, live-saves keep old skip); `RULES_EPOCH` 1 to 2. `start_next_turn` (engine/turn.rs ~217 and ~279) stops the walk at a dying Unconscious creature, rolls the save, and forfeits the turn unless it woke (nat 20); older vintages keep the old call. Docs done: CHANGELOG, CONTEXT.md, ADR 0035 line.

Done: code, 4 tests via `death_save_turn` / `death_save_alone` helpers in engine/tests.rs, 2 new tests in dying_and_movement.rs, batch/summons.rs pinned string, spell_lift.rs and cli.rs swing tests use 3 fights. Round-1 fixes: restored deleted asserts in `named_reactor_attacks_before_the_move...`; gated the new block on `stopped` and vintage, kept old `roll_death_saves` call for old vintages, restored the FlatSaveBonuses gate.
Rebutted: gemini #3 (felled path skips a downed creature that a start hook damaged; failures already counted).
Gemini minor #4: the nat-20 wake path is untested; consider adding a test.

Left: commit uncommitted fixes (wip commit pushed with this handoff), audit round 2+, decision report to `assets/112-...-report.md`, Timing close (`wf-time.py close --slug engine-overhaul --ticket 112`), resolution, delete this section, push, report.
Stale after the epoch bump: 6820 curve rows + 532 spell rows + 9 panel levels (all). Tests red until regen: bench-core `the_committed_curve_is_stamped_from_current_inputs`; bench cli `baseline_check_fails_only_on_a_stale_row...`, `spells_selector_merges_one_spell...`; bench verify `a_doctored_panel_member_fails_verify_and_is_named`; bench-core spell_row_fingerprints `a_panel_regen_that_picks_the_same_members_stales_no_lift_row`. Full regen about 46 min; return QUESTIONS to the master for the user's say-so, do not regenerate.
