---
id: 069
title: Build distance on spell-cast triggers
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Build the decision from [Distance on spell-cast triggers](068-distance-on-spell-cast-triggers.md): `spell_cast` gains an optional `within_feet`, read through ADR 0017, and the engine filters each spell-cast reaction option by it when it lists windows.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Read the Resolution of 068 first ("The key", "Per option, read once", "Versions", "Intake", "Live mode", "Delivery"), then its decision report: [../assets/068-distance-on-spell-cast-triggers-report.md](../assets/068-distance-on-spell-cast-triggers-report.md).
- Scope, as 068's Delivery names it: the key on `ReactionTrigger::SpellCast`, the loader refusal of 0, the JSON schema, the filter in `spell_cast_windows`, the ADR 0019, ADR 0017, ADR 0005 and CONTEXT.md updates, the homebrew intake docs (the copy rule), the live-mode docs line, and an engine version bump.
- Not a regen ticket: no shipped entry uses the key, so the policy version and the fingerprints stay. Check with `bench baseline status` that no baseline reads stale.
- Independent of [Build spell-cast reaction effect pricing](067-build-spell-cast-reaction-effect-pricing.md). The two edit different code, but both bump the engine version, so resolve the CHANGELOG by keeping both lines.

## Resolution

<Filled in at close: the decision and the reason for it.>
