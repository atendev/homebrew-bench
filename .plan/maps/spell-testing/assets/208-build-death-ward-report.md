# 208 Build Death Ward: decision report

Design source: ticket 157 and its report. The build added no new design decisions beyond the judgment calls below.

## Judgment calls (implementer)

| Question | Options | Choice |
| --- | --- | --- |
| Which damage prices the ward per foe | attack only, save only, max of both | max of attack and save |
| Price when no opponent has an attack | 0, summed save damage | summed expected save damage |
| How damage events are counted against a ward | new rule, as `ward_holds` counts | a Multiattack counts as two, each attack, save, damage or action use as one |
| `while` death_ward on an `ends_on_damage` condition | allow, refuse | refused, as a timed one is |
| A use that vanishes a warded target | ward blocks the kill bonus, keep it | kept: a ward does not stop `vanishes` |
| Casts inside `ward_holds` | own recursion, shared walker | `through_casts` capped at `CAST_DEPTH` |
| Standard healer blocks | leave stale, regenerate | regenerated with `scripts/generate-party.py` (levels 7 to 20 lose the two clauses; the entry is `modeled`), then the tables rerun |

## Audit

Verdict APPROVE at round 5. Seats: claude (haiku) 8, gemini 9, gpt skipped (Copilot credits 17, at or under 20).

- Round 1: claude 7, gemini 6. Rebutted: CONTEXT.md term (added in 4ac833e6), temporary HP (`hit_points` counts it), `harmful` in pre_cast.rs (its `None` arm does not list DeathWard), area kill bonus (area.rs has none). Fixed: vanish kill bonus, concentration assert.
- Round 2: claude 6, gemini 9. Fixed: vanish test now compares with the unwarded kill bonus; nested casts counted.
- Rounds 3 and 4: claude 8, gemini 8. Both raised the missing depth cap; fixed with `through_casts`.
- Round 5: claude 8, gemini 9.

Declined (claude, round 5, minor):
1. A cast past the depth limit is dropped from the event count. No spell entry holds a `cast`, and other planner walkers stop there too.
2. The no-`cast` check covered `data/spells/effects.json` only. Casts name spells from that book.
3. No test runs a nested cast. No spell data reaches it; the walker is shared.

## Regen and checks

- Curve, spell panel and spell rows regenerated; `baseline check --spells` passes.
- A first regen ran before the healer blocks were regenerated (found by `committed_blocks_match_generator_output`), so the tables were run twice.
- `baseline verify --sample 40`: 120 rows verified.
- `cargo test`: 1501 passed, 0 failed. Calibration and `row_fingerprint` ignored tests pass. `scripts/slow-tests.sh`: none over 10 s.

## For the reader

Death Ward's headline row (party level 7, slot 4) measures a win lift of -0.012 (interval -0.040 to 0.017, 600 fights). It is cast mid-fight, so no measurable lift is the expected kind of result (ticket 157).

Gate: runner commit gate replaced by the wayfinder-master child brief (commit without asking; the master merges). CI skipped by the same brief.
