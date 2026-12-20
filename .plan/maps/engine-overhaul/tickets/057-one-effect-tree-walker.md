---
id: 057
title: One effect-tree walker
type: task
mode: AFK
status: closed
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

`Effect::children()`, `children_mut()` and `wrapped_mut()` now back all eleven walkers; `tag_summon` folds over `children_mut`; `add_dice`, `add_modifier` and `bind_effect` recurse through wrapper effects only. Zones are visited by every walker, so a summon inside a zone is checked, tagged and bound like one inside an area. `casts_in` is typed (`Effect::casts`, `StatBlock::casts`), and the row fingerprint closure uses it. Curve and spells tables are byte-identical before and after, `status --spells` stale 0. Report: [report](../assets/057-one-effect-tree-walker-report.md). Surfaced: summon-in-zone engine behavior; nested-effect binding gap.

Timing: wall 22m, active 22m, user 0s, wait 0s, blocked 0s | implement 20m, audit 1m (1 round) | tools 52 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 143k | cost $1.94 sonnet-5-5 + $0.01 haiku-5-5
