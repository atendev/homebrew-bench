---
type: task
blocked_by: []
claimed_by: bff6799d-a941-45e9-98a2-46125841235a
claimed_at: 2026-12-27T18:55:17Z
---

# Make a typed upcast rule grow only its own damage type

## Question

Implement the 11 points of the answer in [ticket 133](133-which-nested-effects-should-an-upcast-rule-grow.md).

## Done when

- [x] A typed rule skips other types, healing and Temporary Hit Points, in the named effect, nested effects, `plus` and `repeat_damage`. Tests pin each.
- [x] An untyped rule still grows every match. A nested heal with no dice is left alone, and a named one still gains dice.
- [x] `add_modifier` reports whether it reached anything, and `check_scaling` refuses a dice or modifier rule that grows nothing, immediate or delayed. Every catalog spell passes.
- [x] An older save whose stored spell has `target_count` and a rule naming an absent type still loads, and its upcast scales the old way. The same entry as a new file is refused.
- [x] Every caller that scales a cast in a running encounter passes its vintage: `check_target_cap`, `engine/pre_cast.rs`, `engine/targets.rs`, `engine/reaction.rs`, the planner in `tactics/` and `cast_card.rs`.
- [x] A test compares every catalog spell at every castable level under the old and new vintage, delayed effects included. No difference, or `RULES_EPOCH` is bumped.
- [x] ADRs 0014, 0032 and 0035, `CONTEXT.md` and the spell intake guide match the new rule.

## Notes

- Source: the [ticket 133 report](../assets/133-which-nested-effects-should-an-upcast-rule-grow-report.md).
- Skills: `tdd`, `verify-homebrew-bench`, `deslop`, `domain-modeling`.

## Answer

Built as ticket 133 decided. A new rules vintage step, `TypedUpcast`, makes a typed `extra_dice` rule grow only dice of its type, and leaves a nested heal with no dice alone. Older saves keep the old growth. A new spell whose dice or modifier rule grows nothing is refused. Every catalog spell scales the same at every level under both steps, so `RULES_EPOCH` stays and no baseline row went stale.

Excluded: nothing from the ticket's list.

Report: [134 report](../assets/134-make-a-typed-upcast-rule-grow-only-its-own-damage-type-report.md).
