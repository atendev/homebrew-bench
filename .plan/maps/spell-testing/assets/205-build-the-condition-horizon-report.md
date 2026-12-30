# 205 Build the condition horizon: decisions

The rule itself was decided in tickets 197 and 204. These are the choices made while building and auditing it.

## Choices

| Question | Options | Choice | Who |
|---|---|---|---|
| Where the rule is written | new ADR, amend 0012 | the "Condition horizon" paragraph of ADR 0012 | ticket |
| A `save_count` of 3 failures (Flesh to Stone) | extend past two rounds, keep two | two rounds, so it never converts inside them | builder |
| The zone's pick of who to include | two rounds, one turn | one turn, like the zone's firings | builder |
| How `save_count` reads round 2 | scale the one-turn value, read round 2 alone | read round 2 alone (`Turns::Second`) | builder, after audit |
| An extra action, a summon's attacks, the slot-free action a repeat is netted against | two rounds, one turn | one turn, because the caller multiplies by rounds | audit |
| A behavior table under a `save_count` | counts per round, counts one turn | one turn | audit |

## Probes

500 fights, win lift.

| Commit | Spell and level | Before | After |
|---|---|---|---|
| 1 kill test | Acid Arrow 3 | +0.020 | +0.020 |
| 1 | Snare 1 | -0.013 | -0.015 |
| 2 attack share | Web 3 | +0.078 | +0.102 |
| 2 | Black Tentacles 7 | +0.033 | +0.036 |
| 2 | Entangle 1 | +0.070 | +0.069 |
| 3 Blinded | Blindness/Deafness 3 | +0.016 | +0.032 |
| 3 | Color Spray 1 | -0.001 | -0.024 (197 predicted -0.005 ±0.018) |
| 4 horizon | Blindness/Deafness 3 | +0.032 | +0.040 |
| 4 | Web 3 | +0.102 | +0.124 |
| 4 | Hypnotic Pattern 5 | +0.065 | +0.047 |
| 4 | Fear 5 | +0.055 | +0.046 |
| 4 | Sleep 1 | +0.141 | +0.150 |
| 4 | Hold Person 3 | +0.013 | +0.016 |
| audit fixes | Blindness/Deafness 3 | +0.040 | +0.042 |
| audit fixes | Web 3 | +0.124 | +0.110 |

Ice Knife, Bane and Blindness/Deafness did not move on commit 1. Snare, Entangle and Black Tentacles moved within 0.001 on commit 4, and Color Spray not at all. Some control win rates moved at levels 3 and 5. The audit-fix rows are the only ones run again after the fixes; the commit 1 to 4 figures were measured before them.

## Test changes

- Old `tests/hold.rs` cases now read one turn (`first_turn`).
- A mark `save_count` case went from 2 successes to 1.
- The countered-cast batch test runs 60 fights, not 20.
- The hopeless panel cell wins 2, not 1.

## Failing until ticket 223

These read committed rows:

- `baseline_check_fails_only_on_a_stale_row_and_a_fixture_selector_regenerates_just_that_row` (failed before this ticket too)
- `spells_selector_merges_one_spell_into_the_committed_table_and_dry_run_runs_nothing` (before too)
- `the_committed_curve_is_stamped_from_current_inputs` (before too)
- `a_panel_regen_that_picks_the_same_members_stales_no_lift_row` (before too)
- `a_doctored_panel_member_fails_verify_and_is_named` (new with this ticket; fights changed)

## Audit

Three council rounds. The GPT seat was skipped: 17 Copilot credits left.

| Round | Claude Opus | Gemini gemini-4-neon |
|---|---|---|
| 1 | disapprove 6 | disapprove 7 |
| 2 | disapprove 7 | approve 9 |
| 3 | approve 8 | approve 10 |

All blocking problems are fixed and checked again.

Declined, minor: under a `save_count`, a condition the target already carries comes off round 2 before the concentration and repeat-save weighing, not after. Round 2 reads slightly high there. The tally walk mixes those states, so there is no single factor to weigh first. It needs both a carried condition and a `save_count`.

Slow tests: none over 10 s when last run on complete code paths; the script stops short while the five tests above fail.
