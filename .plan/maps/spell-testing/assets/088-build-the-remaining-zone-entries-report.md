# 088 decision report: remaining zone entries

Audit: APPROVE at round 2, one seat (claude 8; round 1 was 6). Gemini and GPT skipped on the parent's instruction: no quota. Auto mode.

## Decisions while building

| Question | Choice | By |
| --- | --- | --- |
| Which moments the five placed zones use | `appear`, `enter`, `end_turn` | implementer, from the SRD text and 080 |
| Black Tentacles on a successful save | No damage (`no_damage_on_success`) | implementer, from the SRD text |
| Entangle's "other than you" | Nothing to add: the area pick never counts the caster | implementer |
| Disengage as a Bonus Action | Extra action as 080 decided, plus an agent clause naming the Bonus Action | implementer |
| Moving-zone save | The three movement clauses say a creature the zone moves into saves | claude seat, round 1, blocking |
| Hand check | A tactics test pins Cloudkill and Insect Plague at three firings on two Con +0 ogres at DC 14 | implementer |
| Shaped-area test | It now accepts a zone as well as an Area | implementer |
| Version | Engine 0.1.95; no epoch or vintage step, since no existing row or live fight reads a new entry | implementer |
| Regen | 27 new spell rows; 3 spells' rows rerun after the clause fix. Curve and panel unchanged | implementer |

## Declined minor problems

- Entangle's headline row (party level 1) has 2 casts in 600 fights and lift 0. It is what the current planner does; this ticket adds entries and does not tune it. Surfaced for the map. (claude)
- The Woodland Beings test checks that the Disengage modifier is present. The extra action itself is existing engine behaviour. (claude)
- Round 2 evidence did not repeat the hand check. It is `cloudkill_and_insect_plague_are_worth_their_hand_computed_firings` in `bench-core/src/tactics/tests/zones.rs`, shown in round 1. (claude)

## Notes

- The shell guard held the script that added the entries; the user approved it.
- Slow tests: none over 10 s.
- Gate used: runner auto mode, commit without asking, no CI run, no merge.
