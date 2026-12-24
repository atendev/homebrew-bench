---
id: 196
title: Build the Restrained price
type: task
mode: AFK
status: closed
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

A landed Restrained is now worth 0.5 of threat, plus 0.5 x our side's expected attack damage when the target is the actor's top-ranked opponent (ADR 0012). It runs under a `restrained` feature at epoch 1 with no policy version bump (ADR 0036). Engine 0.1.107.

Three spell rows moved and no curve cell did: Entangle win lift 0.000 to +0.075, Web +0.012 to +0.065, Black Tentacles +0.022 to +0.018. No new interval is wholly below its old one. The canary passed. No monster has a modeled effect that lands Restrained. [Report](../assets/196-build-the-restrained-price-report.md).

Timing: wall 27m, active 27m, user 0s, wait 0s, blocked 0s | implement 22m, audit 5m (5 rounds) | tools 58 (10 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 178k | cost $1.57 sonnet-5-6 + $0.03 haiku-5-5
