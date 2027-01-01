---
id: 242
title: Read ability check modifiers on escape checks and Initiative
type: task
mode: AFK
blocked_by: []
claimed_by: wfm-spell-testing-1798449536
claimed_at: 2026-12-31T15:10:10Z
---

## Question

The engine ignores `ability_checks` modifiers on escape checks and Initiative, so Hex, Bestow Curse and Foresight do nothing there. Make it read them. Check [233](233-ability-check-disadvantage-on-escape.md) first; it may overlap. Changes outcomes: needs a rules vintage step and an epoch decision (ADR 0035, 0036). Treat as a regen ticket; never run beside another one.

## Notes

- Skills: `tdd`, `codebase-design`, `code-review`.
- Source: [129](129-foresight-reuses-attacks-against.md) (report: ../assets/129-foresight-reuses-attacks-against-report.md).

## Answer

Escape checks and Initiative now read Advantage and Disadvantage on ability checks: Poisoned, `ability_checks` modifiers and lighting traits (engine 0.1.151). This also answers [233](233-ability-check-disadvantage-on-escape.md).

- **Escape.** The sources combine with a grapple's printed Disadvantage under the usual one-of-each rule. `best` takes the check with the higher chance. The planner's success chance reads the same roll.
- **Initiative.** Read at the roll, including by `bench add`. A pre-cast lands after the order is rolled (ADR 0024), so a creature whose disposition it changes rolls the second d20 then and moves in the order. Reordering pre-casts before the roll was excluded, because pre-cast summons need the order.
- **Vintage and epoch.** New `CheckModifiers` rules vintage step, so older saves replay as before. New `CheckModifiers` feature at epoch 1 (Poisoned, or anything on `ability_checks`), so only rows that use one went stale.
- **Excluded.** Frightened, Invisible and Incapacitated as check or Initiative sources.
