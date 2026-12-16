---
id: 077
title: Policy tests go through choose
type: task
mode: AFK
status: open
blocked_by: [049, 072]
claimed: false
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

