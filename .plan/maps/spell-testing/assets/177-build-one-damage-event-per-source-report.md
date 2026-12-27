# 177 Build one damage event per source: decision report

## Outcome

`deal_damage_list` sums one `damage` or `repeat_damage` list on one target and applies it once, from the new `DamageEvents` rules vintage on. The concentration DC stops at 30 in the engine (same vintage) and in the planner (policy v19). `RULES_EPOCH` is 4. Council APPROVE in round 2, single mode, Claude seat 8.

## Decisions

| Question | Options | Choice | Who |
| --- | --- | --- | --- |
| Where to sum | In `deal_damage_list`; in each caller | In `deal_damage_list`, the one path for save and repeat damage | Ticket 174 |
| Old vintage | Separate old loop; one loop that applies per entry or adds to a total | One loop, so the old roll order with its interleaved concentration saves is unchanged | Implementer |
| Negative entry (negative modifier) | Let it subtract; floor each at 0 | Floor each at 0, as `apply_damage` did per entry | Implementer |
| Player-dice mark for the summed event | Per entry; once after all rolls | Once after all rolls, so it covers every die in the event | Implementer |
| Total of 0 | Skip the call; call `apply_damage` with 0 | Call it; 0 damage already does nothing, and a test pins it | Implementer |
| Shared DC function | Vintage flag argument; plain clamp with the gate at the engine | `concentration_dc(damage)` clamps 10 to 30; the engine keeps the old formula before the vintage | Implementer |
| Is the planner's cap gated by vintage | Gated; always capped | Always capped: 174 puts the planner's cap under `POLICY_VERSION` | Ticket 174 |
| Policy version | v19, shared with ticket 175 | v19; the master resolves the merge | Master |
| Feature epoch for the summing | Feature epoch; `RULES_EPOCH` | `RULES_EPOCH`, as 174 decided | Ticket 174 |

## Audit

- Round 1: APPROVE 8. Two minor problems (no test for a total of 0; the filtered-entry test kept only one entry). Both fixed.
- Round 2: APPROVE 8. One minor problem declined: the round 2 hunks were test-only, so the seat could not re-check the DC cap; round 1 judged it on the full diff.

## Tests

1310 passed and 4 failed in the workspace run before the last test commit, which added one passing test. The 4 fail only because `data/baseline` is stale; all pass with `RULES_EPOCH` 3 and policy v18 put back:

- `baseline::tests::the_committed_curve_is_stamped_from_current_inputs`
- `a_panel_regen_that_picks_the_same_members_stales_no_lift_row`
- `baseline_check_fails_only_on_a_stale_row_and_a_fixture_selector_regenerates_just_that_row`
- `spells_selector_merges_one_spell_into_the_committed_table_and_dry_run_runs_nothing`

`scripts/slow-tests.sh` listed no test over 10 s (marked incomplete because of the stale failures). No baseline table was regenerated and the crate version is unchanged.

## Notes

- Gates skipped under the runner: requirements confirmation, commit question (child of wayfinder-master).
- I first ran `slow-tests.sh` inside `flock` on the heavy-job lock. The script takes the same lock, so it deadlocked and held the lock about 20 minutes, which also stalled other builds. Stopped and rerun without the outer lock.
