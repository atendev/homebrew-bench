---
id: 069
title: Build distance on spell-cast triggers
type: task
mode: AFK
status: closed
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

Built as 068 decided, engine 0.1.67. `ReactionTrigger::SpellCast` carries an optional `within_feet` (`Option<u32>`, left out when absent, so existing entries round-trip unchanged). `check_trigger` refuses 0 at load. `spell_cast_windows` drops each option out of range, through `spell_cast_in_range`, before the ready-option check: 5 or less needs engagement on either side (`within_5_feet`), longer or absent reads as anywhere. The JSON schema is derived, so `bench schema monster` shows the key. ADR 0019 (a "Distance, as built" bullet), ADR 0017, ADR 0005, CONTEXT.md, the batch-mode and spell-intake copy rule, the live-mode line and the CHANGELOG are updated. Tests cover engaged and unengaged 5-foot windows, the mixed 60-plus-5 case, a 60-foot, a 6-foot and an absent key opening unengaged, and the loader refusing 0, negative and fractional values. The policy version and the fingerprints stay. The version bump made the baselines read stale, so the curve, spell panel and spell lift were regenerated and changed only in `engine_version`. Council APPROVE in round 1 (claude 8, gemini 10, gpt 8). Decision report: [../assets/069-build-distance-on-spell-cast-triggers-report.md](../assets/069-build-distance-on-spell-cast-triggers-report.md).

Timing: wall 1h06m, active 1h06m, user 0s, wait 1s, blocked 0s | implement 1h02m, audit 3m (1 round) | tools 78 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 142k | cost $2.09 sonnet-5-5 + $0.01 haiku-5-5
