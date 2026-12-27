# 091 decision report: shrink or tier the slow spell_baseline and row_fingerprint tests

## Measurements (debug `test` profile, `nice -n 19`, under the heavy-job lock, 4 test threads)

| Run | Lib time | Load (`uptime`) |
|---|---|---|
| Before (1061 tests) | 50.2 s (52.1 s on a first run) | about 0.5 at start, rising to 5.8 during the run |
| After (1059 pass, 2 ignored) | 43.0 s | about 6 to 7 (other worktrees ran heavy jobs without the lock) |
| Slow tier, `-- --ignored row_fingerprint` | 14.3 s (2 tests) | about 5 |

The after run was on a busier machine than the before run, so the real gain is larger than 7 s. The ticket's 20 s figure was ticket 088's estimate; it is not reachable from these two files. What is left is mostly `spell_lift::tests` (9.8 s, 5 s), `tactics::tests::fills` (5.8 s) and `baseline::tests`, which other tickets own.

## Decisions

1. **spell_baseline: share a built fixture.** Options: ignore the heaviest, or build once. Chosen (main thread): build once. The six tests rebuilt the cut and stamped panel each, and five of them re-ran the same `sleep` or `sleep` plus `magic-missile` generate. Now `OnceLock` statics hold the party, the cut panel, one `sleep` table and one `sleep`+`magic-missile` run. Tests that mutate clone first. Each test keeps its asserts; the "run alone equals a full run" check compares the shared `sleep` table against the shared two-spell run.
2. **row_fingerprint: tier the two heaviest.** Options: share more, shrink the spell lists, or `#[ignore]`. The base world is already shared; the cost is each full fingerprint pass (about 2.5 s in debug) and every test needs its own edited world, so sharing saves nothing. Shrinking the four real spells would weaken what the test proves. Chosen (main thread): `#[ignore = "..."]` on `a_spell_edit_changes_its_lift_rows_and_the_cells_whose_closure_holds_it` (10.5 s) and `editing_a_real_spell_changes_exactly_the_rows_that_can_cast_it` (12.1 s), a reason on each. The other row_fingerprint tests (each under 8 s) stay in the fast tier.
3. **How the slow tier runs them.** `cargo test -p bench-core --lib -- --ignored row_fingerprint` (14 s, both pass). Added to the verify skill's tier table and ignore note.
4. **Tests not chosen.** `each_input_knob_moves_a_fingerprint_it_belongs_to` (7 s), `adding_a_spell_a_fixture_already_casts_stales_that_fixture` (5 s) and the rest stay in the fast tier: ignoring them would drop coverage for 5 to 7 s each.

## Audit

Single-mode Claude seat (gemini and gpt skipped, out of quota). Round 1: APPROVE, 8/10, no blocking problems. Declined minor: `let (panel, party) = (panel(), party());` shadows the helpers (compiles; same shape as before the change). Noted: CI or a verify run must include the slow tier, or the two ignored tests go unchecked.

## Not done

`scripts/slow-tests.sh` was not run end to end; the per-test report-time output of the lib run above was used instead (no test in the touched files is now over 10 s in the fast tier except `a_regen_of_one_changed_spell_reads_every_control_from_the_stored_rows`, 12.5 s, which waits on the shared generate's first build; its own work is small). The cli binary is untouched.
