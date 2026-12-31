# 237 Replace a concentration spell that holds no condition: decision report

| Question | Options | Choice | Who |
| --- | --- | --- | --- |
| Which conditions block a new concentration cast | any the caster put on an opponent; only those concentration holds | only held ones | ticket |
| Keep `is_concentration_blast` | keep; remove | remove, the general rule covers it | agent (auto) |
| Rules epoch | `RULES_EPOCH`; policy version; new feature | feature `unheld_conditions`, epoch 1 | agent (auto) |
| Rules vintage step | add; none | none, as in 265 | agent (auto) |
| Feature walk for conditions that end on the bearer's turn | include, which stales every row through Sleep; leave out | leave out and say so in ADR 0036 | agent (auto) |

## Audit

Council, one seat: gemini skipped (weekly quota used up), gpt skipped (Copilot credits 17 <= 20). Round 1: claude (claude-opus-5-6) APPROVE 8, 2 minor.

1. Save-count conditions were not walked. Fixed.
2. A short condition can still tell the two rules apart within the turn it lands. ADR 0036 now says so. The walk is unchanged, because no stored block has a concentration cast outside its Actions. Code change declined.

The fixes came after the review and were not re-reviewed. The regen ran after them.

## Checks

- `cargo test`: all pass. `cargo clippy`: only warnings in code this ticket did not touch.
- `scripts/slow-tests.sh` not run: no simulation test was added or changed.
