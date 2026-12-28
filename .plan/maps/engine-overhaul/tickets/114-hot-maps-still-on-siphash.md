---
id: 114
title: "Hot maps still on SipHash: Combatant.ranges, Resources and stat-block maps"
type: task
mode: AFK
blocked_by: [109]
claimed_by: wfm-engine-overhaul-1798397002
claimed_at: 2026-12-28T07:31:06Z
---

## Question

Ticket 036 moved the `Ctx` maps to `rustc-hash` and left `Combatant.ranges`, `Resources` and the stat-block maps on the default SipHash, because they are public serde types and the valuation cache alone beat the 1.5x target by about 4x. Re-profile with samply (ticket 109) and decide whether any of them still shows. If one does, switch it to `rustc-hash` without changing its serde form.

## Done when

- [x] The ticket 109 profile is read, and the report says which of these maps show and which do not.
- [x] Each map that shows moves to `rustc-hash`, with its serialized form unchanged. A map that does not show stays, with the reason.
- [x] Equality pass on the curve, panel and spells tables (`cmp` identical, as in ticket 036). One moved row means stop.
- [x] Tests pass, and `bench baseline status` shows 0 stale after.

## Notes

- Source: surfaced by [Policy valuation cache and hot maps](036-policy-valuation-cache-and-hot-maps.md). Report: `assets/036-policy-valuation-cache-and-hot-maps-report.md`.
- Skills: `verify-homebrew-bench`, `deslop`.
- Blocked by 109 so the choice rests on a sampling profile, not guesses.
- Baseline: should move no numbers. No regen.

## Answer

`Combatant.ranges`, `Resources`, `StatBlock.saving_throws`, `StatBlock.speeds` and the embedded spell catalog now use `rustc-hash` through `bench_core::FastMap`. Each showed in ticket 109's profile. `StatBlock.skills` had no sample and stays on SipHash. The catalog is not in the title, but it was the largest SipHash user (decided in auto mode).

The serialized form is the same, the three tables are byte-identical and no row is stale. Bane and curve runs are about 3 to 4% faster (medians of five runs).

See the [decision report](../assets/114-hot-maps-still-on-siphash-report.md).
