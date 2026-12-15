---
id: 130
title: Fix holy-aura bearer to match the SRD range Self
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Fix the `holy-aura` entry so its timed modifiers bear on the caster, matching the SRD range Self with a 30-ft Emanation. 079 (on main) put them on `target`.

## Notes

- Skills: `tdd`, `code-review`.
- Source: [079 Build self and ally buffs and damage riders](079-build-self-and-ally-buffs-and-damage-riders.md). `scripts/check-spell-effects.py` flags the defect.
- Regen ticket: the spell-lift baselines change, so regenerate the spell baseline once at the end. Never run beside another regen ticket; it runs one at a time with the others.
- Include a diff of the moved baseline rows in the resolution.

## Resolution

<Filled in at close: the decision and the reason for it.>
