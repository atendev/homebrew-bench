# 078 Batch, live and lift tests go through their interfaces: decision report

Three commits, one module each: batch, live, lift. Tests only; no production code and no `testing.rs` change (the local helpers stay in each test module). Lib tests: 1149 before and after (1147 pass, 2 ignored). `cargo test --workspace` passes. `scripts/slow-tests.sh` lists no test over 10 s, so no new slow entry.

## Decisions

| # | Question | Choice | By |
|---|---|---|---|
| 1 | Batch: keep the `Log::new` plus `take_turn`/`end_turn` tests? | Keep as the ticket's constructed-state exception. Six copies of the pattern collapse into `turn_log`, `end_turn_log` and `tally` in `batch/tests.rs`, the only `Log::new` sites. | implementer |
| 2 | Batch: retarget `tally_casts` tests to `run_fights`? | No. The tests feed a hand-built event stream, including reworded lines, which a real fight cannot produce. Exception, one helper. | implementer |
| 3 | Batch: `execute` of a hand-built plan (`turns.rs`) and `decided` on a built state (`summons.rs`)? | Keep. One-turn constructed state, the cheap stand-in for a long simulation. `decided` on a state with only summons left has no cheap real-fight route. | implementer |
| 4 | Live: `fold` and `apply` in refold and pre-delayed/pre-SRD tests | `fold` replaced by `execute` of each recorded command on the snapshot (`.bare()`), comparing outcome lines or hit points and end states. The pure hash checks in the both-source-units test were already covered by the `replay(&state).matches` it asserts (replay compares every per-step hash and the final `game_hash`), so the duplicate `fold` lines were dropped. | implementer |
| 5 | Live: `event_line` and `push_events` tests | Replaced by two tests that give both sides a real `temp_hp` ability, run it through `execute`, and read the outcome lines and `render_public`. The `push_events` unit test became an outcome test (event paired with its line). Count is unchanged. | implementer |
| 6 | Lift: `member_fights` tests | Of four tests, two go through `run` (`headline_at`, every other level skipped): the shatter and spirit-guardians credit tests, now reading casts and damage per cast from the headline row. Two stay on `member_fights` as exceptions: the pre-cast-before-initiative test (control fights cast 0 times) and the control-repeat/pairing test ((index, seed) pairing of control and spell fights). A `Row` cannot show either. Council round 2 (gemini) rejected the retarget of those two as losing the checks; restored. | implementer, council |
| 7 | Lift: `measured_row` tests | Keep. They are pooling arithmetic over hand-built `FightRecord`s with exact win and cast counts. Exception. | implementer |

## Spot checks
Breaking the public temp-HP line in `lines.rs` failed the new live test. Zeroing `damage_per_cast` failed the zone and shatter lift tests (and the `measured_row` ones). Both reverted.

## Audit
Council auto (two-seat; gpt skipped, Copilot credits 17). Round 1: claude DISAPPROVE 7 (two blocking, one rebutted, one folded into round 2). Round 2: claude APPROVE 8, gemini DISAPPROVE 6 with two blocking: the retargeted pre-cast and control-pairing lift tests lost checks a `Row` cannot show. Fixed by restoring both on `member_fights` as listed exceptions (decision 6). Round 3: claude APPROVE 8, gemini APPROVE 9. APPROVE.

Declined minor problems (claude, round 3): the shatter test's healing check is now the headline `healing_per_cast == 0` and casts/damage are separate aggregate checks (a headline-row test, accepted); the spot check of `damage_per_cast` was run on the retargeted tests (zeroing it failed the shatter and zone tests).
