---
id: 062
title: Build target caps on spells with no effects
type: task
mode: AFK
status: closed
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

Built as decided in [Target caps on counted spells with no effects](049-target-caps-on-counted-spells-with-no-effects.md). fly now takes 1 target id at level 3, 2 at level 4, up to 7 at level 9; teleport and etherealness stay uncapped.

- **Parse rule.** `SpellEffect::raises_cap` is the single definition of a cap-raising rule: an `extra_targets` rule on an effect with no count of its own, or an index-free `extra_targets` rule on an entry with empty `effects` and `delayed`. `check_scaling`, the one-rule limit, the `target_count` requirement and `engine::target_cap` all use it. Any other index-free rule fails with a message naming the allowed case.
- **fly.** `target_count: 1` plus the index-free rule, no `upcast_clause`, agent clause "Each target gains a Fly Speed of 60 feet and can hover for the duration."
- **Docs.** ADR 0023's Upcast bullet names why teleport and etherealness stay uncapped; `spell-intake.md`, the schema doc comments and the CHANGELOG carry the form.
- **Versions.** Engine 0.1.71; policy unchanged (v10). Curve and panel baselines moved only `engine_version` (panel `effects` fingerprint too); spell-lift moved only fly's upcast rows (`not_measured` to `never_cast`) plus `engine_version` and fingerprints.
- **Tests.** Every parse refusal; fly on the stat block, live, batch and cast card paths (1 id at level 3, 2 at level 4, 0 refused, over the cap refused). 847 tests pass.
- **Audit.** Council APPROVE at round 3 (claude 9, gemini 9, gpt 9); one minor problem declined. Report: [062 decision report](../assets/062-build-target-caps-on-spells-with-no-effects-report.md).

Timing: wall 52m, active 51m, user 0s, wait 4s, blocked 0s | implement 43m, audit 7m (2 rounds) | tools 121 (6 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 151k | cost $3.33 sonnet-5-5 + $0.02 haiku-5-5
