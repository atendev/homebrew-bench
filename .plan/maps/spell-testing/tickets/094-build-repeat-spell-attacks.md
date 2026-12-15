---
id: 094
title: Build repeat spell attacks
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build the repeat grant from 081: on its later turns (never the cast turn) while the spell lasts, the caster gets a Bonus Action that repeats the entry's listed effects at the cast level, with the same scaling and target cap, no engagement check, unavailable once the caster is down. Migrate Spiritual Weapon and Arcane Hand (agent clauses today) and add Arcane Sword and Conjure Fey (Frightened rider repeats too). Batch scores the repeat as expected damage and control and takes it when it beats every other Bonus Action plan; casting is valued as cast-turn effects plus the repeat's value over the buff horizon. Repeat damage is credited to the cast.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [081 Summon and conjure spells](081-summon-and-conjure-spells.md) (decision and build list in its Resolution).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.
- Include a diff of the moved baseline rows in the resolution. Independent of 091 to 093.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/repeat-spell-attacks-auto-mode`, tag `wfm-spell-testing-094-1797223462`. Council round 0 run (none yet). Versions to use: engine 0.1.83, policy v16, ADR 0030 (0029 and 0.1.82 are reserved by 098).

**Done:** commit 1 added `SpellEffect.repeat: bool` and `check_repeat` in `bench-core/src/spell.rs` (concentration only, attack and saving_throw effects only), with tests. WIP commit adds `Combatant.repeat: Option<RepeatGrant{spell_id, level, armed}>` in `encounter.rs` (constructors updated) and `bench-core/src/engine/tests/repeat.rs` (8 failing tests, registered in `engine.rs` tests mod). The tree does not build yet: the tests need `repeat_ability`.

**Left, in order:**
1. `engine.rs`: `pub fn repeat_ability(state, actor_id) -> Option<AbilityEntry>` (id `repeat`, effects from `cast_effects(spell, grant.level, Some(block))`). In `resolve_action`, when `action_id == "repeat"` and a grant exists, use it as the Bonus ability: refuse if not `armed` ("repeat starts on a later turn"), run `check_target_cap`, push a `repeat` event "X repeats <spell>" first. In `commit_cast` set the grant (`armed = active_turn != actor`) after concentration is set; `pre_cast_spell` arms it; `finish_turn` arms the ending combatant's grant; `break_concentration` clears it.
2. `tactics.rs`: `repeat_plan` in `choose` for `Section::Bonus` (call `plan_for_inner` on the synthetic ability with no engagement or move: skip `needs_engaged` movement), action_id `repeat`. Add the repeat's per-round value over `summon_rounds` to a cast of a `repeat` spell, and to `dismissal_cost` when a new concentration cast would end a grant. Bump `POLICY_VERSION` to 16 (and the test at line ~4204).
3. `batch.rs` `tally_casts`: a `repeat` event sets `current` to its spell (no new cast count) so damage credits the cast. `digest.rs`: show the grant.
4. Data: `spiritual-weapon` and `arcane-hand` get `repeat: true` and lose the repeat agent clause; add `arcane-sword` (L7, 4d12 force, no scaling) and `conjure-fey` (L6, 3d12 psychic +1d12/level, Frightened `until_end_of_next_turn` on hit, note the approximation). Check `scripts/check-spell-effects.py`.
5. ADR 0030, CONTEXT.md, CHANGELOG, version 0.1.83. Regenerate the spell baseline once with `--threads 4`, put the moved-row diff in the Resolution. Then council audit, decision report, push, PR.

Read first: ticket 081 Resolution, `engine.rs` lines 290-330 and 340-430, `tactics.rs` 1020-1100.
