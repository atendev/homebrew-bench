# 214 decision report

## Decisions

| Question | Options | Choice | Who |
| --- | --- | --- | --- |
| How many firings is a `rounds: N` hold worth to the target? | N, or N-1 | N-1, at most 2: the count ticks at the source's turn start before the firing | builder, after the council found the overcount |
| Caster value of `until_end_of_source_next_turn` | 0, or one firing | one firing | builder, council |
| Which escapes count toward "one escape per on_failure"? | condition and modifier only, or grapple too | all three, direct elements of the list | builder |
| `bench escape` with both `--condition` and `--ability` | pick one, or refuse | refuse | builder |

## Audit

`council-audit`, approved in round 2. claude claude-opus-5-6 9. Skipped: gemini (5-hour quota 7% left), gpt (17 Copilot credits left).

Round 1 (score 7): one blocking problem, the `rounds` overcount, and one minor, the caster's `until_end_of_source_next_turn` value. Both fixed. No problem declined.

## Checks

`cargo test` passes. `bench baseline status` reads current and `bench baseline verify --sample 20` matched all 60 rows checked. Clippy shows only warnings of kinds already in the code.
