---
id: 087
title: Build the no-action modifier and Stinking Cloud
type: task
mode: AFK
status: open
blocked_by: [086]
claimed: true
---

## Question

Build the timed-modifier target `actions` with change `none` (no action, bonus action or extra action; movement, Reactions and concentration unaffected), the Condition `while` key (modifiers that apply only when the condition lands and end with it), the planner constant 0.75 (a condition and its `while` modifiers take the largest factor, not the sum), and the Stinking Cloud entry (`start_turn`, Poisoned until the end of the current turn with `while: [actions none]`). The loader refuses `none` on any other target.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [080 Persistent zone and aura spells](080-persistent-zone-and-aura-spells.md) (decision and build list in its Resolution).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/087-no-action-stinking-cloud-b` (cut from 2ce1392; not yet pushed). Audit round: 0 (no council run yet). Base for diffs: `5049e33`.

**Done:** all code, tests, docs (CONTEXT.md, ADR 0034, CHANGELOG, batch-mode.md), engine 0.1.87, deslop, spell baseline regen (1 new `stinking-cloud` row, 453 reused). Full `cargo test` passes under the heavy-job lock. Policy stays v18, `RULES_EPOCH` 1: `NO_ACTION_FACTOR` is a plain const outside `PolicyConstants`, and no earlier entry uses `actions` or `while`, so status showed only the one missing row.

**Left, in order:**
1. `scripts/slow-tests.sh`; name any new entry.
2. Council audit (5 rounds max).
3. Report to `.plan/maps/spell-testing/assets/087-build-the-no-action-modifier-and-stinking-cloud-report.md`.
4. Timing close, resolution in this file, delete this section, commit, push, PR against `wayfinder/spell-testing-master`, link it.

**Notes for report:** shell guard held one effects.json rewrite, approved by the user. A gassed uncommanded summon's batch Dodge is refused and logs "dodge failed" (accurate, left as is). Legendary actions unaffected. `spell_lift` row for Stinking Cloud is the only data change.

**Read first:** the diff `git diff 5049e33 -- bench-core data/spells/effects.json`, `docs/adr/0034-no-action-modifier-and-while.md`.
