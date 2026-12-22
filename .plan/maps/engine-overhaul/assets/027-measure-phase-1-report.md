# 027 Measure phase 1: decision report

Numbers and method: `assets/timings.md` (section "027 Measure phase 1"), raw logs in `assets/027-raw-timings.log`. No code changed; one doc line in AGENTS.md ("Build profiles") corrected.

## Result

All three targets met, measured at HEAD (version 0.1.88, commit 2b229946):

| Target | Measured | Verdict |
|---|---|---|
| `cargo test` at 30 s or less | 19.6 to 21.1 s (35.3 s when it also rebuilds after a restore) | met |
| One-spell regen at 2 minutes or less | 4.3 s (holy-aura), 17.4 s (banishment), 87.2 s (bane, worst case), 4 threads | met |
| Edit-to-green loop at 40 s or less | 32.3 s (restore loop 38.9 s) | met, thin margin on the restore loop |

Per-fight CPU did not move: against the same-day 0.1.86 control no `--fights 1 --threads 1` pass changed by more than 12%. The gain of phase 1 is in how much work a regen does, not in how fast a fight runs. Version bump: 0 stale rows. `git status --short data/baseline`: clean.

## Decisions

| # | Question | Options | Choice | By | Verdict |
|---|---|---|---|---|---|
| 1 | Where to run measurements | In the repo; a `git archive` copy with its own target dir | Archive copy, one heavy job at a time under the lock, `nice -n 19`, scratch `data/` | implementer (ticket Notes) | approved |
| 2 | How to compare with the audit | Audit numbers only; add a same-day control build of 0.1.86 | Added the control (clean build, 3 passes, bane batch, full test run). Audit numbers came from a 16-core machine; this one is capped at 8 CPUs | implementer, after council round 1 | approved |
| 3 | Disk or tmpfs for the 1-fight passes | Disk only; add tmpfs | Both. The overlay disk adds wall time and user CPU on the panel pass for HEAD and the control alike, so compare same medium | implementer, after council round 1 | approved |
| 4 | Clean test build 102 s against the audit's 28.6 s | Accept; rerun | Rerun in a fresh target dir (101.0 s); the control built the same way here takes 28.6 s. The growth is bench-core at opt-level 2 (ticket 095). AGENTS.md's 65 to 80 s was out of date and is fixed | implementer | approved |
| 5 | Full test run 178.4 s (audit) against about 20 s | Quote the ratio; split it with a same-machine control | Split it: ticket 006 took 178 to about 65 s (its own section); the 0.1.86 control, which already has 006, runs 63.1 s here, and the other same-day controls match the audit within 1 to 10%, so the audit figures are comparable. Tickets 025 and 095 take 63 to 20 s, 32.6 s of it a calibration test that moved to the canary. The cli binary got slower (3.19 to 6.26 s), unexplained | council seats (rounds 2 to 5), main thread | approved |
| 6 | Per-test breakdown missing from the raw log | Cite from memory; rerun | Reran twice (19.6 s, 19.8 s) and logged the per-binary split (1,228 tests) | main thread, after round 2 | approved |
| 7 | verify --sample 40 had no logged timing | Keep the unlogged 132.1 s; rerun | Reran and logged (160.5 s, different random sample); both numbers kept | main thread, after round 2 | approved |
| 8 | Bane regen 56 ms per fight against the audit's 32 ms | Explain; state as unexplained | Stated as unexplained; there is no same-command control for the stored-control regen path. Goes into the research ticket already known to the master | main thread | approved |
| 9 | HEAD cli test binary 6.26 s against the control's 3.19 s; disk wall time above user time on every HEAD pass | Chase now; state | Stated as unexplained, folded into the same research ticket (not a target) | main thread, after round 4 | approved |

## Audit

Five council rounds, two seats (claude haiku, gemini-4-neon; gpt out of credits). Scores claude/gemini: round 1 6/6 DISAPPROVE, round 2 6/7 DISAPPROVE, round 3 6/8, round 4 6/6, round 5 8/9 APPROVE (both seats, after the corrected split). In round 3 the claude seat disapproved a cross-machine reading that round 4's gemini showed was wrong (the control already has ticket 006); the final text uses the corrected split. The blocking problems were all evidence gaps (numbers not in the raw log, cross-machine ratios, mismatched test sets) and are fixed in the files. Minor problems declined: see the Declined line in the ticket's resolution.

Declined minors: audit per-binary split not summing to 178.4 s (separate runs, explained in the log); load not recorded for the control and rerun full runs (machine idle, stated). The round 5 dispatch reached the gemini seat after claude had replied; both seats judged the final text.
