# Decision report: Build granted zone moves (144)

Run in auto mode as a child of wayfinder-master. 090's Resolution set the design; these are the build choices it left open. All were made by the main thread.

## Decisions

| # | Question | Options | Choice |
| --- | --- | --- | --- |
| 1 | Where the move grant is stored | on the caster, like the repeat grant; on the zone | On the zone (`armed`), so it ends with its zone and concentration without extra code |
| 2 | What `<cast>` names in `zone move` | a cast number; a zone or spell id | A zone or spell id, as `zone enter` and `zone leave` do |
| 3 | Unarmed refusal text | a new message; `repeat`'s | `repeat`'s own ("repeat starts on a later turn"), as 090 says |
| 4 | Creature cap on a live move | cap at the area's size class; no cap | No cap, as `zone enter` has none |
| 5 | Empty live move | refuse; allow | Allow: the zone moves onto nobody and the action is spent |
| 6 | What the planner hands the batch driver | recompute at execution; carry the rosters in the plan | Carried in the plan (`zone_moves`) |
| 7 | Showing the grant | nothing; digest and cast card | `zone_move` in the digest and a "Zone move" line on the cast card, which replaces Moonbeam's agent clause |
| 8 | Unmodelled distance and terrain text | drop; agent clauses | Agent clauses on both spells |

## Audit

`COUNCIL APPROVE | round 1 | claude claude-opus-5-6 8 | gemini skipped (weekly quota used up) | gpt skipped (Copilot credits 17 <= 20)`

Two minor problems, both fixed: a two-zone move failed if its first zone broke the caster's concentration, and three rules had no test. Two of those tests were added. The pre-cast arming test was not: a pre-cast goes up before the first turn, so the zone is armed when it is registered.

## Known limits of the build

- The move plan ignores a zone's `pick` cap, which no shipped movable zone has.
- A new concentration cast is not charged for the move grant it drops, as it is not for any zone.
