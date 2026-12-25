---
id: 216
title: Build Magic Resistance
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Build the `magic_resistance` trait as decided in [188](188-legendary-resistance-and-magic-resistance.md): the effect, `magical_effect`, the carried origin, the planner, loader checks, ADR and glossary text, and the intake rule in the homebrew-bench skill.

Synthetic tests:

- a spell, its repeat save and its zone get Advantage;
- a breath, a stat block aura and a concentration save do not;
- Disadvantage cancels;
- Greater beats an automatic failure and makes spell attacks miss;
- an older save with a zone and a repeat save in progress, which has no stored origin, rolls as before.

No fixture changes.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: the Resolution of [188](188-legendary-resistance-and-magic-resistance.md) (report: ../assets/188-legendary-resistance-and-magic-resistance-report.md).
- No vintage step and no epoch bump. Run `bench baseline verify --sample 40 --threads 4`.

## Resolution

<Filled in at close: the decision and the reason for it.>
