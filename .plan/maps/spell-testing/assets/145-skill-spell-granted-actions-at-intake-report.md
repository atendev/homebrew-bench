# Decision report: Skill: spell-granted actions at intake (145)

Run in auto mode as a child of wayfinder-master. All decisions were made by the main thread.

## Decisions

| # | Question | Options | Choice |
| --- | --- | --- | --- |
| 1 | Where the not-modeled grants are listed | `spell-zones.md`; `spell-summons.md` | `spell-summons.md`, because intake reads it for any later-turn action and most of those grants are not zones |
| 2 | Whether to touch live and batch references | zones file only; short lines in the others too | Short lines, so `bench zone move` and the planner's use of a move are documented |
| 3 | Cast that only readies an attack | write `repeat` with a flag; agent clause | Agent clause (090 leaves it out; raised by the audit) |
| 4 | Bonus Action Dash | extra-action modifier; agent clause | Agent clause (the modifier has no Dash use; raised by the audit) |

## Audit

`COUNCIL APPROVE | round 2 | claude claude-opus-5-6 9`

Skipped: gemini (weekly quota used up), gpt (Copilot credits 17 <= 20).

Round 1 found two blocking problems (decisions 3 and 4) and one minor one (`moved_into` with `with_caster` had no live handling). All three were fixed. No problem was declined.

## Checks

`cargo test -p bench --test skill --test install`: 15 passed, 1 ignored. The command syntax and loader refusals were checked against the source, not by running `bench`.
