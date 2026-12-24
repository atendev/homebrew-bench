---
id: 169
title: Build turn-start modifiers and the forced Dodge
type: task
mode: AFK
status: open
blocked_by: [158, 168]
claimed: true
---

## Question

Build the `turn_start` modifier with `on_turn_start` and the `forced_dodge` effect, per 120's Resolution. Test turn-start spell damage against a `spell_damage` mark.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [120 Bestow Curse choice](120-bestow-curse-choice-of-curses.md), Resolution.
- No regen: edits no entry and leaves `POLICY_VERSION` and `RULES_EPOCH` alone. Check with `bench baseline status` and `bench baseline verify --sample N`; stop and ask if either shows a moved row.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/turn-start-modifiers-forced-dodge`, code at e8b8230b (not pushed, no PR).

Done: build per 120 (`engine/turn_start.rs`, `tactics/turn_start.rs`, validation in `effect.rs` `check_turn_start`, forced Dodge benefit in `engine/rolls.rs`), tests in `engine/tests/turn_start.rs` and `tactics/tests/debuffs.rs`, ADRs 0005/0012/0031, intake text, CHANGELOG, engine 0.1.98. Full `cargo test` passed. `baseline status` ok, `verify --sample 20`: no moved row. CONTEXT.md entries already existed.

Left, in order:
1. `scripts/slow-tests.sh` (started, stopped unfinished; runs over 10 min, use background).
2. `deslop` against `wayfinder/spell-testing-master`, then `council-audit` from round 1 (no round run yet).
3. Decision report to `assets/169-build-turn-start-modifiers-and-the-forced-dodge-report.md`, Timing close, Resolution, push, PR against `wayfinder/spell-testing-master`, link it, DONE.

Judgement calls for the report: a flyer with no walk speed keeps the Dodge benefit; a skipped turn clears the dodge; turn-start binding is added to the pre-NestedBinding arm of `cast_children_mut`; turn-start damage is not credited to the spell in tallies (check whether the Bestow Curse entry ticket needs `source_spell` on those events).

Read first: this ticket, 120's Resolution, `git diff wayfinder/spell-testing-master...HEAD --stat`.
