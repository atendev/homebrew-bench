# 097 Build behavior tables and Confusion: decision report

Run in two threads (one handoff). Auto mode, child of wayfinder-master. Engine 0.1.108, batch policy v19.

## Result

Confusion is modeled and in the spell baseline. At level 4 cast level (party level 7) the headline row is measured: win lift +0.018 (95% interval -0.003 to +0.039, 600 fights), casualty change -0.012, 126 casts. Single-shape lift +0.037; group-shape lift is exactly 0.000. Upcast rows are not measured because the engine does not apply the radius upcast clause.

`bench baseline status`: 0 stale rows of 6820. The regen ran 6 rows and reused 503; only `data/baseline/spell-lift.json` changed. The monster curve did not move.

## Open observation

The group-shape lift of exactly 0 (mean and both bounds) means no paired group fight changed outcome. Banishment and Charm Monster show the same. Whether the planner never casts Confusion in the group shape, or casts it with no effect on wins, was not checked.

## Decisions

| Question | Options | Choice | Who |
| --- | --- | --- | --- |
| Where the rolled behavior lives | combatant, encounter state | Encounter state (`turn_behavior`); only the active creature has one | implementer |
| When the die rolls | before or after turn-start effects (zones) | After them | implementer |
| Confusion's upcast radius | new scaling rule, `upcast_clause` text | Text; no radius scaling rule exists | implementer |
| Epoch or vintage bump | bump, none | None: no existing entry or save can reach a table or `bonus_actions` | implementer |
| Bonus Action melee attack under `attack_random` | refuse in the table, rely on the `bonus_actions` block | Refuse in the table too (083 decision 5) | main thread, from council round 2 |

## Audit

Council in single mode (claude seat on haiku): Gemini weekly quota used up, Copilot at 17 credits. APPROVE in round 3, score 9.

- Round 1, DISAPPROVE 7. "move_away refuses an unengaged bearer" (blocking): rebutted with 083 decision 7, which says those moves are refused; the test was renamed. "Hash not pinned" and "SRD text unevidenced": rebutted.
- Round 2, APPROVE 8. Found the Bonus Action gap above; fixed.
- Round 3, APPROVE 9, no problems.

Declined (1): the stored roll would apply again if the same source and ability were put back on the bearer during its own turn. Only a manual override can do that, and the turn's roll still standing is then right.

## Skipped gates

No user confirmation of requirements before building, and no commit question (child of wayfinder-master). CI not run; the master runs it on the merged batch.

## Tests

Full `cargo test` passes (1346 bench-core lib tests). `scripts/slow-tests.sh`: nothing over 10 s.
