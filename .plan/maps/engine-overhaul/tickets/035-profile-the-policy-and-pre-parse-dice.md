---
id: 035
title: Profile the policy and pre-parse dice
type: task
mode: AFK
status: closed
blocked_by: [029, 049]
claimed: true
---

## Question

Measure where the policy's time really goes, then make the safe fixes: stop parsing dice strings in the hot loop, and stop comparing string ids where the profile shows it.

## Done when

- [ ] A profile of a spell-lift workload (bane, 3 fights, 1 thread) and of the curve pass is saved under `assets/`, with the top functions listed in the report. If ticket 029 chose no profiler, timing probes stand in and the report says so.
- [ ] Dice are parsed once when a stat block or spell entry loads. `dice_average` no longer parses a string in the hot loop.
- [ ] Equality pass on all three tables.
- [ ] `bench batch --test-spell bane --threads 1 --fights 5` is timed before and after (17.81 s at the audit).

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: A9 (first half), measurement M13.
- Where to look (find by name, the file was split by tickets 045 to 048): `ranked_opponents_keeping`, `bearer_value`, `rider_value` (66 to 76% of sampled time together), `rounds_left` (16%), `action_value`, the multiattack option scoring, `dice_average` (`tactics.rs:2950-2956` and `effect.rs:667`).
- Integer combatant indices in hot loops: only where the profile shows string compares.
- Keep float arithmetic and its order exactly as they are.
- Baseline: moves no numbers. No regen.

## Resolution

Timing probes stand in for the profile: `samply` refuses (`perf_event_paranoid` is 2, it needs 1 or lower and changing it needs sudo). Profile: `assets/035-policy-profile.md`. `threat`'s subtree (about 15M `rider_value` and 3.9M `action_value` calls in the bane run, about 125 `rider_value` per `bearer_value`) holds the time. Dice parsing is not hot: 31.0M `dice_mean` calls at 12.5 ns is 3.3% of a bane run (11.78 s), 2.5% of the curve's user CPU. Per the master's rule no code change was made, so the equality pass shows only reproducibility (the tables regenerate byte-identical from the same binary; `bench baseline verify --sample 20` passes, 60 rows), and the after timing, after equality pass and live journey are waived with it. Before timing, bane `--fights 5` `--threads 1`: 18.99 s twice. The string-id half stays open: it needs a sampler. Report: `assets/035-profile-the-policy-and-pre-parse-dice-report.md`. Lever for the next ticket: ticket 036's valuation cache.

Timing: wall 19m, active 17m, user 0s, wait 1m, blocked 0s | implement 13m, audit 5m (4 rounds), fix 47s | tools 54 (7 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 120k | cost $1.46 sonnet-5-5 + $0.03 haiku-5-5
