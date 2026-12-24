---
id: 088
title: Build the remaining zone entries
type: task
mode: AFK
status: closed
blocked_by: [086]
claimed: false
---

## Question

Add the zone entries 080 placed: Black Tentacles (placed zone, `escape: strength_athletics`), Entangle (at-cast Area, Restrained until the spell ends, `escape`), Cloudkill, Incendiary Cloud and Insect Plague (placed zones, drift dropped), Moonbeam (placed zone, static, move action as an agent clause) and Conjure Woodland Beings (aura, `spares: chosen`, Disengage extra-action self modifier). Hand-check Cloudkill and Insect Plague. Unmodeled parts become agent clauses with intake flags.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [080 Persistent zone and aura spells](080-persistent-zone-and-aura-spells.md) (decision and build list in its Resolution).
- 085 is closed; the escape key exists (see [085](085-build-escape-by-action.md)).
- Caution: 081 also lists Conjure Woodland Beings as a conjure zone for 096. 080 puts the entry here; 096 should not redo it.
- 096 decided Conjure Woodland Beings stays in this ticket.
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.

## Resolution

The seven entries are in `data/spells/effects.json`, built from the zone, escape, area and modifier vocabulary that already existed. Black Tentacles, Cloudkill, Incendiary Cloud, Insect Plague and Moonbeam are placed zones on `appear`, `enter` and `end_turn`; Entangle is an at-cast Area; Conjure Woodland Beings is an aura plus a Disengage extra action. Unmodeled text is in `agent_clauses`. Engine 0.1.95, 27 new spell baseline rows, no epoch or vintage step. Council approved at round 2 (claude 8, single seat). Report: [088 report](../assets/088-build-the-remaining-zone-entries-report.md).

Timing: wall 47m, active 46m, user 39s, wait 0s, blocked 0s | setup 9m, audit 25m (2 rounds), fix 12m | tools 71 (4 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 166k | cost $1.56 sonnet-5-6 + $0.02 haiku-5-5
