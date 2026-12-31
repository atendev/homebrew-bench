# Decision report: Build save Advantage while fighting (260)

Ticket: [260](../tickets/260-build-save-advantage-while-fighting.md). Built by a wayfinder-master child; no question went to the user.

| # | Question | Options | Choice |
| --- | --- | --- | --- |
| 1 | The live "override for a creature that has not joined" | change `side_id` (forbidden); a temporary Disadvantage; a new override path | A temporary Disadvantage, written in the live skill with its limits |
| 2 | Cast card | a new line; the effect's JSON | The JSON, which already shows the key |
| 3 | A source that left the fight | refuse; no Advantage | No Advantage |
| 4 | Standard caster blocks | leave stale; regenerate | Regenerated, since a test requires it, then their stale rows |
| 5 | Version | minor; patch | Patch, as earlier feature tickets did |

## Audit

Approved in round 2 of 5. GPT was skipped: Copilot credits were at 17, under the limit of 20.

- Round 1: Claude (claude-opus-5-6) DISAPPROVE 7, Gemini (gemini-4-neon) APPROVE 8. One blocking problem, fixed with a test: a save failed once its source had left the fight. Minor, fixed: the planner's `expect` on a zone's source; the live note did not say its cancel also removes other Advantage.
- Round 2: Claude APPROVE 9, Gemini APPROVE 10, no problems.

Minor problems declined:

- The repeat-save test uses a turn-end save, not a damage-triggered one (Gemini): both run through `engine/repeat_save.rs`, which takes a duration and never reads `advantage`.
