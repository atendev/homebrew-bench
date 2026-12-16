---
id: 021
title: Monster batch honors --threads
type: task
mode: AFK
status: open
blocked_by: [004, 017]
claimed: false
---

## Question

Only if [User-facing batch speed defaults](004-user-facing-batch-speed-defaults.md) said yes. Otherwise close this ticket as out of scope with a line in the map.

`bench batch <monster>` ignores `--threads` and runs its 2,000 fights on one thread. Run its levels through the job pool from ticket 017, with the default the user chose.

## Done when

- [ ] `bench batch ogre --fights 100 --seed 1 --threads 4 --out <a>` and the same with `--threads 1 --out <b>` produce identical JSON, report and logs.
- [ ] Timed against the 4.0 s the audit measured. The number goes in `assets/timings.md`.
- [ ] The lines "Monster batch ignores `--threads`" are corrected in `.agents/skills/verify-homebrew-bench/` (`SKILL.md` and `features/monster-batch.md`).
- [ ] `cargo test -p bench --test skill` passes, so the `homebrew-bench` docs match the command catalog.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`, `homebrew-bench`.
- Sources: A6, architecture audit section 6 question 6.
- Files: `bench/src/main.rs:360-362`, `batch.rs:561-831` (run, replay, invocation).
- Seeds are per fight (`derive_fight_seed`, `batch.rs:763`), so thread count cannot change a result. Sample replay commands must still reproduce their logs.
- Baseline: moves no numbers. No regen.

## Resolution

