# 215 Build the Phantasmal Force entry: decision report

Auto mode, as a child of wayfinder-master.

## Decisions

| Question | Options | Choice | Who |
| --- | --- | --- | --- |
| Entry shape and agent clause wording | as 165 writes it | as 165, clauses worded as two sentences | builder |
| Engine version | bump here; leave to the merge | leave to the merge, as 142 did | builder |
| `code-review` named in the ticket Notes | run it; the council audit | council audit only (the runner's one gate) | builder |

## Checks

- `cargo test`: all pass. One cli test failed before the regen, because the new entry had no row yet.
- `scripts/regen.sh generate --spells`: 1 row ran, 528 reused.
- `bench baseline verify --sample 5`: 15 verified.
- A 20-fight `bench batch --test-spell phantasmal-force` sample log shows the cast, both agent clauses and the damage at the caster's turn start.
- `scripts/slow-tests.sh` not run: the new test loads an entry and simulates nothing.

## Audit

Round 1: claude claude-opus-5-6 APPROVE 9, no problems. Skipped: gemini (Gemini 5-hour quota 7% left), gpt (17 Copilot credits).
