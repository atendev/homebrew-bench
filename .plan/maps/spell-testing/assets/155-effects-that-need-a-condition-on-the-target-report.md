# Decision report: Effects that need a condition on the target

Grilling ticket 155, auto mode. The main thread wrote the questions and recommendations. A grilling subagent (sonnet) answered them in two rounds. No engine code changed.

| # | Question | Options | Choice | Decided by |
| --- | --- | --- | --- | --- |
| 1 | Where the requirement lives | key on the save; key on the whole ability; wrapper effect | key on the save | recommendation, accepted |
| 2 | Shape | `target_has {any_of, from_actor}`; one condition named like `if_target` | `target_has` | recommendation, accepted |
| 3 | Implied conditions | count; match by name only | count, and leave `Damage.if_target` as it is | recommendation, accepted |
| 4 | When it is read | at the save; when the ability is chosen | at the save, before any roll | recommendation, accepted |
| 5 | Live use on a target without it | refuse; spend and skip | refuse for a stat block's own ability, skip for spells and nested uses | recommendation, accepted |
| 6 | Drop to 0 | new effect; flag on `dies` | new effect `drop_to_zero` | recommendation, accepted |
| 7 | Planner | bar a target without it now; foresee setups | bar | recommendation, accepted |
| 8 | Build order | switch the hag now; vocabulary first | vocabulary first, hag after auras | recommendation, accepted |
| 9 | Other gated SRD monsters | gate now; wait for grapples and charge Prone | wait | recommendation, accepted |
| 10 | Negative, Bloodied and "willing" requirements | add; leave as clauses | leave as clauses | recommendation, accepted |
| 11 | Refuse `from_actor` on spells and areas (raised by the subagent) | refuse; allow | allow, the save always has an acting creature | main thread, accepted |
| 12 | Extra rule so a skip spends no recharge (raised by the subagent) | add; none | none, same as the type limit | main thread, accepted |
| 13 | Versions | bump; no bump | no bump, checked by `bench baseline verify` | recommendation, accepted |
| 14 | Card and log text | as in the ticket | as in the ticket | recommendation, accepted |
| 15 | Order with Hit Point bands | gate, save, bands | gate, save, bands | recommendation, accepted |
| 16 | Sight and range | check in the gate; leave as today | leave as today | recommendation, accepted |
| 17 | Death Ward | shared step; own rule | shared `fall_at_zero` step | recommendation, accepted |
| 18 | Zones, delayed saves, reactions | allow; refuse | allow, read when the save resolves | recommendation, accepted |

Checked in the code after grilling: the summon case is outside `fall_at_zero`, the live target check skips legendary actions, and two more monsters (Glabrezu, Otyugh) carry a requirement. All three are in the resolution.

Skipped gates: the user interview (auto mode) and the commit question (the master's brief).

## Audit

Council audit in single mode (Claude seat; Gemini and GPT have no quota).

- Round 1: DISAPPROVE, 7. One blocking problem: the seat did not know the "Otherwise 3d8 Psychic" text. Rebutted with `data/fixtures/sea-hag.json:40`, and the ticket now quotes it. One minor problem: the no-bump claim had no check. Fixed with a search for the two keys.
- Round 2: APPROVE, 8. One minor problem declined: no saved fight files were searched for the keys. A fight saved before the build is written from types that do not have the keys, so it cannot hold them.
