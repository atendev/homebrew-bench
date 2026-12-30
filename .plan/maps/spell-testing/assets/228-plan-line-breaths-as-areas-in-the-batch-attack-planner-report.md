# 228: plan Line breaths as areas in the batch attack planner

## What changed

- `prose_area` (`tactics/read.rs`) reads one size or two before the shape, so the attack planner plans Line breaths and the storm giant's Lightning Storm (Cylinder) as areas.
- `area_save_rolls` now asks `prose_area` alone; its separate text check is gone.
- `POLICY_VERSION` 24 to 25. No rules vintage step (saves replay recorded commands), no `RULES_EPOCH` bump, no regen.
- ADR 0012 updated.
- Control win rates were not measured.

## Decisions

- Question: how should the planner read the two-size texts? Options: teach `prose_area` to read them, so planner and concentration estimate share one reader; add a second planner-only reader. Choice: teach `prose_area`. Made by the agent. Audit: approved.
- Question: include the Cylinder, which the ticket title does not name? Options: include it, as ticket 222's helper does; Lines only. Choice: include it. Made by the agent. Audit: approved.

## Tests that fail until the regen (ticket 223)

All five also fail at HEAD before this change, and with the policy version put back to 24. All other tests pass.

- `bench/tests/cli.rs`: `baseline_check_fails_only_on_a_stale_row_and_a_fixture_selector_regenerates_just_that_row`
- `bench/tests/cli.rs`: `spells_selector_merges_one_spell_into_the_committed_table_and_dry_run_runs_nothing`
- `bench/tests/verify.rs`: `a_doctored_panel_member_fails_verify_and_is_named`
- `bench-core` lib: `baseline::tests::the_committed_curve_is_stamped_from_current_inputs`
- `bench-core/tests/spell_row_fingerprints.rs`: `a_panel_regen_that_picks_the_same_members_stales_no_lift_row`

## Council

Round 1: claude (claude-opus-5-6) APPROVE 9, gemini (gemini-4-neon) APPROVE 10, gpt skipped (Copilot credits 17 <= 20). No problems. The ticket's `code-review` skill was not run; the council was the one review.
