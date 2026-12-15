---
id: 100
title: Build caster-turn zone moments
type: task
mode: AFK
status: open
blocked_by: [084]
claimed: true
---

## Question

Build the caster-turn zone pieces from 082: the moments `source_start_turn` and `source_end_turn` (fire on the zone caster's turn), `turns: [N...]` (the caster's Nth turn of the spell, cast turn is 1), `pick: N` (at most N members, opponents only), one shared roster per cast for several zones in one entry, the `break_concentration` effect (allowed in `on_failure` and in zones, through the existing concentration-end path), loader checks and schema.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [082 Barrier, cage and terrain spells](082-barrier-cage-and-terrain-spells.md) (decision and build list in its Resolution).
- Not a regen ticket: no shipped entry uses it yet.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/caster-turn-zone-moments-auto`, base SHA 1a97a83 (before this section's commit). Tag `wfm-spell-testing-100-1797223462`. Audit round so far: 0 (council not yet run).

**Done (committed, 860 bench-core tests and the full workspace pass):**
- `effect.rs`: `ZoneMoment::SourceStartTurn/SourceEndTurn` (+`is_source`), `ZoneEffect.turns: Vec<u32>`, `ZoneEffect.pick: Option<u32>`, `Effect::BreakConcentration` (unit variant, JSON `"break_concentration"`), loader checks `check_zones` (turns need a source moment, no 0, pick not 0) and `check_breaks` (only in `on_failure` or as a zone's effect), wired in `spell.rs` and `stat_block.rs`.
- `encounter.rs`: `ZoneInstance.cast`, `ZoneInstance.source_turn` (both serde default).
- `engine/zone.rs`: `next_cast`, `register(..., cast, ...)`, `picked` (in `fire`), `fire_source_turn` (counts caster turn at start, fires roster in initiative order, skips downed caster), `command` now acts on every zone of one cast and still refuses a spell id spanning two casts.
- `engine.rs`: `BreakConcentration` arm, `commit_cast` passes `cast`, `finish_turn`/`start_next_turn` call `fire_source_turn`. `tactics.rs`: `BreakConcentration` is worth zero.
- Tests in `engine/tests/zones.rs` (6 new) and `spell.rs` (1 new). ADR 0025 has a "Caster-turn moments" section; CHANGELOG and CONTEXT.md updated.

**Left, in order:**
1. Run the `council-audit` skill (round 1) on the ticket Question, map Notes/Decisions, and `git diff 5c0b9d9..HEAD`. Judge against the Question: moments, `turns`, `pick`, shared roster, `break_concentration`, loader checks, schema (schemas derive from types; `bench schema spell` should show the new keys, which no one has checked by running it).
2. Fix problems, repeat up to five rounds.
3. Write the decision report to `.plan/maps/spell-testing/assets/100-build-caster-turn-zone-moments-report.md` (no unslop), commit.
4. Push (no force), open a PR against `wayfinder/spell-testing-master`, run the Timing close, write the Resolution and the Decisions line into the ticket, delete this section, commit, return DONE.

**Decisions to record:** `turns` gates only caster-turn moments; `pick` applies at every moment, first N opponents in initiative order; cast off the caster's turn counts as turn 1; `break_concentration` refused in stat blocks, `on_hit`, `on_end`, Area and top level; the zone command groups by a `cast` id; no planner value yet.

**Open problems:** none known. Council seats and scores: none yet.

**Read first:** `bench-core/src/engine/zone.rs` (`fire_source_turn`, `picked`, `command`), `bench-core/src/effect.rs` near line 748 and `check_zones`/`check_breaks`, `docs/adr/0025-zones.md`.
