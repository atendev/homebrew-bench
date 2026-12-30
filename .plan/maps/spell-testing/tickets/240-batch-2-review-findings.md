---
id: 240
title: Fix the panel and escape review findings
type: task
mode: AFK
blocked_by: [214, 235]
claimed_by: wayfinder-master
claimed_at: 2026-12-30T13:43:12Z
---

## Question

Fix the findings of the thermo review of 235 and 214 (from reading only, unverified; check each first). No stored row should change; if one would, stop and report.

Bugs:
1. `engine/action.rs` `escape_hold` matches conditions by `source_ability`, which `resolve_condition` records only from the `RepeatSaves` rules vintage. In an older live encounter, escaping a homebrew spell's modifier keeps its conditions and maybe concentration.
2. `spell_report.rs` "reads like" line can say "the same party level and panel" and then "usually compares different panels". Add the second sentence only in the different-panel branch.

Maintainability:
3. `spell_panel.rs` is over 1000 lines: move selection and its tests to `spell_panel/select.rs`, and simplify `select` (rank, stable-sort prior members first, truncate, force a caster, order).
4. The escape target is two `Option`s (`condition`, `ability`) in `StepRequest::Escape`, `Command::Escape` and `EscapePlan`: make it one enum.
5. `source_turn_start` firing counts live in both `tactics/value.rs` and `tactics/turn_start.rs`: one helper.
6. `engine/action.rs`: "has no any condition it can escape" wording (also used for modifiers), and the unreachable "a timed modifier" fallback. `resolve.rs` has two fields on one line. Split `spell_lift.rs` stats (`Moments`, `weighted`, `leans_on`) into `spell_lift/stats.rs`.

## Notes

- Skills: `tdd`, `codebase-design`, `code-review`.
- Source: review of `47c2d2d5..41cb0220`.
