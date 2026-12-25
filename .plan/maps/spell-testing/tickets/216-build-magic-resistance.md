---
id: 216
title: Build Magic Resistance
type: task
mode: AFK
status: closed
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

Magic Resistance is built as ticket 188 decided (engine 0.1.114): the `magic_resistance` trait effect, `magical_effect`, a three-valued origin (none, spell, other) carried through the engine and planner, loader checks, ADR 0005, glossary terms and the intake rule. A repeated spell, a spell's `on_end` effects and a multiattack's cast step all read as a spell. `zone_repick` keeps Spell, since only spell zones can reach it. Report: [216 report](../assets/216-build-magic-resistance-report.md).

Timing: wall 34m, active 30m, user 0s, wait 3m, blocked 0s | implement 24m, audit 3m (1 round), fix 5m | tools 166 (8 subagent) | limits 0, compactions 0, handoffs 2 | ctx peak 197k | cost $4.66 sonnet-5-6 + $0.03 haiku-5-5
