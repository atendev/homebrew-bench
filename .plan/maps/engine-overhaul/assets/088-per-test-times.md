# 088 per-test times

Debug test profile, 4 test threads, load 3 to 4, nice 19, under the heavy-job lock. `RUSTC_BOOTSTRAP=1 cargo test ... -- -Z unstable-options --report-time` works on stable cargo 1.100.1. Seconds, one run each.

## bench-core lib, top 25 of 1,056 (106.4 s wall, 224 s summed test time; 27 tests above 1 s sum to 198 s)

```
80.739 spell_lift::tests::a_row_computed_with_a_shared_control_equals_the_row_with_its_own
13.460 spell_baseline::tests::only_the_spells_whose_rows_are_stale_run_again
11.792 row_fingerprint::tests::editing_a_real_spell_changes_exactly_the_rows_that_can_cast_it
10.263 row_fingerprint::tests::a_spell_edit_changes_its_lift_rows_and_the_cells_whose_closure_holds_it
8.354 spell_baseline::tests::generate_leaves_out_a_stale_panel_level_and_refuses_an_unknown_spell
7.046 row_fingerprint::tests::each_input_knob_moves_a_fingerprint_it_belongs_to
5.551 tactics::tests::every_capped_srd_spell_the_planners_can_plan_casts_at_each_level_without_a_refusal
5.206 row_fingerprint::tests::adding_a_spell_a_fixture_already_casts_stales_that_fixture
5.195 row_fingerprint::tests::the_rules_epoch_and_the_constants_change_every_fingerprint
5.126 row_fingerprint::tests::editing_a_panel_member_also_changes_the_control_runs_and_lift_rows_at_its_levels
4.653 baseline::tests::a_row_run_alone_equals_the_row_of_a_full_run_at_any_thread_count
4.343 spell_baseline::tests::generate_gives_a_spell_its_rows_without_member_detail_and_a_row_matches_a_direct_run
4.308 baseline::tests::an_edited_fixture_reruns_only_its_rows_and_the_pooled_cells_follow
3.927 spell_baseline::tests::generate_stamps_each_row_and_a_row_goes_stale_only_when_its_inputs_move
3.012 spell_lift::tests::a_run_places_its_measured_rows_flags_a_stale_spell_baseline_and_shows_homebrew_entries
2.697 row_fingerprint::tests::json_key_order_changes_no_fingerprint
2.610 spell_panel::tests::an_edit_reruns_only_the_edited_fixtures_cells
2.524 row_fingerprint::tests::editing_one_fixture_changes_its_curve_and_panel_cells_and_nothing_else
2.497 row_fingerprint::tests::panel_numbers_that_leave_membership_alone_change_nothing
2.384 spell_panel::tests::a_stopped_cell_reads_as_current_and_is_never_a_member
2.229 spell_lift::tests::a_whole_run_returns_one_row_per_plan_and_replays_its_sample
2.123 pre_cast::tests::a_round_duration_ends_at_the_casters_nth_turn_start_wherever_it_sits_in_the_order
1.977 spell_panel::tests::a_hopeless_cell_stops_at_its_first_rejecting_check_with_the_first_fights_of_the_full_run
1.685 spell_panel::tests::generate_fights_groups_only_of_fixtures_too_easy_alone_and_pairs_seeds
1.622 verify::tests::the_canary_replays_a_stopped_cell_and_refuses_one_that_the_rule_would_not_stop_there
```

## bench cli, top 8 of 50 (88.0 s wall)

```
87.983 a_panel_run_with_no_prior_table_builds_every_level
17.479 a_level_selector_reruns_only_that_panel_level
15.837 baseline_check_prints_the_status_report_and_fails_only_on_a_stale_row
12.330 spells_selector_merges_one_spell_into_the_committed_table_and_dry_run_runs_nothing
8.043 baseline_status_reads_the_committed_tables_from_a_folder_when_given_one
3.979 batch_refuses_homebrew_spell_clauses_until_each_is_assumed_and_fingerprints_the_entry
2.724 a_fixture_selector_merges_one_curve_row_into_the_committed_table
2.708 a_selector_names_a_unit_of_its_own_table
```

## Same tests in the fast profile (`cargo test --profile fast`)

lib 12.66 s, cli 42.3 s wall. cli top: a_panel_run_with_no_prior_table_builds_every_level 42.3, a_level_selector_reruns_only_that_panel_level 8.3, spells_selector_merges... 1.9, baseline_check_prints_the_status_report... 1.8.

## History

- Lib at 49840b2 (merge 008, 2026-12-16 10:48): 93.3 s, 1,029 tests; a_row_computed_with_a_shared_control_equals_the_row_with_its_own 76.7 s. Ticket 024 measured the lib at 14.6 s that day (merged 08:40), before 008 merged.
- The test was added by 8526726 (008), alone in its run: 80.8 s with --test-threads 1, load 3 to 6.
- a_panel_run_with_no_prior_table_builds_every_level added by ddff896 (017 selectors, merged af9ac0e 20:31): `baseline panel --fights 1` dry run counts 3,069 single-cell fights over 9 levels, plus group fights.

## After skipping the heavy tests (debug, load 3 to 4)

Skipped: the lib test above (one) and the three cli tests: a_panel_run_with_no_prior_table_builds_every_level, a_level_selector_reruns_only_that_panel_level, baseline_check_prints_the_status_report_and_fails_only_on_a_stale_row. lib 38.3 s (1,055 tests), cli 19.5 s (47 tests).
