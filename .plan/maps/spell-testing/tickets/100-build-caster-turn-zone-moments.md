---
id: 100
title: Build caster-turn zone moments
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Build the caster-turn zone pieces from 082: the moments `source_start_turn` and `source_end_turn` (fire on the zone caster's turn), `turns: [N...]` (the caster's Nth turn of the spell, cast turn is 1), `pick: N` (at most N members, opponents only), one shared roster per cast for several zones in one entry, the `break_concentration` effect (allowed in `on_failure` and in zones, through the existing concentration-end path), loader checks and schema.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [082 Barrier, cage and terrain spells](082-barrier-cage-and-terrain-spells.md) (decision and build list in its Resolution).
- Not a regen ticket: no shipped entry uses it yet.

## Resolution

Built. Zones gain the moments `source_start_turn` and `source_end_turn`, which fire on the zone caster's own turn over the whole roster in initiative order (a downed caster has no turn; 080's once-per-turn record still holds). `turns: [N...]` limits a caster-turn zone to the caster's Nth turn of the spell, the cast turn counting as 1 (a cast off the caster's turn counts as 1 too). `pick: N` hits at most N opponents of the caster, the first N in initiative order, at every moment; it is taken once per pass over a roster, so a downed pick is not replaced mid-pass. Every zone one cast puts up carries the same `cast` id, so the live `zone` command and moves act on all of them as one roster, and a spell id spanning two casts is still refused. `break_concentration` is a new effect that ends the target's concentration through the existing path; the loader allows it in a saving throw's `on_failure` and as a zone's effect and refuses it at the top level and in `on_hit`, `on_end` and Area, in spells and stat blocks. Loader checks refuse `turns` with no caster-turn moment, a 0 turn and a 0 pick. `bench schema spell` shows all the new keys. The planner reads none of it yet (`break_concentration` is worth zero), which is the later Earthquake and Storm of Vengeance ticket. ADR 0025 has a "Caster-turn moments" section; CHANGELOG and CONTEXT.md updated. No baseline regen. 862 bench-core tests pass. Council (auto, two-seat, gpt out of Copilot credits): approve in round 2, claude 9, gemini 8; round 1 found `pick` re-taken mid-pass and `zone::command` index caching (both fixed) and a stat block claim (rebutted). Decision report: [../assets/100-build-caster-turn-zone-moments-report.md](../assets/100-build-caster-turn-zone-moments-report.md). PR: https://github.com/atendev/homebrew-bench/pull/44.

Timing: wall 21m, active 19m, user 0s, wait 1m, blocked 0s | implement 11m, audit 3m (2 rounds), fix 5m, gate 30s | tools 87 (5 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 137k | cost $2.80 sonnet-5-5 + $0.02 haiku-5-5
