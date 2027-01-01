# 280 Keep an ally buff the planner would drop for another concentration spell: decision report

| Question | Options | Choice | Who |
| --- | --- | --- | --- |
| Which conditions on the caster or an ally block a new concentration cast | any concentration holds; only Invisible | only Invisible, the others are friendly fire | agent (auto) |
| Rules epoch | `RULES_EPOCH`; new feature; none | none, no stored row can move | agent (auto) |
| Rules vintage step | add; none | none, live mode never runs the planner | agent (auto), disputed by gpt and accepted on round 2 |

## Audit

Council, two seats. gemini skipped (weekly quota used up). The gpt seat ran on the Copilot provider's `default` model, because `gpt-6.1-sol` is no longer listed, and it did not say which model it is.

- Round 1: claude (claude-opus-5-6) APPROVE 8, 2 minor. gpt DISAPPROVE 5, 1 blocking.
- Round 2: gpt APPROVE 9.

| # | Seat | Problem | Status |
| --- | --- | --- | --- |
| 1 | gpt | blocking: no rules vintage step for a change to live decisions | rebutted: `tactics::choose` is called only from `batch/fight.rs`; dropped by gpt |
| 2 | claude | the ADR 0031 sentence lost a joining comma | fixed |
| 3 | claude | "only a live-mode command can cause this" is wrong: a long-cast homebrew spell can, through a pre-cast | fixed in the ticket answer |

## Skipped

- `code-review` as a separate run (ask-first skill, and the council covered the diff).
