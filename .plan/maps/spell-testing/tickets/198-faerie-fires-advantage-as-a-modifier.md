---
id: 198
title: Faerie Fire's Advantage as a modifier
type: task
mode: AFK
blocked_by: [196]
claimed_by: wayfinder-master
claimed_at: 2026-12-30T17:59:07Z
---

## Question

Model Faerie Fire's Advantage as `attacks_against` with `advantage` on an opponent and price it with the same term as Restrained. It has 0 casts because the Advantage is only an agent clause.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [189 Why batch almost never casts Entangle](189-why-batch-almost-never-casts-entangle.md), "Tickets to add" and Resolution (report: ../assets/189-why-batch-almost-never-casts-entangle-report.md).
- Regen ticket: never run beside another regen ticket.

## Answer

A creature that fails Faerie Fire's save now gets an `attacks_against` modifier with `advantage` for as long as the caster concentrates. The planner prices it with Restrained's Advantage term: 0.5 x our side's expected attack damage on the bearer, only on the top-ranked opponent, and never past the hit that drops it (ADR 0012). Engine 0.1.134.

No epoch was bumped. The Faerie Fire entry is the only committed input with this modifier on an opponent, and its own change staled its row (ADR 0036). No rules vintage step: the engine already read the modifier.

One row was stale and was regenerated. Faerie Fire goes from never cast to 1510 casts, with a win lift of -0.015 [-0.047, +0.017] and a change in losing a party member of +0.018 [-0.012, +0.049]. No curve cell is stale. The canary (`bench baseline verify --sample 40`) passed, 120 rows.

Left as agent clauses: the Invisible benefit, and the SRD's "if the attacker can see it". [Report](../assets/198-faerie-fires-advantage-as-a-modifier-report.md).
