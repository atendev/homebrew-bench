---
id: 111
title: "Policy tests go through choose, part 2"
type: task
mode: AFK
status: closed
blocked_by: []
claimed: true
---

## Question

Ticket 077 retargeted 2 of 13 policy test files. Retarget the helpers in `tests.rs` that build `Ctx` (`ctx`, `penalty`, `pick`, `reserve`, `use_term`, `effects_of`, `denied`, `revive_reason`, `value_on`, `expected_damage`, `rounds_left`, `keep`) and the files buffs, concentration_and_saves, counters, debuffs, escapes_and_advantage, fills, haste_and_marks, policy, step_outs, summons_and_repeats and zones, through `tactics::choose`, applying the exact-float rule in ticket 077's Resolution. Restore the `cast_value` Counterspell coverage that the delayed-effects test dropped.

## Done when

- [x] Policy tests build states and call `tactics::choose` (or `decide_reaction`), or are listed as exceptions with a reason.
- [x] The Counterspell coverage is back.
- [x] A shallow test that a new interface-level test replaces is deleted, not kept beside it.
- [x] The test count change is explained. Everything passes.

## Notes

Skills: tdd, deslop, verify-homebrew-bench. Source: [077 report](../assets/077-policy-tests-go-through-choose-report.md). Tests only, baseline none.

## Resolution

Done: all listed helpers and files go through `choose` or `decide_reaction`; three exceptions stay private (nesting-limit test, pure `pick_best`, `horizon`). Counterspell coverage restored by `a_counter_values_a_casts_delayed_effects_only_with_the_setting_on`. Test count 195 -> 196 (the new test); rewrites are 1:1, shallow Ctx tests replaced are deleted. Weakened coverage is listed in the report. No new slow test.

Report: assets/111-policy-tests-go-through-choose-part-2-report.md

Timing: wall 57m, active 18m, user 0s, wait 39m, blocked 0s | implement 49m, audit 2m (2 rounds), fix 2m, gate 2m | tools 239 (202 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 143k | cost $8.25 sonnet-5-5 + $0.03 haiku-5-5
