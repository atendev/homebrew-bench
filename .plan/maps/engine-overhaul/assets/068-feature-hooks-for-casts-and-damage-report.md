# 068 Feature hooks for casts and damage, and policy feature gates: decision report

## Decisions
1. **One registry, `engine/hooks.rs`.** Fixed hook lists and thin runners for: intercept action, granted action, granted-action check, action begin, cast committed, cast effect, hit, damage, concentration broken. The generic functions call `hooks::x`; only `hooks.rs` and the feature modules name features. Call sites use the `hooks::` path because the feature modules are glob-imported and share names (implementer).
2. **New `engine/repeat.rs`** holds the repeat grant (`repeat_ability`, `REPEAT_ABILITY_ID`, the armed check, arming on cast, clearing on broken concentration). Public paths `engine::repeat_ability` and `engine::REPEAT_ABILITY_ID` are kept through `pub use repeat::*` (implementer).
3. **`on_cast_effect` runs `[zone, summoned]`.** Zone consumes a zone effect; summoned tags the rest. `CastCtx::new` computes `zone::next_cast` once before the effect loop, as before (a second zone effect must not see the first one's cast number).
4. **`on_damage` runs `[concentration, summoned]`** in the old inline order; a hook returning true ends the generic path (summon vanish).
5. **Hit window** moved into `reaction::reconsider_hit` behind `on_hit` (not named `on_hit` because test code uses that name). `resolve_counter_spell` moved into `reaction.rs`; the `state.reactions` handshake now lives only there.
6. **`teleport_near`** is one direct call, `movement::near_after_teleport`, not a hook list. It is a rules setting of teleport itself, so `resolve_teleport` keeps one mention.
7. **Policy.** `plan_for` makes one call, `adjust_for_summons` (dismissal and repeat); `held_back` replaces the two inline uncommanded checks; `summon_bonus_plans` replaces the two bonus candidates. All sit in `tactics/summon.rs`.
8. **Left as is, outside the table:** `die_outright`'s summon vanish, the turn-start repeat arming in `repeat_save.rs:313`, and `pre_cast_spell`'s repeat touch at `cast.rs:53`. Surfaced below.
9. **Not run: formal `deslop` skill.** Written to the style baseline and read over; no comments restate code.

## Proof
- Base build (HEAD before the change) and new build, both `fast`: `baseline panel`, `baseline generate`, `baseline generate --spells`, `--fights 1 --threads 4` into scratch. `cmp`: panel (1,995,541 B), curve (4,463,723 B), lift (230,252 B) byte-identical.
- `baseline verify --sample 20`: 60 rows, 26,940 fights, 0 moved.
- `cargo test -p bench-core -p bench`: all pass (1142 lib tests). Tests unchanged.
- Live: `start ogre party=caster`, seed 1: ogre hit opens `standard-caster-05: hit by ogre (attack 22 vs AC 12), take shield?`; `respond --take` gives reaction, cast, attack_rechecked, damage; `replay` matches=true, no divergence.
- No `RULES_EPOCH` bump, no regen, no `data/baseline` file touched.

## Audit
Council auto, two seats (gpt out of quota: Copilot credits 17). Round 1: claude 8 APPROVE, gemini 8 APPROVE.
Declined minor problems:
- Planner still names `held_back` and `summon_bonus_plans` (claude): one call per concern from the planner is what the ticket asks.
- `dismissal_cost` and `repeat_gain` "outside" the summon module (claude): both already live in `tactics/summon.rs`. Rebutted.
- `pub use cast::*` narrowed (claude): it held no public item once repeat left; `repeat_ability` stays public via `repeat`.
- `repeat.rs` guard assumes the old `if spell.concentration` block (claude): the guard `concentration && repeat` is exactly the old condition.
- `cast.rs:53` mutates the grant directly (gemini): pre-existing and outside the table; surfaced.
- `on_action_begin` would mis-log with a second granted-action hook (gemini): hypothetical; one hook today.

## Files
`bench-core/src/engine.rs`, `engine/{hooks,repeat,action,attack,cast,concentration,damage,movement,reaction,resolve,summoned,zone}.rs`, `tactics.rs`, `tactics/{plan,summon}.rs`. No test module touched.
