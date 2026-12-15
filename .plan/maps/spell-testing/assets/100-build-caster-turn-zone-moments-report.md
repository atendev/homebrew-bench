# 100 Build caster-turn zone moments: decision report

Branch `t3/caster-turn-zone-moments-final` (from `ed7de40`, handoff 1). Source decision: ticket 082 ([report](082-barrier-cage-and-terrain-spells-report.md)). No decision re-opened. Council: auto, two-seat (claude haiku, gemini-4-neon). The gpt seat sat out: Copilot had 18 credits left (the cutoff is 20). Verdict: APPROVE in round 2 (round 1: claude 8 approve, gemini 6 disapprove). Final scores: claude 9, gemini 8.

## Decisions made while building (main thread, recorded in the handoff)

1. **`turns` scope.** Options: gate every moment, or only caster-turn moments. Choice: only `source_start_turn` and `source_end_turn`; the loader refuses `turns` with no caster-turn moment in `on`, and a 0. Implementer.
2. **`pick` scope.** Options: only caster-turn moments, or every moment. Choice: every moment. At most N members, opponents of the caster only, the first N in initiative order. With fewer opponents, fewer land. A `pick` of 0 is refused. Implementer.
3. **Turn count for a cast off the caster's turn.** Options: 0, or 1. Choice: 1, so the caster's next own turn is turn 2. Implementer. Council noted it as a documented choice, not a defect.
4. **Shared roster per cast.** Options: group by spell id, or by a new `cast` id. Choice: a `cast` id on every `ZoneInstance` (serde default), so two casts of one spell stay two zones to the live `zone` command, and a move, forced move, teleport or death takes a creature out of every zone of the cast. Implementer.
5. **`break_concentration` placement.** Choice: allowed in a saving throw's `on_failure` and as a zone's effect (082). Refused at the top level and in `on_hit`, `on_end` and Area, in spells and in stat blocks. It ends concentration through the existing concentration-end path. Implementer.
6. **Planner value.** `break_concentration` is worth zero to the planner and caster-turn moments are not valued yet. 082 puts both in the later Earthquake and Storm of Vengeance ticket. Implementer.
7. **Engine version, regen.** No bump and no baseline regen: no shipped entry uses any of this. `bench schema spell` shows `source_start_turn`, `source_end_turn`, `turns`, `pick` and `break_concentration` (checked by running it). Implementer.

## Council findings and the response

Round 1 (claude approve 8, gemini disapprove 6):

- **Pick re-evaluated mid-pass** (gemini, blocking). `picked()` ran inside `fire()` per creature, so a picked opponent downed part-way let the next opponent slide in. Fixed: `pick_list`/`pick_of` take the pick once before a pass over a roster (`register` Appear and `fire_source_turn`); `fire_picked` checks against that snapshot. Test `a_pick_is_taken_once_per_pass_so_a_downed_pick_does_not_let_the_next_opponent_in`. Council: gemini round 2 dropped it.
- **Stat blocks accept `break_concentration` in a save's `on_failure`** (gemini, blocking). Rebutted. 082 allows it in `on_failure`; the refusal is for the top level, `on_hit`, `on_end` and Area, and the code does that. The ADR sentence ("in a stat block too") was loose and is reworded. New stat block test shows both sides. Gemini round 2 dropped it.
- **`zone::command` cached `usize` indices across `fire()`** (gemini, blocking). Fixed: the loop walks zone ids and finds the index again each iteration, skipping a zone removed mid-loop.
- **Appear fires in `register` before later zones of the same cast exist** (gemini, minor). Declined: this is how 084 registers an entry's zones; it needs a forced move inside an Appear plus a multi-zone entry, no shipped entry has one, and a cast-wide pass would change the 084 design. Gemini round 2 did not raise it again.
- Claude minors, declined: test counts not in the diff (since run: 862 pass); a saved encounter without `cast` loads every zone as cast 0 (saved fights with zones predate this, serde default); off-turn cast counts as turn 1 (documented choice, kept).

Round 2 (claude approve 9, gemini approve 8):

- **`after_change` still takes the pick per entering creature** (gemini, minor, one seat). Declined: an `enter` fires per creature on its own trigger, not as one pass over a roster, and an aura with `pick` plus `on: [enter]` has no 082 entry. Recorded as a known limit.

## Declined minor problems (5)

Appear-before-later-zones registration; saved encounters without `cast`; off-turn cast counts as turn 1 (documented); test counts not in the diff (answered by the run); `pick` taken per creature on `enter` in `after_change`.

## Known limits

- The planner reads none of this; ticket 082's Earthquake and Storm of Vengeance build ticket adds the value.
- `pick` takes the first opponents in initiative order, not the best ones.
- `pick` on an `enter` moment is taken per entering creature.

## Result

11 files, 862 bench-core tests pass (860 before the audit, two added in round 1).
