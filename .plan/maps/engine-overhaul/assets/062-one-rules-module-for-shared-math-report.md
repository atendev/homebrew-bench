# 062 decision report: one rules module for math shared by the engine and the policy

Branch `t3/one-rules-module-shared-math-2`. One commit per concept. After each consolidation the three-table equality pass (curve, panel, spells; `--fights 1 --threads 4`, fast binary against the base binary) was byte-identical. `cargo test --workspace`: 1221 pass. `bench baseline verify --sample 8 --seed 1`: 24 verified. `baseline status`: stale 0. Tests are unchanged.

## Decisions

| # | Question | Options | Choice | By |
|---|---|---|---|---|
| 1 | Where do `damage_applies` and `adjust_damage` live? | engine module; new `rules.rs` | New `bench-core/src/rules.rs`; engine and policy both call it | implementer |
| 2 | The policy's `adjust_damage` is f64 and the engine's is integer. Merge or keep both? | round the policy value; keep two functions | Two functions, `adjust_damage` (i32) and `adjust_damage_mean` (f64), over one private `scale()` that picks immune, vulnerable, resistant or normal. The policy value is never rounded (ticket Notes) | implementer |
| 3 | Band cost and band word | free functions; methods on `RangeBand` | `RangeBand::cost_to` and `RangeBand::word`; the engine, policy and live copies are gone | implementer |
| 4 | `dice_average` (policy) against `effect::dice_mean` | keep both; reuse the effect one | Policy uses `effect::dice_mean`; `dice_average` removed. Equality passes identical | implementer |
| 5 | Policy `cast_slot` | keep the re-derivation; ask `engine::cast_level_of` | Asks the engine. Delta: a known spell cast with an invalid named slot (cantrip with a slot, slot below the spell level) read as that slot before and reads as no slot now, because the engine rejects such a cast. Unknown spells and casts with no named slot read the same as before | implementer; claude and gemini seats judged minor, not worth restoring |
| 6 | `all_abilities` copies | five free helpers; `StatBlock::abilities()` | `StatBlock::abilities()` made `pub` and used by batch assumptions, batch log and the party test helper. The party helper now also walks legendary actions (test-only; fixtures unaffected) | implementer |
| 7 | `roll_recharge` order | switch to `abilities()` (traits first); keep its own chain | **Kept its own chain** (actions, traits, bonus, reactions, legendary). Recharge rolls draw from the RNG in list order, so the swap could change a seeded fight with both a recharge trait and a recharge action. Round 1 claude seat raised this as blocking; fixed in commit `rules: keep roll_recharge in its old ability order` | council (claude blocking, gemini minor), main thread fixed |
| 8 | Uncommanded-summon check | five inline copies; method | `SummonLink::is_uncommanded()` | implementer |
| 9 | Initiative rank | five inline copies; method | `EncounterState::initiative_rank(id)`, unknown ids rank last | implementer |

## Copies left alone on purpose

- Cooldown loop in `engine/turn.rs` (~line 329) and `roll_recharge`: each excludes or reorders lists on purpose (cooldowns skip traits; recharge keeps RNG order). Not the "every ability" concept.
- `sections()` in `engine/targets.rs` and the chain at `tactics/reaction.rs:362`: drop traits and legendary actions, so they answer "which entries can be taken as actions", a different question.
- `tactics/summon.rs:33`: initiative position + 1 is a lookup for the summon's insertion slot, not a rank with a last-place fallback.
- Command-kind filter in `engine/summoned.rs:22`: tests the command kind only, with no `commanded` flag, so it is not the uncommanded check.
- `uncommanded_summon` in `batch/fight.rs`: keeps its own combatant lookup and calls `is_uncommanded()` on the link.

## Audit

Round 1: claude 5 (one blocking: `roll_recharge` order; one minor: `cast_slot` delta), gemini 8 APPROVE (two minors, same two points). Fixed the first, rebutted the second with the delta above. Round 2: claude 8 APPROVE, gemini 9 APPROVE, no problems left. Minor declined: none (the cast_slot delta was rebutted, not declined).
