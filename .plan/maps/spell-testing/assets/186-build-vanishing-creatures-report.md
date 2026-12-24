# 186 Build vanishing creatures: decision report

The design comes from grilling ticket 156. These are the choices made while building.

| Question | Options | Choice | Who |
| --- | --- | --- | --- |
| Vintage for the heal rule | gate it; change at every vintage | Gated for vanished summons under `Departures`, with the `prune` fix: a heal on a vanished summon raised its Hit Points before, so it can change a live fight | implementer |
| A creature sent away by `vanishes` in an older save | old reading; new reading | New reading at any vintage, since only the new effect can produce it | implementer |
| Vintage name | `Departures`; other | `Departures` | implementer |
| Unknown keys in `vanishes` | ignore; refuse | Refuse, so a misspelt `creature_types` does not mean everyone | implementer |
| Public digest | keep the wounded word; leave it out | Left out for a Vanished monster, which showed "at death's door" at 0 HP | implementer |
| Zone end message | "its bearer died"; separate text | "its bearer left the fight" for a departed bearer | implementer |
| Riders on a list that removes the target | count; drop | Dropped: the list is worth the removal alone | implementer |
| Engine version | keep; bump | 0.1.96, for the new vintage key | implementer |

## Checks

- `cargo test`: all pass (bench-core lib: 1274 passed, 2 ignored). `scripts/slow-tests.sh` lists no test over 10 s.
- No `summon` key in `data/` outside the baseline tables, so no `RULES_EPOCH` bump.
- `bench baseline status` names no stale row. `bench baseline verify --sample 40 --threads 4`: ok, 120 verified.
- Live drive of the built binary: `vanishes` on a balor logged "balor is sent away"; its end state was `vanished` at 0 HP.

## Audit

Claude seat only (haiku): Gemini's weekly quota and Copilot credits are used up.

- Round 1: APPROVE, 8. One minor problem, declined: no new test shows that a vanished party member is not a casualty. The casualty filter (`bench-core/src/batch/fight.rs`, `pc_deaths`) counts only Dead and Unconscious, and this ticket does not change it.

## Gates

Commit gate: committed without a question, as the master's brief says. CI skipped.
