# Decision report: Build the must-see rule (266)

Ticket: [266](../tickets/266-build-the-must-see-rule.md). Built by a wayfinder-master child; no question went to the user.

| # | Question | Options | Choice |
| --- | --- | --- | --- |
| 1 | Where the check sits | inside `cast_spell`; at action entry | Action entry, so Multiattack steps stay for ticket 2 |
| 2 | How the planner shares it | its own copy; the engine's function | The engine's function |
| 3 | Pre-casts | check; no special path | No special path, so unchecked |
| 4 | Live action list | add a listing; leave it | Left: no such listing exists |
| 5 | "See or hear" in homebrew text | require `nothing`; skip the phrase | Skip the phrase |
| 6 | A teleport beside a delayed effect | refuse; skip the teleport | Skip the teleport |

## Audit

Approved in round 2 of 5. GPT was skipped: Copilot credits were at 17, under the limit of 20.

- Round 1: Claude (claude-opus-5-6) DISAPPROVE 7, Gemini (gemini-4-neon) DISAPPROVE 7. Two blocking problems, both fixed: a chosen teleport-only option was not refused, and "see or hear" text was refused. Minor, fixed: delayed effects ignored by the teleport check; the batch test did not run a turn.
- Round 2: Claude APPROVE 9, Gemini APPROVE 9, no problems.

Minor problems declined or rebutted:

- Live action list shows no need (Claude): declined, no command lists actions with their text.
- Sight-key check skips `choose_one` variants (Gemini): rebutted, the check recurses through every option.
- No baseline verify reported (both): rebutted, 120 of 120 sampled rows verified.
