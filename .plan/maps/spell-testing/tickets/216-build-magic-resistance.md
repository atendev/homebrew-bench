---
id: 216
title: Build Magic Resistance
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build the `magic_resistance` trait as decided in [188](188-legendary-resistance-and-magic-resistance.md): the effect, `magical_effect`, the carried origin, the planner, loader checks, ADR and glossary text, and the intake rule in the homebrew-bench skill.

Synthetic tests:

- a spell, its repeat save and its zone get Advantage;
- a breath, a stat block aura and a concentration save do not;
- Disadvantage cancels;
- Greater beats an automatic failure and makes spell attacks miss;
- an older save with a zone and a repeat save in progress, which has no stored origin, rolls as before.

No fixture changes.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: the Resolution of [188](188-legendary-resistance-and-magic-resistance.md) (report: ../assets/188-legendary-resistance-and-magic-resistance-report.md).
- No vintage step and no epoch bump. Run `bench baseline verify --sample 40 --threads 4`.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/magic-resistance-auto-mode-1` (holds d96eed1e plus later wip commits), cut from `wayfinder/spell-testing-master`.

Done: loader checks, synthetic tests, ADR 0005, CONTEXT terms, intake rule, engine 0.1.114, deslop. `cargo test` green before the last commit (1417 lib); the added Counterspell test passes alone. `bench baseline verify --sample 40` OK (120 rows, 0 moved). Slow feature tests OK.

Audit round 1 done (next is round 2). claude APPROVE 8, gemini DISAPPROVE 7. gpt skipped (Copilot credits 17).

Left, in order:
1. gemini blocking: repeat abilities (`engine/repeat.rs` `repeat_ability`, synthetic entry in `tactics/summon.rs:~218`) hold spell effects with no `Effect::Cast`, so `Magic::of` gives None. Planner (and check the engine action path) must read Spell for a repeated spell. `magical_effect: true` alone gives Other and misses `spell_attacks_miss`. Add a test.
2. gemini minor: `a_concentration_save_is_not_against_magic` pushes `greater()` after `advantage()`; `magic_resistance()` finds the first. Use greater only, and spell damage.
3. gemini minor: spell `on_end` effects read as Other, not Spell (`resolve.rs:~200` keeps `source_spell` only with `on_turn_start`). Fix or decline.
4. claude minor, rebut: `zone_repick` hard-codes Spell; only held spell zones reach it (trait auras refuse `hold`). Its doc-comment and Counterspell findings are fixed.
5. `cargo test`, `scripts/slow-tests.sh` (was still running), round 2, report, timing close, resolution, push, PR to `wayfinder/spell-testing-master`.

Read first: this ticket, ticket 188 Magic Resistance part, `bench-core/src/engine/tests/magic_resistance.rs`.
