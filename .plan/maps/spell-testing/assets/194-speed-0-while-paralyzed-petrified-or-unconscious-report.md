# Speed 0 while Paralyzed, Petrified or Unconscious: decision report

| Question | Options | Choice | Who |
| --- | --- | --- | --- |
| Do downed creatures (0 Hit Points, not dead) count? | condition only, or condition and downed | Both: ADR 0017 already counts a downed creature as Unconscious | implementer |
| Name of the vintage step | n/a | `HeldSpeedZero` | implementer |
| Do Stunned and Incapacitated count? | yes or no | No: their 2024 text sets no Speed (ticket 171) | ticket 171 |

## Audit

Council, round 1: APPROVE. claude (claude-opus-5-6) 9, gemini (gemini-4-neon) 10. gpt skipped: 17 Copilot credits left.

- Fixed: the flyer test did not check that an older save keeps its old behaviour.
- Declined: no separate batch-level test. Batch reads movement through `walk_speed` (`tactics.rs`), which the new test covers.

The ticket's `code-review` skill was not run separately; the council was the review.
