# 265 report: a summon cast must not drop a held control spell

## Decisions

| Question | Options | Choice | Who |
|---|---|---|---|
| Ban or price on the lost hold? | The ban every concentration cast has; a price | The ban, as the ticket asks | ticket |
| Which epoch? | `summons` feature; `RULES_EPOCH` | `summons` 1 to 2 (ADR 0036) | ticket |
| Rules vintage step (ADR 0035)? | Add one; none | None: the policy answers reactions only in batch fights, and replay runs recorded commands, so no save replays differently. Same as planner changes 108, 150, 196 and 199 | agent |

## Regen

`scripts/regen.sh generate --spells`, stale rows only: 16 of 685 were stale, 0 after. No curve row was stale. `baseline verify --sample 40 --threads 4` matched all 120 rows. Engine 0.1.141.

Lift in points, old to new:

| Spell | Slot | Win lift | Group lift | Casts |
|---|---|---|---|---|
| Animate Objects | 5 | 0.1 to 0.1 | 0.2 to 0.0 | 56 to 16 |
| Giant Insect | 4 | 3.1 to 2.9 | 0.2 to 0.2 | 188 to 158 |
| Giant Insect | 5 | 0.0 to 0.2 | 0.0 to 0.2 | 56 to 19 |
| Giant Insect | 6 | -2.2 to 0.5 | -5.3 to 0.3 | 428 to 99 |
| Giant Insect | 7 | 0.7 to 2.7 | -6.0 to 0.0 | 384 to 126 |
| Giant Insect | 8 | -2.8 to 1.3 | -7.2 to 2.2 | 472 to 243 |
| Giant Insect | 9 | 2.4 to 4.2 | -1.7 to 0.8 | 432 to 337 |
| Summon Dragon | 5 | 0.5 to 0.4 | 0.2 to 0.2 | 131 to 92 |
| Summon Dragon | 6 | 0.0 to -0.2 | -2.5 to 0.3 | 572 to 250 |
| Summon Dragon | 7 | 0.8 to 3.7 | -5.2 to 0.0 | 368 to 139 |
| Summon Dragon | 8 | 1.8 to 5.6 | -5.8 to 2.7 | 532 to 326 |
| Summon Dragon | 9 | 2.5 to 4.6 | -0.5 to 1.3 | 451 to 366 |

## Audit

Council: APPROVE, round 1. Claude (`claude-opus-5-6`) 9, Gemini (`gemini-4-neon`) 10, no problems. GPT skipped: 17 Copilot credits left.

## Checks

`cargo test` passes. Clippy warns only on lines this ticket did not change. The repo is not `cargo fmt` clean. `scripts/slow-tests.sh` not run: the new test is a planner unit test, not a simulation. The `diagnosing-bugs` and `code-review` skills the ticket names were not loaded: 264 had already found the cause, and the council reviewed the diff.
