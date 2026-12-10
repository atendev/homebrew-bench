---
id: 062
title: Build target caps on spells with no effects
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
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

## Handoff

Branch `t3/spell-target-caps-auto-mode`, SHA 9e0c5f5 (build commit, engine 0.1.71). Audit round used: 0 (council not yet dispatched).

Done:
- `SpellEffect::raises_cap` (spell.rs) plus `check_scaling` and `check_target_count` accept an index-free `extra_targets` rule only on an entry with empty `effects` and `delayed`; `engine::target_cap` uses `raises_cap`. Other index-free rules fail with a message naming the case.
- fly entry in `data/spells/effects.json`: `target_count: 1`, index-free scaling rule, no `upcast_clause`, "Each target gains..." clause. teleport and etherealness uncapped (tested).
- ADR 0023 Upcast bullet amended, `spell-intake.md`, CHANGELOG, Cargo.toml 0.1.71.
- Tests: spell.rs (parse refusals, fly cap 1/2/7, SRD caps), engine.rs stat block path, live.rs live path, batch.rs plan path, cast_card.rs card. Full `cargo test --workspace` passed (847).
- Curve, panel and spell baselines regenerated with `--threads 4`: curve and panel moved only `engine_version` (panel `effects` fingerprint too); spell-lift moved only fly's upcast rows (`not_measured` to `never_cast`) plus engine_version and fingerprints.

Left, in order:
1. Run the council audit (round 1) on the ticket question, its Done-when notes, map Notes and the diff `git diff master...HEAD` (save to a file for the brief). Context-check at each round.
2. Fix problems, up to five rounds total.
3. Write the decision report to `.plan/maps/spell-testing/assets/062-build-target-caps-on-spells-with-no-effects-report.md` (no unslop), the Resolution in this ticket (remove this Handoff section), run the Timing close (`wf-time.py close --slug spell-testing --ticket 062 --name 'Build target caps on spells with no effects' --ticket-file <this file>`), commit.
4. Push (no force), open a PR against `wayfinder/spell-testing-master`, link it, return DONE.

Surfaced so far: none. Do not edit map.md.
Read first: bench-core/src/spell.rs (raises_cap, check_scaling), engine.rs target_cap, the 049 report.
