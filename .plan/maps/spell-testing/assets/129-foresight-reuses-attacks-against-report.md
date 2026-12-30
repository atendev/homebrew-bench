# Decisions: Foresight reuses attacks_against

| Question | Options | Choice | Who |
| --- | --- | --- | --- |
| How to model "advantage on D20 tests" | three existing targets; a new `d20_tests` target; skip the ticket | three existing targets | agent (auto mode) |
| Include `ability_checks`, which the engine never reads | include and say so in a clause; leave it out | include, matching Hex and Bestow Curse | agent (auto mode) |
| Apply advantage to death saves | clause only; engine change with a vintage step and epoch bump | clause only, engine change as a follow-up | agent, after council finding |
| Value attack-roll advantage in bearer ranking | add a planner term (epoch bump); decline | decline, follow-up ticket | agent (auto mode) |

## Audit

Council round 1: claude (opus) DISAPPROVE 7. Gemini (5-hour quota 2% left) and GPT (17 Copilot credits left) skipped.
Round 2: claude (opus) APPROVE 8.

- Fixed (blocking): death saves were rolled flat and no clause said so.
- Declined (minor): attack-roll advantage scores nothing in bearer ranking. A new planner term changes tactics and needs an epoch bump.

## Checks

`cargo test` passes, `bench baseline check --spells` exits 0, `bench baseline verify --sample 15` matches 45 rows. A live `start --pre-cast` showed the target gaining Foresight (evidence in `.bench/verify/20261230-080635-foresight/`, local only; its one FAIL line is a first try with no target, which was correctly refused).
