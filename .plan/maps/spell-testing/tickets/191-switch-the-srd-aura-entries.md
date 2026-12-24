---
id: 191
title: Switch the SRD aura entries
type: task
mode: AFK
status: open
blocked_by: [190]
claimed: false
---

## Question

Model the auras of the Ghast, Hezrou, Pit Fiend, Azer Sentinel, Balor, Salamander, Remorhaz and Fire Elemental as stat block auras.

## Notes

- Skills: `tdd`, `code-review`.
- Source: [180 Stat block auras that act at the start of a turn](180-stat-block-auras-that-act-at-the-start-of-a-turn.md) (report: ../assets/180-stat-block-auras-that-act-at-the-start-of-a-turn-report.md); see its Resolution.
- Scope: switch the eight fixtures from `unmodeled` to the trait `zone` form; the Fire Elemental's burning stays a clause. The Sea Hag belongs to [181](181-switch-the-sea-hags-death-glare.md).
- Needs a regen of the rows `bench baseline status` names stale. No vintage step or epoch bump.
