# 126 decision report

Branch `t3/correct-test-tier-times`, base f6d28a39. Times are in `timings.md` section 126, raw rows in `126-raw-timings.log`.

| Question | Choice | Who |
|---|---|---|
| Where to time clean and edit builds | A `git archive` copy under `target/m126` with fresh target folders, so no source in the worktree was edited | implementer |
| Which figure to print for a tier | The wall median, leaving out a first run that included compiling | implementer |
| "3 CPU-hours", "an hour or more", "two 80 s tests", "22 s target" | Dropped. Neither `timings.md` nor `AGENTS.md` has them, and a full regen or full verify is not cheap to time. "About 46 min" stays (`AGENTS.md`) | implementer |
| Stop-and-resume used `timeout -s INT 19`, but the whole run now takes 4.4 s | 2 s. It stops with 30 jobs journaled and the resume finishes | implementer |
| Two baselines journey steps failed while being timed (`bl-seed` had no `out/` folder, `bl-dry` expected only `bane:` units) | Fixed both in `features/baselines.md`; the journey passes 18 of 18 | implementer |
| Stale counts next to corrected times (lib tests 1,004, reused rows 444 and 435) | Updated to 1,186, 445 and 436 | implementer |
| "Debug simulation is about 9x slower" | 1.7 to 1.8x, since `bench-core` builds at `opt-level = 2` in dev | implementer |
| "Fixed cost about 7 to 8 s per curve pass" | 2.4 s at 1 thread, 0.8 s at 4, from the 1 and 5 fight times. The `--fights 5` rule stays | implementer |

Not changed: the spell-lift journey's note "expected on main while spell-lift.json is stale". The check passes because a 2-fight run makes the stored rows stale, not because `main` is.

Audit: council APPROVE in round 3, two seats (claude haiku 8, gemini-4-neon 9). Round 1 was claude 6, gemini 7: three step timings were not in the raw log (added), the baselines journey total left out the resume run (now about 18 s), the Full row's parts did not add up (reworded), and the debug ratio rested on one 1-fight pass (measured again at 5 fights). Round 2 was claude 8, gemini 9, with one minor about unrecorded counts (added to the raw log).

Declined: claude, round 3, minor: the count lines in the raw log do not quote their full command. Each is prefixed with its step name, and the step commands are in `126-steps.sh` and `features/baselines.md`.

 Gates skipped in auto mode: the commit question and CI, as the master's brief says.
