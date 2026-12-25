---
id: 207
title: Check summon effects written in a monster stat block
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

A `summon` effect written directly in a monster's stat block gets none of the `Summon::check` rules, because only the spell loader calls `check_summons` (read from the code, not run). Make the stat block loader apply them, or refuse such an effect.

## Notes

- Skills: `tdd`, `code-review`.
- Source: [203 Refuse or ask assumptions for unmodeled abilities in a summon template](203-refuse-or-ask-assumptions-for-unmodeled-summon-template-abilities.md) (report: ../assets/203-refuse-or-ask-assumptions-for-unmodeled-summon-template-abilities-report.md), "Surfaced".

## Resolution

<Filled in at close: the decision and the reason for it.>
