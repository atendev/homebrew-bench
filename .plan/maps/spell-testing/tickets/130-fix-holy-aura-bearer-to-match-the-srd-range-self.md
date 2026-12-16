---
id: 130
title: Fix holy-aura bearer to match the SRD range Self
type: task
mode: AFK
status: closed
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

Both holy-aura timed modifiers now carry `"bearer": "self"`, as blur does, because the SRD range is Self (30-ft Emanation). The existing modifier test pins `Actor` for both, and `scripts/check-spell-effects.py` is ok for 116 entries. The panel and spell lift table were regenerated once and moved only their `effects` fingerprint (`71bccf27...` to `90c14efd...`); no lift row moved, because no fixture or party member casts holy-aura. No engine bump and no ADR. 1063 tests pass. Audit: round 1, Claude seat APPROVE 9 (Gemini seat stalled and was cancelled, GPT seat skipped). Report: [130 report](../assets/130-fix-holy-aura-bearer-to-match-the-srd-range-self-report.md).

Timing: wall 2h48m, active 2h48m, user 0s, wait 46s, blocked 0s | implement 5m, audit 1m (1 round), regen-panel 37m, regen-lift 2h04m | tools 81 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 117k | cost $1.95 sonnet-5-5 + $0.00 haiku-5-5
