---
id: 035
title: Profile the policy and pre-parse dice
type: task
mode: AFK
status: open
blocked_by: [029, 049]
claimed: false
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

