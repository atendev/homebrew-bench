---
id: 133
title: "Which nested effects should an upcast rule grow?"
type: grilling
mode: HITL
blocked_by: []
claimed_by: bff6799d-a941-45e9-98a2-46125841235a
claimed_at: 2026-12-27T18:46:04Z
---

## Question

A typed `extra_dice` rule can also grow nested dice of another damage type. Which nested effects should an upcast rule grow?

## Notes

Source: the [ticket 103 report](../assets/103-bind-and-scale-effects-nested-in-on-hit-failure-and-end-lists-report.md). Skills: `grilling`, `domain-modeling`.

## Answer

An upcast rule keeps reaching every effect nested below the one it names. A damage type on an `extra_dice` rule becomes a strict filter: the rule grows only dice of that type, at any depth. All choices below were decided in auto mode. Nothing is built here; the build is the surfaced ticket "Make a typed upcast rule grow only its own damage type".

**What grows**

1. **Typed `extra_dice`.** In each effect it visits, the rule grows the first damage entry of its type, if the die size matches. The fallback to the first entry of another type goes, in the named effect as well as in nested ones. This covers attack and save damage, `repeat_damage`, and a `damage` effect with its `plus` entries. (decided in auto mode)
2. **Typed rules never grow healing or Temporary Hit Points**, which have no damage type. (decided in auto mode)
3. **Untyped `extra_dice`** still grows every effect whose first damage entry, healing or Temporary Hit Points has the rule's die size. This is what "all the damage increases" needs. To reach a later entry, or to leave nested healing alone, the author names the type. (decided in auto mode)
4. **A heal with no dice** gains the rule's dice only when it is the named effect, directly or through its area or zone. Today a nested flat heal gains them too, whatever their size. (decided in auto mode)
5. **`extra_modifier`** keeps its reach: healing, Temporary Hit Points and the first damage entry of every effect it visits. **`extra_targets`** still does not enter nested lists. (decided in auto mode)
   The extra-damage rider of a timed modifier keeps today's behavior: a typed rule needs its type, an untyped rule needs only its die size, and `extra_modifier` does not reach it.
6. **Text that no rule can express**, such as landing and nested fire dice of one size where only one grows, goes in `upcast_clause` with no rule for the same text. No new field until a real spell needs one. (decided in auto mode)

**What the loader refuses**

7. `check_scaling` tries each `extra_dice` and `extra_modifier` rule once, one step up, on a fresh copy of its effect, immediate or delayed. It refuses a rule that grows nothing. The error names the die and type, or the amount, and points to `damage_type` or `upcast_clause`. (decided in auto mode)
8. `check_target_count` stops applying dice and modifier rules, and still applies `extra_targets` and `extra_effects`. It runs on the spells stored in a save, under the current rules, so a strict dice rule there would refuse old saves. (decided in auto mode)

**Old saves and reference data**

9. One new rules vintage step covers points 1, 2 and 4. Saves below it keep today's growth. Code that scales a cast inside a running encounter must use the encounter's vintage. Today `cast_effects`, `cast_delayed` and `bound_cast_effects` always use the current one. Through them `check_target_cap` would refuse an old save's upcast, and target selection, pre-casts, reactions, the tactics planner and the cast card would misread it. (decided in auto mode)
10. `RULES_EPOCH` stays if the build shows that every catalog spell, at every castable level, delayed effects included, scales the same under the old and new step, and that no baseline row uses a homebrew spell. Otherwise it is bumped. (decided in auto mode)
11. The build commit amends ADRs 0014, 0032 and 0035, the Upcast entry in `CONTEXT.md` and the spell intake guide. They describe what the engine does, so they stay as they are until then. No new ADR. (decided in auto mode)

**Why.** A named type is the author's own words, and the fallback overrides them: "1d6 fire" on an attack that nests a 1d6 poison save grows the poison as well. No catalog spell is affected. Only flame-strike and ice-storm have typed rules, each names a type its effect deals, and no scaled catalog effect nests dice.

**Excluded.** Growing only the shallowest match, or refusing an untyped rule with several matches: both break "all the damage increases". Keeping the fallback in the named effect only: it still grows the wrong type. A path or `nested: false` field, or a type on `extra_modifier`: no spell needs one.

Report: [133 report](../assets/133-which-nested-effects-should-an-upcast-rule-grow-report.md).
