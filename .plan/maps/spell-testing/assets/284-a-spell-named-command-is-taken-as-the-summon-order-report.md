# 284: A spell with action id command is taken as the summon order

## Decisions (all made by the agent)

| Question | Options | Choice |
| --- | --- | --- |
| How to tell the summon order from the Command spell | rename the order; own ability always wins; decide by whether a target is named | target named: the order never takes one and the spell always does |
| Which sections count as an own `command` ability | actions only; actions, bonus actions and reactions | all three (council) |
| Rules vintage | none; new `CommandSpell` step | new step, because a live save with such a creature could replay differently |
| Epoch | `RULES_EPOCH`; Summons feature; none | none: a scan of `data/` found no stat block with its own `command` ability, so no stored row can move |
| Version | none; patch | patch, 0.1.154 |

## Audit

Council APPROVE, round 1. Claude (claude-opus-5-6) 8. GPT seat 10: the Copilot provider only offers model `default` and the reply gave its model as unknown, so which model judged it is not confirmed. Gemini skipped: weekly quota used up.

| Problem | Kind | Outcome |
| --- | --- | --- |
| An own `command` under `bonus_actions` was still taken as the order | minor | fixed |
| A 0 stale count does not prove the no-bump decision | minor | fixed: the reason is now the scan of `data/` |
| No version bump or changelog line | minor | fixed |

## Checks

`cargo test` passes. Clippy shows only warnings that were there before. `bench baseline check`: 0 of 6820 rows stale. `scripts/slow-tests.sh` not run: the new tests are small unit tests, not simulation tests.
