# 195 decision report: credit turn-start damage to its spell

Built in engine 0.1.105. Council: APPROVE in round 2, single mode (haiku seat), score 8. Gemini weekly quota was used up and Copilot had 17 credits.

| Question | Options | Choice | Who |
|---|---|---|---|
| Where does the firing learn its spell? | Read `source_ability`; bind the id into the effect; carry it on the resolution | Carried on the resolution (`EncounterState.source_spell`, never stored) and saved on the modifier (`ActiveModifier.source_spell`). `source_ability` is authored text and need not be the spell id | main thread |
| Which paths set the spell? | Cast only; every spell resolution | Cast, granted repeat, delayed effect and cast zone. A trait aura sets none, as no tally counts it | main thread |
| Which events of a firing are stamped? | Reuse the zone's `credit_firing`; the source's events only | The source's events, skipping others, up to a `cast`, `repeat` or zone event. The zone rule stops at a second save and at another creature's event, and a turn-start list can hold both before its damage | main thread |
| Rules vintage or epoch? | Add; none | None. No outcome moves, and `baseline status` reports 0 stale | main thread |
| Version | Bump; keep | 0.1.105 with a changelog line | main thread |

Declined: the round 2 seat noted that it could not check the clippy result from the test diff. The evidence is the command output: exit 0, and no warning on an added line.

Skipped gates: no confirmation before building (auto mode). `slow-tests.sh` was not run, since the two new tests are built-state tests that each finish in under a second.
