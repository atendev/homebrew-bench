# Decision report: Repeat save timing (054)

Run in auto mode as a child of wayfinder-master. The main thread wrote the questions, options and recommendations. A grilling subagent (`sonnet`) decided them in two rounds. A council (claude, gemini and gpt seats) audited the resolution. Skipped gates: the user interview (auto mode), the step 5 commit question (the master's brief says to commit every time), and CI (the repo has no branch CI, and the master runs CI on the merged batch).

## Facts gathered by the main thread

- `start_next_turn` (`bench-core/src/engine.rs:2069`) calls `process_repeat_saves` (`engine.rs:2367`) for the creature that starts its turn, after `roll_death_saves`. Dead, Unconscious and Stable creatures are passed over and make no roll.
- `finish_turn` (`engine.rs:1991`) runs `end_of_turn`, then `decrement_durations`, then one `fire_on_end` batch. Neither of the first two draws dice or ends an `until_save` instance. The legendary window runs between `finish_turn` and `start_next_turn`.
- A PC's die in live mode comes from the player-dice queue. A missing die makes the command ask for it.
- No `data/` file uses `until_save`. 41 `data/` files say "at the end of each of its turns". The only start-of-turn repeat save found is the 2024 SRD Conjure Elemental.

## Decisions

| # | Question | Options | Choice | Made by |
| --- | --- | --- | --- | --- |
| 1 | Default timing | end of turn behind a flag; keep start; per-instance only | End of the bearer's own turn behind a new flag. Flag off keeps the start | Grilling subagent, accepting the main thread's recommendation |
| 2 | Flag shape | independent bool; bool that requires `repeat_saves`; enum | Independent bool `end_of_turn_repeat_saves`. It picks only the hook. Flag on with `repeat_saves` off is legal and tested (DC 10 at turn end). `bench start`, the live start spec and batch set both | Subagent accepted and added the legal-combination rule |
| 3 | Per-instance timing field | none; optional `at: start\|end` | None. Other timings stay agent clauses, and the spell-intake reference says so | Subagent accepted |
| 4 | Place in `finish_turn` | after expiries, before `on_end`; first; after `on_end` | After `end_of_turn` and `decrement_durations`, before the one `on_end` batch. Modifiers ended by a save join the batch after the expired ones | Subagent accepted. Round 2 replaced the reason: those steps draw nothing, so the order is deterministic, and the expiry list is complete first |
| 5 | Order against later end-of-turn builds | saves first; delayed effects land first | Saves first. A delayed `until_save` effect that lands at a turn end rolls at the next turn end. This replaces the "delayed effects before repeat saves" order from "Delayed spell effects". The pointer lines in "Build delayed spell effects" and "Build source-anchored end-of-turn durations" were added on the resolution branch | Subagent accepted. In round 2 it agreed the child doesn't edit those tickets |
| 6 | Effect landing on the bearer's own turn | roll at that turn's end; wait a full turn | Roll at that turn's end, as the text reads | Subagent accepted |
| 7 | Bearer not Active at its turn end | no roll; roll anyway | No roll. The end state is read when `finish_turn` runs, so a bearer healed back to Active rolls | Subagent accepted and added the healed case |
| 8 | Die draw order | one shared stream with a stated order; separate sub-stream | One stream: saves, then `on_end`, then the legendary window, then the next creature's recharge and death saves. Flag off keeps today's order | Subagent raised it in round 1 and decided it in round 2 |
| 9 | Live mode | PC's die asked in its own end-turn | Accepted. No new prompt kind. The live-mode reference and any doc that names the old timing change | Subagent accepted |
| 10 | Build slice | new build ticket blocked by "Build repeat saves"; fold into it | New ticket "Build repeat save timing", blocked by "Build repeat saves". Regenerate with `--threads 4`, diff every cell, forecast no moved cell | Subagent accepted |
| 11 | Tests | list | The test list in the ticket's build notes. Round 2 dropped a test that could not happen (an `until_save` expiring in `decrement_durations`) and replaced it with "an `until_end_of_turn` or `rounds` instance draws no repeat-save die" | Subagent and main thread |

## Audit

Council, full mode (all three seats had quota), APPROVE in round 3: claude 8, gemini 9, gpt 9.

- Round 1: gpt APPROVE 9. claude APPROVE 8 with three minor problems. gemini DISAPPROVE 6 with two blocking and two minor problems.
- Fixed (gemini, blocking): decision 4 justified the order only by "no draws", and decision 5 put source-anchored expiries after the saves with no reason. Decision 4 now cites the Xanathar's simultaneous-effects rule and says the save reads the bearer after its `until_end_of_turn` instances expire. Decision 5 now follows one rule: expiries, then saves, then landings. A test was added for this.
- Fixed (gemini, blocking): decision 3's "no entry needs another timing" contradicted the Conjure Elemental fact. Its reason now says Conjure Elemental is not in the modeled set.
- Fixed (claude and gemini, minor): the `start_next_turn` line number was wrong (2072 corrected to 2069, call at 2127).
- Fixed (gemini, minor): decision 8 left out `start_next_turn`'s own `on_end` draws, and the fixed-seed test could hit a skipped next creature.
- Rebutted (claude, minor): the `data/` counts are unverified. `grep -rl until_save data` finds 0 files, and the "end of each of its turns" grep finds 41.
- Rebutted (claude, minor): the report file is missing. It exists, untracked, and is committed with the ticket.
- Rebutted (claude, round 2 minor): the Pit Fiend claim is unchecked. `data/fixtures/pit-fiend.json` reads "start of each of its turns, and it repeats the save at the end of each of its turns".
- Round 2: gemini APPROVE 9, claude APPROVE 8. Round 3 (confirming): gpt APPROVE 9.
- Declined minor problems: none.

## Surfaced tickets

- Build repeat save timing | task (build) | blocked by Build repeat saves
