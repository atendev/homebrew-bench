# 190 Build stat block auras: decision report

Audit: council APPROVE at round 2, single mode (claude seat, haiku) because Gemini's weekly quota was used up and Copilot had 17 credits. Score 6 in round 1, 9 in round 2.

## Decisions

| Question | Choice | Options passed over | Who |
| --- | --- | --- | --- |
| Where to refuse `immunity_after_success: true` | Everywhere except the direct save of a trait aura. It was not refused anywhere before, so a saved fight carrying it elsewhere now fails to load. 159 must widen this for repeating spells. | Leave it unrefused, which contradicts 117 | Implementer |
| May a delayed entry's `delay` be `until_start_of_next_turn` | No. It is a clock, not a duration. | Allow it | Implementer |
| Does a revived bearer get its aura back | No. A dead bearer's aura ends. A downed bearer keeps it and it returns on healing. | Raise auras again on revival | Implementer |
| When does a downed bearer's roster empty | At the next zone moment | At the instant it drops | Implementer |
| Version and changelog bump | Left to the master | Bump on the branch | Implementer |
| Audit: `bench add` raises the aura before engagement is set | Rebutted. `add_combatant` writes ranges and engagement before it calls `raise_auras`. | Reorder the calls | Main thread, seat accepted |
| Audit: live removal may leave the aura up | Rebutted. `end_concentration_on_leaving` calls `end_auras`, and both removal paths use it. | Add a second call | Main thread, seat accepted |
| Audit: no test covers `bench add` | Added `bench_add_raises_the_aura_of_an_engaged_newcomer_with_its_opponent_in_it` | Keep relying on `raise_auras` tests | Main thread |

Minor problems declined: none.

## Checks

`cargo test` passes. `bench baseline status` is clean and `bench baseline verify --sample 40` passed on the work commit. The later commits change no engine behaviour, so no regen, vintage step or epoch bump. Clippy shows only warnings that were there before. The slow-test script listed nothing new on the work commit.

## Gates

The commit gate ran in auto mode under the master: committed, not merged, CI not run.
