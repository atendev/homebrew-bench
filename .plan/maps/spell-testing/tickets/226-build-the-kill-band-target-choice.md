---
id: 226
title: Build the kill band target choice
type: task
mode: AFK
blocked_by: []
claimed_by: wfm-spell-testing-master-1798449536
claimed_at: 2026-12-28T10:47:52Z
---

## Question

Build the rule that ticket [166](166-strike-plans-prefer-a-band-kill-over-a-higher-threat.md) decided, as written under its "Follow-up work": the change to `strike_plan`, the tests, the `kill_bands` feature epoch and the two ADR updates. Do not reopen the rule.

Skip the regen here: ticket 223 covers it.

## Notes

- Skills: `tdd`, `code-review`.

## Answer

Built the rule from ticket 166 in `strike_plan` (now `strike_plan`, `approach` and `strike_on`), with its tests in `tactics/tests/kill_bands.rs`, the `kill_bands` feature at epoch 1, and ADR 0012 and 0036. No regen: ticket 223 covers it. A warded target is never a band kill, and only a `dies` or `drop_to_zero` directly in a band makes it a kill band.

Four tests read committed rows and fail until 223: `baseline_check_fails_only_on_a_stale_row_and_a_fixture_selector_regenerates_just_that_row` and `spells_selector_merges_one_spell_into_the_committed_table_and_dry_run_runs_nothing` (`bench/tests/cli.rs`), `baseline::tests::the_committed_curve_is_stamped_from_current_inputs` (`bench-core` lib) and `a_panel_regen_that_picks_the_same_members_stales_no_lift_row` (`spell_row_fingerprints`).
