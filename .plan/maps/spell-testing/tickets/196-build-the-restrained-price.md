---
id: 196
title: Build the Restrained price
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Price Restrained as 189 decided, with an ADR 0012 paragraph.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [189 Why batch almost never casts Entangle](189-why-batch-almost-never-casts-entangle.md), "Tickets to add" and Resolution (report: ../assets/189-why-batch-almost-never-casts-entangle-report.md).
- Add a `restrained` feature to `RULES` (ADR 0036) at epoch 1, detected from an effect that lands Restrained, in place of a policy version bump. No rules vintage step.
- Regen ticket: regenerate the stale rows, then run `bench baseline verify --sample 40 --threads 4`. If the canary fails, bumping `POLICY_VERSION` means a full regen, which needs the user's say-so.
- Report every moved spell row and curve cell, Web's casualty change included, and check monsters that restrain. Stop and ask if a spell's new win-lift interval falls wholly below its old one. Never run beside another regen ticket.

## Resolution

<Filled in at close: the decision and the reason for it.>
