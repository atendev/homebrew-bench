---
id: 134
title: Build the own-hit window and Divine Smite
type: task
mode: AFK
blocked_by: []
---

## Question

Build 125's B2: the spell entry `trigger: hit_with_attack_roll`, the own-hit window (live prompt, batch inline), the smite policy, `Damage.creature_type_gate` and the Divine Smite entry, with an amendment to ADR 0031.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [125 On-hit damage riders: Hex, Hunter's Mark and Divine Smite](125-on-hit-damage-riders-hex-hunters-mark-and-divine-smite.md) (report: ../assets/125-on-hit-damage-riders-hex-hunters-mark-and-divine-smite-report.md) (build B2).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.

## After the engine overhaul

- The source ticket (125) says to amend ADR 0029 and bump the policy. The rider ADR is 0031; 0029 is reserved for [098](098-build-sealed-off-enclosures.md).
- Smite logic is reachable only through the new entry, so expect no `POLICY_VERSION` bump (ADR 0036).
- `Damage.creature_type_gate` still does not exist; only the saving throw has one (`effect.rs`).

## Resolution

<Filled in at close: the decision and the reason for it.>
