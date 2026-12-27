# Multi-target heal and revive plans: decision report

## Decisions

1. **Should Fill heal and revive plans follow the heal and revive rules?** Options: yes, or keep the exemption. Chosen: yes (main thread). ADR 0012 states the heal rule with no cap exception, and the exemption came from a string match that never saw the `fill_note` prefix.
2. **How?** Remove `PlanKind::Fill` and mark plans `Heal` or `Revive` (implementer). No other code read the variant.
3. **Which epoch?** `RULES_EPOCH` 3 (main thread, confirmed by the master). The brief said 2, but 2 was already committed. A new feature epoch (ADR 0036) was possible, since only a capped heal spell can reach this code. Rejected: it needs a new detection rule that must also handle an ability mixing a heal with a different capped spell, and it would spare only curve levels 1 to 4 of the one approved rebuild. ADR 0036 says doubt bumps core.
4. **Policy version or vintage?** Neither. The policy version stays 18, following the ticket. No ADR 0035 step, because only batch fights call the policy.

## Behavior change

Before, a Fill heal counted toward `best_offense`, so it barred a single-target heal of equal or lower score. Instrumented runs of `aboleth` and `adult-black-dragon` (1 fight) logged 425 decisions where the winner differs, all from `mass-healing-word` to `healing-word` at the same score with one hurt ally. A multi-target heal now also has to outscore the best attack or control plan.

## Rows expected to move

Every row is stale from the epoch bump. A 1-fight before and after pass (seeds unchanged) gave:

- Curve: 96 of 6840 cells differ, at levels 5 to 18, where the standard healer has Mass Healing Word.
- Spell lift (117 spells, committed panel): 0 differ at 1 fight.
- Spell panel: not compared.

At full fight counts more cells should move, since each cell then has more chances to reach the choice.

## Tests

`cargo test --no-fail-fast`: 1280 pass, 4 fail only on stale committed tables (all four passed with the epoch set back to 2):

- `baseline::tests::the_committed_curve_is_stamped_from_current_inputs`
- `baseline_check_fails_only_on_a_stale_row_and_a_fixture_selector_regenerates_just_that_row`
- `spells_selector_merges_one_spell_into_the_committed_table_and_dry_run_runs_nothing`
- `a_panel_regen_that_picks_the_same_members_stales_no_lift_row`

## Audit

Council APPROVE at round 4: claude 8, gemini 9. The gpt seat was skipped (17 Copilot credits left, 20 needed).

- Fixed: the first attack-versus-heal test did not tell old code from new (gemini). Replaced by a tie test that fails on the old code. The reason for the choice is now in the ticket. Added a kind assertion to the living-ally fill test (gemini).
- Rebutted: the measurement figures belong in this report, not the changelog (claude).
- Declined, minor: an ADR citation claude could not check in the diff (the code comment cites none); the tie test relies on stat-block order, which is `pick_best`'s documented rule; the movement figures come from 1-fight runs without the panel, as stated above.
