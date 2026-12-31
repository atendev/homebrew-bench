# Decision report: Read must-see in Multiattack steps and reactions (267)

Ticket: [267](../tickets/267-read-must-see-in-multiattack-steps-and-reactions.md). The rules themselves were decided in [258](258-should-a-blinded-creature-cast-spells-that-need-sight-report.md); these are the build choices, all made by the agent.

| # | Question | Options | Choice |
| --- | --- | --- | --- |
| 1 | What makes one `alternatives` set better than the picked one | any usable step; all steps usable | Refused when another set is fully usable and the picked one isn't, or another has a usable step and the picked one has none |
| 2 | Telling a target unseen from the start from one lost midway | judge both the same; remember who was unseen at the start | Remember: a step naming a target unseen at the start is skipped whole, a target lost midway is dropped |
| 3 | Which targets a step is judged on | every named target; only those an attack uses | Every named target |
| 4 | A reaction run by hand with `bench action` | check it; leave it | Left unchecked, since the ticket names the two windows; the live-mode doc says to rule it yourself |
| 5 | Target cap and movement checks for a step later skipped | filter them; leave them | Left as they were |
| 6 | Batch retarget after a target drops, to an unseen foe | filter; leave | Left: needs a `target` spell attack in a Multiattack, a dropped target and an Invisible replacement |

## Audit

Council approved in round 2 of 5. GPT was skipped: Copilot credits were 17, under the limit of 20.

- Round 1: Claude (claude-opus-5-6) APPROVE 8, Gemini (gemini-4-neon) DISAPPROVE 7. One blocking problem, fixed with a test: the planner's reading of a foe's likely rolls still picked from refused `alternatives` sets. Two minor problems fixed: the no-usable-step message counted the actor and repeated ids, and a legendary Multiattack never recorded who was unseen at the start.
- Round 2: Claude APPROVE 8, Gemini APPROVE 10.

Minor problems declined: choices 3 and 5.
