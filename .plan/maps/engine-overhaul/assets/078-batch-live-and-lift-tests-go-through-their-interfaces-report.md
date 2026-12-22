# 078 Batch, live and lift tests go through their interfaces: decision report

Three commits, one module each: batch, live, lift. Tests only; no production code and no `testing.rs` change (the local helpers stay in each test module). Lib tests: 1149 before and after (1147 pass, 2 ignored). `cargo test --workspace` passes. `scripts/slow-tests.sh` lists no test over 10 s, so no new slow entry.

## Decisions

| # | Question | Choice | By |
|---|---|---|---|
| 1 | Batch: keep the `Log::new` plus `take_turn` tests? | Keep as the ticket's constructed-state exception. Six copies of the pattern collapse into `turn_log`, `end_turn_log` and `tally` in `batch/tests.rs`, the only `Log::new` sites. | implementer |
| 2 | Batch: retarget `tally_casts` tests to `run_fights`? | No. The tests feed a hand-built event stream, including reworded lines, which a real fight cannot produce. Exception, one helper. | implementer |
| 3 | Batch: `execute` of a hand-built plan (`turns.rs`) and `decided` on a built state (`summons.rs`)? | Keep. One-turn constructed state, the cheap stand-in for a long simulation. `decided` on a state with only summons left has no cheap real-fight route. | implementer |
| 4 | Live: `fold` and `apply` in refold and pre-delayed/pre-SRD tests | `fold` replaced by `execute` of each recorded command on the snapshot (`.bare()`), comparing outcome lines or hit points and end states. The pure hash checks in the both-source-units test were already covered by the `replay(&state).matches` it asserts (replay compares every per-step hash and the final `game_hash`), so the duplicate `fold` lines were dropped. | implementer |
| 5 | Live: `event_line` and `push_events` tests | Replaced by two tests that give both sides a real `temp_hp` ability, run it through `execute`, and read the outcome lines and `render_public`. The `push_events` unit test became an outcome test (event paired with its line). Count is unchanged. | implementer |
| 6 | Lift: `member_fights` tests | Four tests now call `run` with every other level skipped (`headline_at`) and read the headline row (casts, damage and healing per cast, pre-cast label, control rates). Loses two direct checks: control fights cast 0 times (a row cannot show it) and the index/seed pairing of control and spell fights. Both are internal to `member_fights`. A row still shows the control rates match across spells. | implementer |
| 7 | Lift: `measured_row` tests | Keep. They are pooling arithmetic over hand-built `FightRecord`s with exact win and cast counts. Exception. | implementer |

## Spot checks
Breaking the public temp-HP line in `lines.rs` failed the new live test. Zeroing `damage_per_cast` failed the zone and shatter lift tests (and the `measured_row` ones). Both reverted.

## Audit
Round 1 (two seats, claude and gemini; gpt skipped, Copilot credits 17): see the ticket resolution for the verdict and declined problems.
