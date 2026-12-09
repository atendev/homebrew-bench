---
id: 036
title: Counters value buffs
type: task
mode: AFK
status: open
blocked_by: [035]
claimed: true
---

## Question

Make a counter value a buff cast as the caster's own planner values it, as decided in [Counter pricing](022-counter-pricing.md). Blocked by Countered casts in the lift diagnostic.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Today a buff cast scores zero in the counter's `cast_value`, so a limited counter never denies one. This ticket values a buff cast the way the caster's planner values it. It is a policy bump, so the curve, the spell panel and the spell baseline need regeneration with `--threads 4` or lower.
- Build after [Countered casts in the lift diagnostic](035-countered-casts-in-the-lift-diagnostic.md) is merged, so `spell-lift.json` is regenerated one ticket at a time. Counter pricing itself is [Build counter pricing](034-build-counter-pricing.md).
- Decision report of the source ticket: [../assets/022-counter-pricing-report.md](../assets/022-counter-pricing-report.md).

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/counters-value-buffs-auto-mode`, implementation commit `e478fd0` (base `d5bd5e1`). Handed off at 145k context, before any audit.

Done: `cast_value` adds `cast_buff_value` (bench-core/src/tactics.rs), shared `buff_score`, tests, policy v8, engine 0.1.61, ADR 0019 bullet, CHANGELOG, CONTEXT.md, baselines regenerated at 4 threads. `cargo test --no-fail-fast`: 766 pass, 0 fail.

Baseline results: only CR 21 and 22 curve cells moved (Lich pool), by 1 or 2 wins. Spell panel and spell lift changed only in version and fingerprint fields, so no Mage or Archmage number moved.

Left, in order:
1. Council audit, round 1 (no rounds used yet). Have seats read `git diff d5bd5e1 e478fd0 -- bench-core docs CHANGELOG.md CONTEXT.md Cargo.toml` instead of pasting it.
2. Decision report at `../assets/036-counters-value-buffs-report.md`.
3. Timing close, resolution, delete this section, commit, push. No CI. PR only if the repo uses them.

Choices to record in the report (implementer): follow `plan_for` branches (modifiers only: target-borne per standing target plus caster-borne once; attack or save: caster-borne only; heal or area: none); resource cost not subtracted; zero-scored casts (no effects, temp HP, roll modifiers, self-teleport) stay uncountered; the old test using Haste as a worthless cast now uses Misty Step.

Files to read first: `git show e478fd0 -- bench-core/src/tactics.rs`, the ADR 0019 bullet.
