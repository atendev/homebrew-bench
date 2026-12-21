---
id: 062
title: One rules module for math shared by the engine and the policy
type: task
mode: AFK
status: open
blocked_by: [042, 049, 053]
claimed: true
---

## Question

The policy re-implements rules the engine already has, so the planner can drift from the engine. Put each shared rule in one place that both read.

| Concept | Copies at 1177f6e |
|---|---|
| `damage_applies` | `engine.rs:3591-3598`; `tactics.rs:2927-2935` |
| `adjust_damage` | `engine.rs:3600-3606`; `tactics.rs:2937-2947` (f64) |
| Band cost | `engine.rs:2593-2602`; `tactics.rs:2958-2965` |
| `band_word` | `tactics.rs:2967`; `live.rs:1312` |
| `dice_average` | `tactics.rs:2950-2956`; `effect.rs:667` |
| `cast_slot` | `tactics.rs:2660-2667` re-derives `engine.rs:1612` and `:1773` |
| `all_abilities` | `batch.rs:435-443`; `party.rs:64`; `batch.rs:1196`; `engine.rs:3025-3029`; `engine.rs:3280-3285` |
| Uncommanded-summon check | `engine.rs:327, 579`; `tactics.rs:229, 324, 1127`; `batch.rs:946` |
| Initiative rank | five places |

## Done when

- [ ] Each concept has one implementation: a shared `rules` module, plus methods on `RangeBand`, `StatBlock::abilities()` and `SummonLink::is_uncommanded()`.
- [ ] Equality pass on all three tables after each consolidation, not only at the end.
- [ ] A canary sample passes at the end.
- [ ] Tests are unchanged and pass.

## Notes

- Skills: `tdd`, `codebase-design`, `deslop`, `verify-homebrew-bench`.
- Sources: Q10.
- Risk: policy scores feed the baseline. The policy's `adjust_damage` works in f64 and the engine's in integers. Where the two really differ, keep both behaviors behind one name and say so in the report. Do not round the policy's value to match the engine.
- Do one concept per commit, so a moved row points at its cause.
- Baseline: moves no numbers. No regen.

## Resolution


## Handoff

Branch `t3/one-rules-module-shared-math`, code commits done (8, one per concept, tip before this commit `git log -9`). Audit round 0 used.

Done, each with equality pass (curve, panel, spells, `--fights 1 --threads 4`, fast binary vs base binary) byte-identical:
`rules.rs` (damage_applies, adjust_damage, adjust_damage_mean f64 kept separate, one `scale`), `RangeBand::cost_to`, `RangeBand::word`, policy uses `effect::dice_mean` (dice_average gone), policy `cast_slot` now asks `engine::cast_level_of` (invalid cast reads as no slot), `StatBlock::abilities()` pub and used by batch assumptions/log, `roll_recharge`, party test helper, `SummonLink::is_uncommanded`, `EncounterState::initiative_rank`.
Also done: `cargo test --workspace` 1221 pass 0 fail; `bench baseline verify --sample 8 --seed 1` 24 verified; `baseline status` stale 0.

Left declined on purpose (say so in report): `engine/turn.rs` cooldown loop (~line 329) excludes traits so it stays; `engine/targets.rs sections()` and `tactics/reaction.rs:362` chains drop traits and legendary (different concept); `tactics/summon.rs:33` initiative position+1 is a different lookup; `engine/summoned.rs:22` filters command kind only; `batch/fight.rs uncommanded_summon` keeps its combatant lookup around the link method. `roll_recharge` order now traits first: data has no recharge traits, equality identical. party test helper now also walks legendary.

Left to do, in order: (1) deslop pass on `git diff wayfinder/engine-overhaul-master` (small; code written clean). (2) council-audit auto mode (claude haiku + gemini) on ticket Done-when, Notes, diff; judge round 1 against the checklist; up to five rounds. (3) Write `assets/062-one-rules-module-for-shared-math-report.md` (decisions, rejected options above, f64 vs int note: two functions share one `scale`), no unslop. (4) `wf-time.py close --slug engine-overhaul --ticket 062`, fill `## Resolution`, status closed, delete this Handoff section. (5) commit, push without force, return DONE with Decision line.

Scratch helpers (may be cleared): base binary `<scratchpad>/bench-base`, `eq.sh`, `step.sh`. Rebuild base from `wayfinder/engine-overhaul-master` if gone. Commands: `eq.sh <bin> <outdir>` runs `baseline generate --out`, `baseline panel --out`, `baseline generate --spells --panel --out`, all `--fights 1 --threads 4`.
