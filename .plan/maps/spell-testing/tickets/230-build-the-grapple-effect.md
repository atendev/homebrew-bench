---
id: 230
title: Build the grapple effect
type: task
mode: AFK
blocked_by: [182]
claimed_by: wayfinder-master
claimed_at: 2026-12-30T10:31:45Z
---

## Question

Build the `grapple` effect as 182 decided: the effect, the loader checks, the instance mark, landing and ending, the Escape step's Disadvantage, the planner, the `Grapples` feature, the ADR 0005 bullets and the skill's intake text. No fixture changes and no regen.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [182 Grapples landed by attacks](182-grapples-landed-by-attacks.md) (Answer; report: ../assets/182-grapples-landed-by-attacks-report.md).

## Handoff

Branch `t3/build-grapple-effect`, the `wip:` commit holding this note. No push, no council round yet (last round 0), no user answers, nothing declined. Nothing has been compiled or tested.

Done:
- `effect.rs`: `Grapple` (`conditions()`, `check()`), `Effect::Grapple`, `holds_grapple`, `check_grapples`, `Escape.disadvantage`. Loader calls in `stat_block.rs` and `spell.rs`.
- `ConditionInstance.grapple` / `GrappleMark`; new literal fields filled by a syntax script.
- `engine/grapple.rs`: landing and ending; hooked into attack, resolve, teleport, step, override, remove. Escape ends the unit and rolls two d20s.
- `Feature::Grapples`.

Left, in order:
1. `cargo test --workspace --no-run` under the heavy-job lock; fix errors (exhaustive `Effect` matches, imports, missed literals).
2. Planner: `Effect::Grapple` in `tactics/hold.rs` `roll_parts` and `tactics/value.rs` `effect_value` (run `g.conditions()` through `condition_value`, max control and later; 0 when `engine::grapple_refusal` with `footing.ability`); Multiattack counts it once per target (keep the grapple share in `Value`, subtract the overlap in `multiattack_value`, including `count`); `tactics/resist.rs` `takes_out`. `choose_escape`: for a marked grapple remove every instance with the mark, factor = largest among them, success squared with `disadvantage`.
3. Tests listed in 182's "Tickets to add" item 1.
4. ADR 0005 bullet (and fix the older size-limit bullet), skill intake text, schema files if a test names them.
5. `bench baseline verify --sample 40 --threads 4` once no regen runs; `scripts/slow-tests.sh`.
6. Deslop, council, decision report.

Read first: 182's Answer, `engine/grapple.rs`, `tactics/hold.rs:38-130`.
