# Report: death saves are unreachable through step_events (ticket 112)

## Decisions

1. **Delete the dead path, or make it reachable?** Options: delete `roll_death_saves` and its four direct tests; or let a dying creature roll at its own turn. Chose reachable (main thread). Reason: ADR 0010 says PCs at 0 HP roll death saves, so deleting would contradict the ADR. Audit: claude approve round 2.
2. **How to keep old outcomes?** Options: change behaviour for everyone; or a rules vintage. Chose new `RulesVintage::DeathSaveTurns` (key `death_save_turns`, ADR 0035), so live saves keep the old skip. Made by the main thread. Fight outcomes move, so `RULES_EPOCH` 1 to 2 (ADR 0033).
3. **Turn flow.** `start_next_turn` stops the walk at a dying Unconscious creature, rolls the save, forfeits the turn unless the creature woke (natural 20). Older vintages keep the old call and skip. Round-1 fixes (council): restored deleted asserts, gated the block on `stopped` and the vintage, kept the old `roll_death_saves` call for old vintages, restored the `FlatSaveBonuses` gate.
4. **Rebutted (gemini round 1 #3):** the felled path skips a downed creature that a start hook damaged. Failures are already counted there.
5. **Four direct tests** now go through `step_events` via helpers `death_save_turn` and `death_save_alone`. Two new tests in `dying_and_movement.rs`, plus the natural-20 wake-up test `a_natural_20_death_save_wakes_the_creature_and_it_takes_its_turn` (gemini round-1 minor, added instead of surfaced, per the master).
6. Pinned string in `batch/summons.rs`; `spell_lift.rs` and `cli.rs` swing tests use 3 fights, since one fight no longer shows a swing. Docs: CHANGELOG, CONTEXT.md, ADR 0035 line.
7. **Regen: not done (master's decision).** Nothing under `data/baseline/` changed. The master asks the user at the batch merge gate. The "0 stale" done-when item stays unticked.

## Tests

Workspace run: all pass except these five, red only because committed tables are stale after `RULES_EPOCH` 2 (not weakened, not ignored):
- bench-core `baseline::tests::the_committed_curve_is_stamped_from_current_inputs`
- bench cli `baseline_check_fails_only_on_a_stale_row_and_a_fixture_selector_regenerates_just_that_row`
- bench cli `spells_selector_merges_one_spell_into_the_committed_table_and_dry_run_runs_nothing`
- bench verify `a_doctored_panel_member_fails_verify_and_is_named`
- bench-core spell_row_fingerprints `a_panel_regen_that_picks_the_same_members_stales_no_lift_row`

Stale after the bump: 6820 curve rows, 532 spell rows, 9 panel levels (all). Full regen about 46 min.

## Audit

Round 1: DISAPPROVE (claude 6, gemini 4), all fixed or rebutted. Round 2: claude APPROVE 8; gemini stalled 10 minutes and was cancelled, so the claude seat alone closed the gate. Two minors from one seat, declined: (a) swing tests depend on a fight count of 3, which is needed so a swing exists; (b) no test for a dying creature mid-order with a start hook, covered by the felled-path logic and a rebutted round-1 point.
