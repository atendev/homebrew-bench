---
id: 057
title: One effect-tree walker
type: task
mode: AFK
status: open
blocked_by: [039]
claimed: false
---

## Question

Eleven hand-written functions walk the effect tree, and they disagree about `Zone.effect`: `applies_condition`, `check_summons` and `holds_summon` skip it, while `check_dice` and `roll_modifier_path` visit it. So a summon inside a zone may slip past `check_summons`. Every new effect variant must be added in eleven places. Replace them with one traversal.

## Done when

- [ ] Before any change, a test pins what each of the eleven walkers does with a zone's inner effect.
- [ ] `Effect::children()` and `children_mut()` exist, and the walkers are folds over them. Adding a variant needs one edit to the traversal.
- [ ] `casts_in` is typed. Nothing serializes a `StatBlock` to JSON only to find its casts.
- [ ] All 116 committed spell entries and all 341 fixtures load exactly as before. The curve and spells equality passes are identical.
- [ ] The summon-inside-a-zone case has a test and a decision recorded in the report.

## Notes

- Skills: `tdd`, `codebase-design`, `deslop`, `verify-homebrew-bench`.
- Sources: Q9. Conflict C16 in [merge notes](../assets/merge-notes.md).
- Files: `effect.rs:1007-1250` (the walkers), `effect.rs:1255-1273` (`casts_in` walks serialized JSON), and in the engine `tag_summon` (1445-1471), the `add_dice`, `add_modifier` and `bind_effect` recursions (1592-1770), and 1818-1820, which serializes a `StatBlock` to call `casts_in`. After tickets 038 and 039 these sit in `engine/scaling.rs` and the engine's summon file.
- The summon-in-a-zone case: if making `check_summons` visit zones would refuse a committed entry or fixture, do not change it here. Pin today's behavior and surface a ticket.
- The row fingerprint's spell closure (ticket 012) should use the typed `casts_in`. Its results must not change: `bench baseline status --spells` still reports zero stale rows.
- Land this before spell-testing tickets that add effect variants.
- Baseline: moves no numbers. No regen.

## Resolution

