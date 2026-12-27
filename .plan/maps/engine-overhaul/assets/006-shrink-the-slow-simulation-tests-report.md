# Report: Shrink the slow simulation tests

Branch `t3/shrink-slow-simulation-tests-2` (cut from `1ebb24f`, the first child's `wip:` commit). Council: claude (haiku) and gemini (gemini-4-neon); gpt sat out (Copilot credits 18, under 20). Three dispatches, last verdicts claude 8, gemini 8.

## Decisions

| # | Question | Options | Choice | Who |
|---|---|---|---|---|
| 1 | How to stop the stale-panel refusal at `spell_baseline.rs:104` from deciding the baseline tests | Regenerate the committed panel; stamp a fresh panel inside the tests | Build the stamp inside the test's `panel()` helper (inputs, effects hash, fingerprint) | implementer |
| 2 | Where the zone-credit test lives | Keep in `spell_baseline.rs` via `generate`; move to `spell_lift.rs` with `member_fights` | Move, one member, 2 fights (pattern at the old `:932`) | implementer |
| 3 | Merge the two sleep baseline tests | Keep two; merge | Merge, magic missile's row count through `plan_rows` | implementer |
| 4 | Haste tests in `batch.rs` | Keep the 12 and 40 fight log scans; constructed-state `take_turn` tests | Constructed state (`level_five_fight`, `striker_hasted_by_the_caster`, `turn_log`); stomp variant dropped, since haste ending is pinned at `engine.rs:7366-7475` | implementer |
| 5 | Whole-run test | Keep shatter at 4 fights; sleep at 1 fight, replay unconditional | Sleep, 1 fight, replay asserted without `if let` | implementer |
| 6 | CLI journey | shatter, 3 fights, run twice; sleep, run once | Sleep, `--fights 1`, run once (file and replay checks kept). The fixed-seed rerun check went | implementer, council (gemini round 1) |
| 7 | Fight counts above 20 (round 1: merged baseline 24, burst 24) | Accept "about 20"; cut | Cut: the baseline and burst tests trim the panel to 3 single and 1 group (baseline) and 3 single and 2 group (burst) members. A member costs 2 fights (control and spell), so counts are 16, 20, 12 | main thread, after claude's round 1 blocking problem |
| 8 | Whole-panel tests versus "one panel member" | Trim every test; keep the whole-run and cli tests at the full 6-member panel | Keep, since the ticket Notes call for "a one-row spell, 1 fight" there and the cli cannot trim the embedded panel. 12 fights each | main thread, rebutted claude round 1 problem 2 |

## Audit

- Round 1: claude DISAPPROVE 7 (2 blocking, 2 minor); gemini DISAPPROVE 7 (1 blocking, 1 minor). Blocking: fight counts over 20. Gemini counted 12 members a level; the panel has 6, so its 48 was wrong, but the cut was done anyway (decision 7).
- Round 2: claude APPROVE 8 (2 minor), gemini APPROVE 8 (2 minor). Fixed: no-op `truncate` lines, the SKILL.md wording, the replay in the timings note.
- Round 3: claude APPROVE 8 on the changed hunks (1 minor).
- Declined minor problems (2): gemini's "pin `single.truncate(3)` against panel growth" (the panel is committed at 3 per level and the no-op line was removed); claude round 3's "the replay count is not in a hunk" (the replay is in the test, `replay_fight` in the whole-run test).

## Proof each test still fails when broken

Breaks made by hand, test seen red, restored: zone kind list, Extra section drop, `fire_on_end` skip on `on_end`, `members: vec![]`, stale refusal, swing find, stale warning text, `lift.json` write, log file write.

## Timings (4 test threads, binaries built)

- bench-core lib: 122.7 s before, 15.2 s after (1,004 tests).
- cli: 61.0 s before, 3.6 s after (39 pass, 1 known red).
- Full `cargo test --no-fail-fast`: about 65 s of test time, only the two known reds fail.
- Details in `assets/timings.md`.

## Gates skipped

CI (steps 6 and 7) is left to the master. The commit gate is answered by the master's brief: commit, no question.
