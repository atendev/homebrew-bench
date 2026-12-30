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

## Handoff

Branch `t3/build-wake-cost`, work at `b9a1be28` (parent `3685a2bd`, the diff base).

Done: the code (`bench-core/src/tactics/wake.rs`, plus area, zone, plan, hold), `POLICY_VERSION` 24, ADR 0012, **Wake cost** in `CONTEXT.md`, 7 tests in `tactics/tests/wake.rs`. Full `cargo test --no-fail-fast`: only five committed-row tests fail until 223 (`baseline_check_fails_only_…`, `spells_selector_merges_…`, `a_doctored_panel_member_…`, `the_committed_curve_is_stamped_…`, `a_panel_regen_that_picks_…`), the same count 205 named; clippy's tactics warnings look pre-existing.

Left, in order: deslop the diff, `scripts/slow-tests.sh`, council audit (no round run yet), decision report `assets/183-build-the-wake-cost-report.md`, `## Answer`, commit, push, report.

Decisions so far:
- The spec's test line "`advantage` costs less to hit than `normal`" is backwards under its own formula (a repeat save with Advantage is likelier to end the condition, so waking costs more). Built the formula; the test asserts normal < advantage < ends_on_damage.
- Magic Missile takes one target here, so the fill test uses a homebrew three-dart spell.
- `F` counts conditions only, not behavior tables, as the Resolution words it.
- "Would drop" includes `ward_holds`, as `strike_plan`'s kill test does.
- With only sleepers left, an area still catches the second one when that nets more; it pays.

Read first: ticket 176's Resolution, then `tactics/wake.rs`.
