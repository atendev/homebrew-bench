---
id: 043
title: "Engine: one helper per repeated step"
type: task
mode: AFK
status: closed
blocked_by: [042]
---

## Question

The engine repeats several steps by copy and paste. Give each one implementation, without changing a single outcome.

| Repeated step | Copies at 1177f6e |
|---|---|
| Roll, adjust and apply damage | 1123-1144, 855-861, 883-891, 3264-3269 |
| Save roll | 1070-1094, 3137-3154, 3466-3484 |
| Take a reaction | 826-848 against 1495-1527 |
| Twin duration matches | 2869-2889 and 2900-2920 |
| Run on an RNG stream | 16 hand-rolled `Stream::from_state` sites against `on_stream` at `engine/zone.rs:8` |

## Done when

- [ ] Each step in the table has one implementation. The report lists the old copies and the new helper.
- [ ] No `Stream::from_state` site changed whether it commits the RNG on error. The report lists all 16 with their behavior before and after.
- [ ] Equality pass on all three tables.
- [ ] Tests are unchanged and pass.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: Q11 (internal duplicates, and its CAUTION).
- The caution: `on_stream` commits the RNG on error and the hand-rolled sites do not. Batch keeps state after a failed plan, so making them uniform can shift fight results. Keep each site's behavior: two helpers, or one with a flag. Making them uniform is out of scope for this map.
- Each helper must draw from the RNG in the same order as the code it replaces.
- Baseline: moves no numbers. No regen.

## Resolution

Decisions: Each repeated step has one helper: `adjusted_damage_roll` and `deal_damage_list` (damage), `roll_save` (save rolls), `take_reaction` and `push_agent_clauses` (reactions), `counts_down` (twin durations), `on_stream_ok` beside `on_stream` (16 stream sites, all keep commit-only-on-Ok; zone.rs keeps commit-on-error). `Effect::Damage` keeps its own loop (one roll, many targets). All three tables are byte-identical to fad13e5, debug and release. Report: `assets/043-engine-one-helper-per-repeated-step-report.md`.

Timing: wall 30m, active 29m, user 0s, wait 45s, blocked 0s | setup 22m, audit 7m (1 round) | tools 83 (3 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 125k | cost $2.49 sonnet-5-5 + $0.01 haiku-5-5
