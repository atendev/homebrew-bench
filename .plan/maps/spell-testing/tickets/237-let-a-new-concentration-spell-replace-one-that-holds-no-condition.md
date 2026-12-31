---
id: 237
title: Let a new concentration spell replace one that holds no condition
type: task
mode: AFK
blocked_by: [140]
claimed_by: wfm-spell-testing-1798449536
claimed_at: 2026-12-31T13:29:37Z
---

## Question

The planner refuses a new concentration spell while an opponent has any condition this caster put on it, including one concentration does not hold (Blinded from Sunburst). Count only conditions that concentration holds. 140 fixed only the case where the held spell is an area damage blast.

## Notes

- Skills: `tdd`, `codebase-design`, `code-review`.
- Source: [140 report](../assets/140-build-delayed-blast-fireball-as-a-folded-13d6-sphere-report.md).
- Changes outcomes: needs a rules vintage step and an epoch decision (ADR 0035, 0036). Treat as a regen ticket; never run beside another one.

## Answer

The planner now counts only conditions that concentration holds (`Duration::held_by_concentration`) when it decides whether a new concentration cast would lose something. Sunburst's Blinded no longer blocks the next concentration spell. Modifiers already worked this way. `is_concentration_blast` (from 140) is gone, since the general rule covers a held blast. Decided in auto mode.

**Epoch.** A new rules feature, `unheld_conditions`, at epoch 1: a grapple, or a condition concentration does not hold and that no turn of its bearer's ends, from a spell or a stat block that casts. `RULES_EPOCH` was excluded because it stales every row for a change only these inputs can see. No vintage step: the policy answers reactions only in batch fights and replay runs recorded commands (as in 265).

**Regen.** Stale rows only, no `--full`. The curve reruns a whole fixture when any of its levels is stale, so all 6820 cells ran, and no result moved. In the panel, 685 rows ran and one vampire cell moved by one fight. In the spell baseline, 496 rows ran and some lift rows moved slightly; the largest seen is Flaming Sphere's damage per cast at one level. `verify` passed on every panel row and on a 40-row sample of all tables.

**Excluded.** Conditions on allies: the planner reads held conditions on opponents only, as before.

Report: [assets](../assets/237-let-a-new-concentration-spell-replace-one-that-holds-no-condition-report.md).
