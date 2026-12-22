---
id: 077
title: Policy tests go through choose
type: task
mode: AFK
status: closed
blocked_by: [049, 072]
claimed: true
---

## Question

About half of the policy's tests build its private `Ctx` and call private methods, and 31 assert a score by exact float equality. They break on any internal change, even one that moves no decision. Retarget them at `tactics::choose` with built states.

## Done when

- [ ] Policy tests build a state with the test-support builders and call `tactics::choose` (or `decide_reaction`). A test that still builds `Ctx` is listed in the report with a reason.
- [ ] Each of the 31 exact-score tests is sorted into one of two kinds: the score is the contract (kept exact, and the report says why), or the choice is the contract (rewritten to assert the plan chosen).
- [ ] A shallow test that a new interface-level test replaces is deleted.
- [ ] The test count change is explained. Everything passes.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: the "internals" and "golden text" items of the quality audit, the "past the interface" item of the architecture audit.
- Size at the audit: 88 of 183 policy tests call private functions. They build `Ctx` at `tactics.rs:3477` and call 21 private methods.
- The map lists exact float equality on scores as fog. This ticket settles it: write the rule you applied into the Resolution.
- `every_capped_srd_spell_the_planners_can_plan_casts_at_each_level_without_a_refusal` (6.8 s) stays as it is.
- If all topic files do not fit one session, finish whole files, commit, and surface a follow-up ticket.
- Baseline: none.

## Resolution

Partial: forced_moves.rs and teleports.rs go through `choose` (plus shared helpers in tests.rs). Test count 195, unchanged; no test replaced or deleted. No new slow test.

Exact-float rule: a score stays exact only when it is a structural zero (nothing to value) or when two plans share one quantity; a proportion of a computed value (`0.25 x threat`, hit-chance share) becomes an ordering or a ratio with 1e-9 tolerance, asserted through the plan `choose` returns.

Left for a follow-up ticket (still build `Ctx`): tests.rs inline helpers `ctx`/`penalty`/`pick`/`reserve`/`use_term`/`effects_of`/`denied`/`revive_reason`/`value_on`/`expected_damage`/`rounds_left`/`keep`, and the files buffs, concentration_and_saves, counters, debuffs, escapes_and_advantage, fills, haste_and_marks, policy, step_outs, summons_and_repeats, zones. Also the `cast_value` Counterspell path of the delayed-effects test.

Report: assets/077-policy-tests-go-through-choose-report.md

Timing: wall 29m, active 29m, user 0s, wait 0s, blocked 0s | implement 24m, record 4m | tools 47 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 127k | cost $1.46 sonnet-5-5 + $0.01 haiku-5-5
