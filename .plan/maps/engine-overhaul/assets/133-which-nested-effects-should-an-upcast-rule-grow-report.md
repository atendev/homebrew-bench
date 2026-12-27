# 133 report: which nested effects an upcast rule grows

Decision: a typed `extra_dice` rule grows only dice of its type, at any depth. An untyped rule still grows every match. The [ticket](../tickets/133-which-nested-effects-should-an-upcast-rule-grow.md) has the full text. No code changed.

## Decisions

All were made by the grilling stand-in (opus) in auto mode, over two rounds. None was marked "needs the user".

| Question | Options | Choice |
|---|---|---|
| Typed rule | keep the fallback; strict everywhere; strict only when nested | strict everywhere |
| Typed rule and healing or Temporary Hit Points | grow; never | never |
| Untyped rule | every match; shallowest match; refuse when several match | every match |
| Nested heal with no dice | gains the rule's dice (today); only when it is the named effect | only when named (raised by the stand-in) |
| Landing and nested dice of one type and size, only one grows | `upcast_clause`; a new field | `upcast_clause` |
| `extra_modifier` | every nested effect; named effect only; add a type | every nested effect |
| Untyped rule on an effect with several entries | first entry only; first entry with the die | first entry only |
| Where a rule that grows nothing is refused | `check_target_count` (today, only with `target_count`); `check_scaling` | `check_scaling`, for new files and the catalog |
| `extra_modifier` that reaches nothing | separate ticket; same build | same build |
| Old saves | new vintage step; none | one new step, epoch kept if the comparison is clean |
| Records | amend now; amend in the build commit | in the build commit |

## Evidence

- `add_own_dice` (`bench-core/src/spell/scaling.rs`) falls back with `position(..).unwrap_or(0)`, and gives a heal with no dice the rule's dice of any size.
- A script over `data/spells/effects.json` listed every scaling rule. The typed ones are flame-strike (fire, radiant) and ice-storm (bludgeoning). The scaled dice effects that nest anything are conjure-fey (a condition) and thunderwave (a push). The one `extra_modifier` rule is on heal, a plain heal.
- SRD wording: Searing Smite says "All the damage increases by 1d6", Acid Arrow "The damage (both initial and later) increases by 1d4".
- Loading a save runs `checked_homebrew`, `check_homebrew_list`, `check_target_count`, then `scaled_effects` under `RulesVintage::CURRENT` (`bench-core/src/spell.rs`). `check_scaling` runs only from `SpellEffect::parse`.

## Surfaced: Make a typed upcast rule grow only its own damage type (task, no blockers)

Implements the 11 points of the ticket. Done when:

- [ ] A typed rule skips other types, healing and Temporary Hit Points, in the named effect, nested effects, `plus` and `repeat_damage`. Tests pin each.
- [ ] An untyped rule still grows every match. A nested heal with no dice is left alone, and a named one still gains dice.
- [ ] `add_modifier` reports whether it reached anything, and `check_scaling` refuses a dice or modifier rule that grows nothing, immediate or delayed. Every catalog spell passes.
- [ ] An older save whose stored spell has `target_count` and a rule naming an absent type still loads, and its upcast scales the old way. The same entry as a new file is refused.
- [ ] Every caller that scales a cast in a running encounter passes its vintage: `check_target_cap`, `engine/pre_cast.rs`, `engine/targets.rs`, `engine/reaction.rs`, the planner in `tactics/` and `cast_card.rs`.
- [ ] A test compares every catalog spell at every castable level under the old and new vintage, delayed effects included. No difference, or `RULES_EPOCH` is bumped.
- [ ] ADRs 0014, 0032 and 0035, `CONTEXT.md` and the spell intake guide match the new rule.

## Audit

COUNCIL APPROVE, round 1: claude (claude-opus-5-6) 8, gemini (gemini-4-neon) 9. The gpt seat was skipped: Copilot credits 17, at or under 20.

Both minor problems came from the claude seat, and both are fixed:

- Cast-time code also scales under the current vintage (`check_target_cap`). Checked with grep, which found more callers. Point 9 and the build list now name them.
- The answer left out the timed extra-damage rider. It now says the rider keeps today's behavior.

Declined: none. Tests were not run, because no code changed.
