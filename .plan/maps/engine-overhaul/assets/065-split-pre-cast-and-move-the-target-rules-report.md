# Decision report: 065 split pre_cast and move the target rules

Branch `t3/split-pre-cast-target-rules-2`. Council: two seats (claude haiku, gemini-4-neon), auto mode, three rounds. Final: APPROVE, claude 8, gemini 9.

| # | Question | Options | Choice | Who |
|---|---|---|---|---|
| 1 | Where does the pre-cast declaration, start and carried state go? | keep in `pre_cast.rs`; new `engine/pre_cast.rs` | `engine/pre_cast.rs` holds `Declaration`, `lasts`, `ready`, `inner`, `carried`; `pre_cast.rs` keeps `PreCast`, `cast`, `targets` (the policy) and re-exports `lasts`, `Declaration` | implementer |
| 2 | Where do `TargetCount`, `rules_out`, `check_action_targets` go? | stay in `cast_card.rs`; `engine/targets.rs` | `engine/targets.rs`, with `block_of` and the card's `sections` helper | implementer |
| 3 | How does `spell.rs` stop calling `engine::cast_effects`? | pass a closure; move the scaling down | scaling moves to `spell/scaling.rs` (returns `Result<_, String>`), `engine/scaling.rs` wraps it | implementer |
| 4 | Which `sections` does `check_action_targets` use? | `stat_block::sections` (adds traits, legendary); the card's private one (actions, bonus, reactions) | the card's, as the base did (base `cast_card.rs:104`, `:329`). Round 1 caught the first move using the wrong one; fixed in 065098cc | council claude seat (found), implementer (fixed) |
| 5 | Evidence for a live `--pre-cast` start | tests only; CLI before/after | CLI before/after: `heroes-feast` start on `standard-caster-12` byte-identical, id normalised; error paths (bless, shield-of-faith, foresight) identical | council gemini seat (asked), implementer |
| 6 | Redundant imports in `engine/pre_cast.rs` | leave; drop | dropped `ModifierBearer`, `ModifierChange` (engine glob already provides them) | deslop |

## Evidence

- Cycles: no `engine.rs` or `engine/*.rs` import of `cast_card` or `crate::pre_cast`; `spell.rs` has no engine import (only `spell/tests.rs` uses it).
- Equality: curve, panel, spells `--full --fights 1 --threads 4` byte-identical before/after; `bench spell fireball` identical; `baseline status` 0 stale.
- Tests: workspace 1220 pass, 0 fail. Moved tests keep their names.

## Audit

- Round 1: claude 6 (blocking `sections`, fixed; minor spell.rs equivalence, rebutted), gemini 6 (stale diff, answered; blocking no live evidence, fixed).
- Round 2: gemini APPROVE 9. Claude DISAPPROVE 6, re-raised `sections` from a partial diff; rebutted with base line numbers.
- Round 3: claude APPROVE 8.

## Declined minor problems (3)

- Move the two `TargetCount` tests from `cast_card.rs` to `engine/targets.rs` (gemini, r1): they test the card's display, so they stay.
- `sections` shares a name with `stat_block::sections` (claude, r2): the base had the same name in `cast_card.rs`; different modules.
- Imports of `targets.rs` outside the read range (claude, r3): it compiles and tests pass.
