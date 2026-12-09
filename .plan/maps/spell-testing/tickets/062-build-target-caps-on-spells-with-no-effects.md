---
id: 062
title: Build target caps on spells with no effects
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Build the decision from [Target caps on counted spells with no effects](049-target-caps-on-counted-spells-with-no-effects.md): fly gets a target cap, and an entry with no effects and no delayed effects raises its cap through an index-free `extra_targets` scaling rule.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`. Read the Resolution of 049 and its decision report (`../assets/049-target-caps-on-counted-spells-with-no-effects-report.md`) first; they set the shape.
- Parse rule: a scaling rule may name neither `effect_index` nor `delayed_index` only when its `per_slot` is `extra_targets` and the entry has empty `effects` and empty `delayed`. It needs `target_count` and counts toward the limit of one cap-raising rule. Any other index-free rule still fails, with a message that names the allowed case (spell.rs:192-195 today). `engine::target_cap` (engine.rs:1476) sums it beside the open-effect rule.
- Surfaces that show the rule: the cast card and `bench schema spell`.
- fly: `target_count: 1` plus `scaling: [{"per_slot": {"extra_targets": {"count": 1}}}]`; remove its `upcast_clause`; its agent clause reads "Each target gains a Fly Speed of 60 feet and can hover for the duration." teleport and etherealness stay uncapped.
- `spell-intake.md` writes the same form for a homebrew no-effects spell whose upcast adds targets, flagging an inferred count.
- Amend ADR 0023's Upcast bullet (no new ADR) and name why teleport and etherealness stay uncapped.
- Tests: each parse refusal, and fly on the live, batch and stat block paths: 1 id at level 3, 2 at level 4, 0 refused, over the cap refused.
- Bump the engine version, not the policy version. This is a regen ticket (spell baseline: fly's upcast rows lose their `not_measured` reason at spell_lift.rs:127-130 and are expected to read `never_cast`; the regeneration asserts fly's rows are the only rows whose status or numbers change). Do not batch it with the other regen tickets (048, 050).

## Resolution

<Filled in at close: the decision and the reason for it.>
