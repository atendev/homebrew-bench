# 222: count breath weapons in the concentration estimate

## What changed

- `area_save_rolls` (`tactics/read.rs`) is the shared helper. `concentration_keep` (`tactics/threat.rs`) and `events_from` (`tactics/hold.rs`) use it.
- The helper also reads the two-size texts ("60-foot-long, 5-foot-wide Line", "10-foot-radius, 40-foot-high Cylinder") that `prose_area` misses: 22 Line breaths and the storm giant's lightning. Found by the council (blocking), fixed, with a blue dragon test.
- `events_from` does change behavior, confirmed by a test that failed before the fix: an ally's ready prose breath now counts one damage event on a target that is not focused, so it lowers the hold chance of conditions that damage can end.
- `POLICY_VERSION` 21 to 22. No rules vintage step, no `RULES_EPOCH` bump.
- ADR 0012's keep paragraph names the helper and the two known biases.

## Control win rates

Control party (standard party without the caster's highest spell level) against each committed panel member, 500 fights per member, same seeds before and after. Measured with a temporary test, not committed. "Changed" counts fights whose win or loss flipped. Level 17 has five members.

| Party level | Fights | Before | After | Change, points (95% paired interval) | Changed |
|---|---|---|---|---|---|
| 1 | 3000 | 59.03% | 59.03% | +0.00 | 0 |
| 3 | 3000 | 55.00% | 55.00% | +0.00 | 0 |
| 5 | 3000 | 55.77% | 55.77% | +0.00 | 0 |
| 7 | 3000 | 59.57% | 59.57% | +0.00 | 0 |
| 9 | 3000 | 65.50% | 66.63% | +1.13 (+0.37 to +1.89) | 136 |
| 11 | 3000 | 59.57% | 61.40% | +1.83 (+0.83 to +2.84) | 239 |
| 13 | 3000 | 64.97% | 68.13% | +3.17 (+2.03 to +4.30) | 303 |
| 15 | 3000 | 59.87% | 57.47% | -2.40 (-3.55 to -1.25) | 310 |
| 17 | 2500 | 62.48% | 67.64% | +5.16 (+3.87 to +6.45) | 277 |

**Level 15 dropped and its interval excludes 0, so the ticket's stop rule applies.**

The one attempt at an explanation: the drop is one opponent, the ancient blue dragon (71 fewer wins of 500; ancient brass dragon 6 fewer, sphinx of lore 5 more, the other three unchanged). In the one flipped fight traced, the first different choice is the caster's opening action: before, Haste on the striker; after, Finger of Death at the dragon. The likely reason is that the dragon's Line breath now counts, so the planner expects Haste's concentration to break, and Haste was worth more than that estimate says. Only that one fight was read.

With the helper limited to what `prose_area` reads (Line breaths still 0), level 15 was +0.17 (-0.03 to +0.36) and no level dropped.

## Storm of Vengeance at a temporary horizon 3

Level 17 row, spell swapped onto the caster, 100 fights per member, with `zone_plan`'s horizon forced to 3 (reverted, not shipped). 66 casts. 62 lost concentration to an attack on the caster: 52 multiattacks and 10 breaths. By monster: 38 stone golem multiattacks, 14 green dragon multiattacks and 10 poison breaths. 4 never lost it.

## Follow-up to open

- The batch attack planner also uses `prose_area`, so it plans a Line breath as a single-target strike. Not changed here.

## Tests that fail until the regen (ticket 223)

All four pass with the version put back to 21, so only the version bump makes them fail. Everything else passes.

- `bench/tests/cli.rs`: `baseline_check_fails_only_on_a_stale_row_and_a_fixture_selector_regenerates_just_that_row`
- `bench/tests/cli.rs`: `spells_selector_merges_one_spell_into_the_committed_table_and_dry_run_runs_nothing`
- `bench-core` lib: `baseline::tests::the_committed_curve_is_stamped_from_current_inputs`
- `bench-core/tests/spell_row_fingerprints.rs`: `a_panel_regen_that_picks_the_same_members_stales_no_lift_row`

`scripts/slow-tests.sh` lists nothing, but calls its run incomplete because of these failures.

## Council

Round 1: claude (claude-opus-5-6) DISAPPROVE 6, gemini (gemini-4-neon) APPROVE 10, gpt skipped (Copilot credits 17 <= 20). Both claude problems fixed. Round 2: claude APPROVE 9, gemini APPROVE 10, no problems. No problems declined. The ticket's `code-review` skill was not run; the council was the one review.

## Level 15 decision

- Question: level 15 drops 2.40 points once Line breaths count. Keep counting them, or count only what `prose_area` reads?
- Options: count Line breaths (recommended); count only cone-style breaths.
- Choice: count Line breaths. Made by the user.
