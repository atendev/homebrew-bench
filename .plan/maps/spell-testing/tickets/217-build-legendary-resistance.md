---
id: 217
title: Build Legendary Resistance
type: task
mode: AFK
status: open
blocked_by: [216]
claimed: true
---

## Question

Build the `legendary_resistance` trait as decided in [188](188-legendary-resistance-and-magic-resistance.md): the effect, the resistance window, the batch spend rule, the planner credit, the ADR and the intake rule.

Tests:

- each kind of save in the decision, and a Counterspell against a holder;
- two holders in one area;
- a 3-use creature that keeps its uses against three cantrips;
- a condition the holder is immune to;
- a repeat-save group where one of two conditions stops it acting;
- an automatic failure;
- the same dice before the window whichever way it is answered;
- replay and undo across a window, and the public view.

Measure the rule against always spending on three holders with different use counts (3, 4 and 6), built in a scratch folder, and report the result without tuning.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: the Resolution of [188](188-legendary-resistance-and-magic-resistance.md) (report: ../assets/188-legendary-resistance-and-magic-resistance-report.md).
- Blocked by 216 because both change the save path.
- No vintage step and no epoch bump. Run `bench baseline verify --sample 40 --threads 4`.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/legendary-resistance-auto-mode`, code at the `wip:` commit before this one. It builds and the existing tests pass. No audit round yet (last round: 0).

Done: `legendary_resistance` effect and loader/spell refusals; `engine/resist.rs` (window from `save_succeeds`, repeat and concentration saves); `WindowTrigger::FailedSave`, `SaveStakes`, `resistance` prompt kind (live/prompt.rs, history.rs, digest.rs); `tactics/resist.rs` (spend rule, planner credit), counter chance.

Left, in order:
1. Tests from the ticket's list, plus: loader refusals, concentration save, repeat save, older save with the trait `unmodeled`.
2. Check: live paths that resolve saves outside `run_engine` (`bench add` aura raise, overrides' `end_concentration`, zone engagement changes) use the PassAll decider and silently keep the use. Decide whether they need a window.
3. Check: `delayed_value` FailedSave chance, `tactics/zone.rs` stays chance, `turn_start.rs` do not read the rule. Multi-member zone moments set no `later_targets`.
4. ADR 0037, note in ADR 0018, CONTEXT.md terms (Legendary Resistance, Resistance window), intake rule in `.agents/skills/homebrew-bench/SKILL.md`, engine version bump.
5. Measure rule vs always-spend on holders with 3, 4, 6 uses in a scratch folder; report, no tuning.
6. `bench baseline verify --sample 40 --threads 4`, `scripts/slow-tests.sh`, deslop, council audit, decision report, push, PR, resolution.

Read first: ticket 188 Resolution, `engine/resist.rs`, `tactics/resist.rs`, `engine/decider.rs`, `engine/tests/magic_resistance.rs` (test helpers).
