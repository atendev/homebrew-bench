---
id: 133
title: Build on-hit damage riders
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build 125's builds B1 to B3 vocabulary: the `extra_damage` timed-modifier rider (`from: source` marks and `from: bearer`), crit doubling, `extra_dice` reaching the rider's dice, the `weapon` and `melee_weapon` attack filters, the Hex and Hunter's Mark entries, mark-before-Action, the recast rule, and batch valuation of a mark. Follow 125's Resolution for the shape, order, tests, ADR and policy bump.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [125 On-hit damage riders: Hex, Hunter's Mark and Divine Smite](125-on-hit-damage-riders-hex-hunters-mark-and-divine-smite.md) (report: ../assets/125-on-hit-damage-riders-hex-hunters-mark-and-divine-smite-report.md) (build B1).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/build-on-hit-damage-riders-2` (from `37c5d18`), SHA: see `git log -1`. Handoff 2 of this ticket (a third would be too big). Audit rounds used: 0 (no council yet). The 125 Resolution is in `125-on-hit-damage-riders-hex-hunters-mark-and-divine-smite.md`; read it in ranges.

**Done (handoff 1 + this run, 6 commits past 9891746)**
- Handoff 1: `extra_damage` rider, `weapon`/`melee_weapon` filters, `by_spell` flag, `hit_riders` in `engine.rs`, Hex and Hunter's Mark entries in `data/spells/effects.json`, 10 tests in `engine/tests/riders.rs`.
- `tactics.rs`: recast rule in `breaks_own_concentration` (modifier/condition on a creature at 0 HP or gone no longer holds; 3 tests); `Rolls::Rider`, `mark_per_round`, `rounds_to_drop` and the `modifier_term` arm for `from: source` marks (4 tests); `bonus_marks_first` (tactics.rs, above `EscapePlan`) used by `take_turn` in `batch.rs`.
- `batch.rs` test `a_bonus_plan_that_casts_a_mark_runs_before_the_action_and_its_hit_carries_the_rider`; `riders.rs` test `hex_cast_through_the_engine_rides_on_the_casters_fire_bolt_but_a_weapon_mark_does_not`.
- Not yet run: the full `nice -n 19 cargo test` after the tactics changes (only filtered runs). Run it first; three `spell_baseline` tests fail until the regen.

**Left, in order**
1. `POLICY_VERSION` 16 -> 17 (tactics.rs:23); pinned test `the_fingerprint_carries_policy_version_15` (~4347, asserts 16) -> 17 and rename; engine 0.1.83 -> 0.1.84 in `Cargo.toml` (and `Cargo.lock` if it lists bench-core), `CHANGELOG.md` line 7 style entry.
2. Amend ADR 0012 (policy v17: mark valuation, mark-before-Action, recast rule); write ADR 0031 "On-hit damage riders" (`docs/adr/`, highest is 0030); CONTEXT.md terms "damage rider" and "mark". Code comments already cite ADR 0031.
3. One regen at the end (`nice -n 19`, `--threads 4`): curve, panel, spell baseline (`data/baseline/*.json` show engine_version 0.1.83). See `.agents/skills/homebrew-bench/SKILL.md` for the commands.
4. Council audit (`council-audit`), judging against the 125 Resolution and the ticket. Then the decision report `assets/133-build-on-hit-damage-riders-report.md` (no unslop), Timing close, resolution in the ticket (delete this section), commit, push without force, PR against `wayfinder/spell-testing-master` if the repo uses PRs, return DONE.

**Known bias to record in ADR 0031:** the mark's value counts hits against the top-priority opponent only (`ranked_opponents` first), and a Hex never moves after its target drops (ticket 094 follow-up).
