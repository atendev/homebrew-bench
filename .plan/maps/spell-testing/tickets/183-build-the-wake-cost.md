---
id: 183
title: Build the wake cost
type: task
mode: AFK
blocked_by: [205]
claimed_by: wfm-spell-testing-1798449536
claimed_at: 2026-12-30T07:47:10Z
---

## Question

Make a plan that damages a held opponent pay the wake cost.

## Notes

- Source: [176 Cost of waking a held opponent](176-cost-of-waking-a-held-opponent.md) (report: ../assets/176-cost-of-waking-a-held-opponent-report.md); see its Resolution.
- Scope: the rules in the Resolution, the next `POLICY_VERSION`, one ADR 0012 paragraph with the known biases, its updated focused rule and hold-chance biases, and **Wake cost** in `CONTEXT.md`. No new ADR, epoch or vintage step.
- The version stales every baseline row. This ticket does not regenerate: the one shared full regen is [223](223-regenerate-the-baselines-for-the-concentration-estimate.md). Name any test that reads committed rows and fails until then.
- The kill test: use the same helper as [204](204-keep-the-restrained-advantage-damage-out-of-the-kill-bonus.md), built in [205](205-build-the-condition-horizon.md), which blocks this ticket (`damage` alone against Hit Points, not `later`).
- Tests: the list under the Resolution's "Ticket to add".

## After the engine overhaul

Added the block on [205](205-build-the-condition-horizon.md): the kill-test helper does not exist until it is built. Take the next `POLICY_VERSION` number at build time. The regen moved to [223](223-regenerate-the-baselines-for-the-concentration-estimate.md).
