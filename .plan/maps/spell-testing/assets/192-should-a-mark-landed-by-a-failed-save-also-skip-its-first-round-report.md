# Decision report: ticket 192

Auto mode: a sonnet grilling subagent answered one round of eight questions and accepted every recommendation. It asked for one addition, a ranking test, which is in the build ticket.

| # | Question | Options | Choice and reason | Maker |
| --- | --- | --- | --- | --- |
| 1 | Drop the first round for a save-landed mark? | yes for Action casts; no; only between curse options | Yes for Action casts. The caster's hits start next turn either way, and the failure chance scales the value separately | main thread, grilling subagent |
| 2 | Other casting costs? | keep the round; drop for all | Keep. The best Action is still to come, as for a plain mark | same |
| 3 | A mark on an attack's `on_hit`? | leave; drop | Leave. A later attack roll of the same cast can carry it. No shipped entry has one. Known bias | same |
| 4 | A non-cast Action whose save lands a mark? | leave; drop | Leave, as plain non-cast marks are. No shipped block has one | same |
| 5 | Other riders on the same save? | unchanged; drop | Unchanged. The bearer's and allies' turns come before the caster's next one | same |
| 6 | How does the fact travel? | explicit value from the plan; read the section in `rider_value` | Explicit value. The section would also reach other creatures' threat | same |
| 7 | Epoch? | `save_marks` feature at 1; policy version; none | The feature. The policy changes although the measured row did not, and only Bestow Curse rows use it | same |
| 8 | Delivery? | decision plus a build ticket; build here | Decision plus one AFK build ticket | same |
| 9 | Pin the new ranking with a test? | yes; no | Yes, because the row's results do not show the change | grilling subagent |

## Evidence

Current code: `modifier_plan` (`tactics/buff.rs:53`) sets `action_cast`, `bearer_value` (`tactics/value.rs:469`) drops the first term, and `rider_value` (`tactics/value.rs:579`) builds an outlook without the flag.

Shipped marks in `data/spells/effects.json`: Bestow Curse lands its mark on a failed save with an Action; Hex and Hunter's Mark are plain Bonus Action marks. No other file under `data/` holds a `from: source` rider.

Prototype, reverted and not committed: `rider_value` set `action_cast` when the planner's section was the Action and no threat was being valued. One `fast` binary ran both ways through an environment switch, with `bench batch --test-spell bestow-curse --fights 100` (party level 5, six panel members, 600 fights).

| | Before | With the drop |
| --- | --- | --- |
| Valuations of Bestow Curse | 2,891 | 2,891 |
| Damage curse ranked first | 665 | 229 |
| Damage curse mean score | 2.98 | 1.08 |
| Casts in the row | 31 | 31 |
| Win lift | -0.0017 | -0.0017 |
| Casualty change | 0.0 | 0.0 |

The two reports differ only in output paths and progress order. The switch did act: with it on, `a_mark_that_rides_a_failed_save_scores_the_same_under_either_cost` failed (1.77 at Action cost, 4.21 at Bonus cost) and the other 33 tests in the module passed.

Limits: the prototype also reached `on_hit` marks and turn-start firings, which no shipped entry has. It ran one party level, the only measured Bestow Curse row.

## Audit

Council in single mode (claude haiku); gemini and gpt were skipped for quota.

| Round | Verdict | Problems |
| --- | --- | --- |
| 1 | APPROVE 8 | Live mode not checked against ADR 0035: fixed, the planner is called only from batch. Ticket still open: rebutted, the record step closes it. Prototype wider than the rule: fixed, the build compares its row |
| 2 | DISAPPROVE 7 | The feature's scope claim had no evidence in the ticket: fixed, the scan is now cited. Measured numbers not verified by the seat: rebutted with the table above |
| 3 | APPROVE 8 | Seat did not tie the three riders to their spells: declined, the scan prints `bestow-curse` (in a save), `hex` and `hunters-mark` (direct) |

## Gates

- Commit gate: skipped on the master's instruction. CI: left to the master.
