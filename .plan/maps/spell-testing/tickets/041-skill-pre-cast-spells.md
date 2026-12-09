---
id: 041
title: "Skill: pre-cast spells"
type: task
mode: AFK
status: closed
blocked_by: [039, 040]
claimed: false
---

## Question

Update the skill docs for pre-cast spells, as decided in [Casts before an encounter](024-casts-before-an-encounter.md). Blocked by Batch pre-cast for long spells and Live pre-cast at start.

## Notes

- Skills: `domain-modeling`, `code-review`.
- Document the batch pre-cast ([Batch pre-cast for long spells](039-batch-pre-cast-for-long-spells.md)) in `spell-batch.md`, including the "pre-cast" label and the best-case warning, and the live pre-cast ([Live pre-cast at start](040-live-pre-cast-at-start.md)) in `live-mode.md`.
- Docs only. Do not describe a mechanic before its engine ticket has shipped.
- Decision report of the source ticket: [../assets/024-casts-before-an-encounter-report.md](../assets/024-casts-before-an-encounter-report.md).

## Resolution

The skill docs now cover pre-cast. `references/spell-batch.md` explains that batch casts a `long` spell before initiative in every fight with it, what carries into round 1 (temp HP, heals, timed modifiers on the caster's side that last, `invisible`), the `Pre-cast:` label as a best case, the clause-only reading, and when a row is "not measured". `references/live-mode.md` documents `bench start --pre-cast <caster>:<spell>[@<slot>][:<target>,<target>]` with its target, slot, carry and warning rules. Docs only, no engine change or version bump.

- Every rule was checked against the shipped code (`pre_cast.rs` `carried`, `lasts`, `declared`; `spell_lift.rs` `unmeasured_reason`; the `stat_block.rs` and `live.rs` messages the docs quote).
- A clause-only `long` entry is measured, but its lift shows only the slot and concentration cost.

Decision report: [../assets/041-skill-pre-cast-spells-report.md](../assets/041-skill-pre-cast-spells-report.md).

Timing: wall 3h17m, active 10m, user 0s, wait 12s, blocked 0s | setup 1m, implement 1m, audit 5m (4 rounds), gate 2m | tools 116 (8 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 149k | cost $2.79 sonnet-5-5 + $0.02 haiku-5-5
