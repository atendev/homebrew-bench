---
id: 183
title: Build the wake cost
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Make a plan that damages a held opponent pay the wake cost.

## Notes

- Source: [176 Cost of waking a held opponent](176-cost-of-waking-a-held-opponent.md) (report: ../assets/176-cost-of-waking-a-held-opponent-report.md); see its Resolution.
- Scope: the rules in the Resolution, the next `POLICY_VERSION`, one ADR 0012 paragraph with the known biases, its updated focused rule and hold-chance biases, and **Wake cost** in `CONTEXT.md`. No new ADR, epoch or vintage step.
- The version stales every baseline row: the regen needs the user's say-so and shares one run with any other policy or epoch bump in its batch.
- The kill test: use the same helper as [204](204-keep-the-restrained-advantage-damage-out-of-the-kill-bonus.md), built in [205](205-build-the-condition-horizon.md) (`damage` alone against Hit Points, not `later`).
- Tests: the list under the Resolution's "Ticket to add".
