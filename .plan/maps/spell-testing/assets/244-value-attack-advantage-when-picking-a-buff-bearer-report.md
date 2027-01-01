# Decisions: Value attack advantage when picking a buff's bearer

| Question | Options | Choice | Who |
| --- | --- | --- | --- |
| How to price it | a flat constant times threat; real hit chances | real hit chances, as Faerie Fire's is | build agent |
| A bearer that mostly uses saving throws | count its best attack anyway; count only what beats its saves | only what beats its saves | build agent |
| Epoch | raise `RULES_EPOCH` (full regen); new feature epoch | new feature `attack_advantage` at 1 | build agent |
| How to keep old saves replaying | new vintage step | `AttackAdvantageValue` | ticket |
| Engine version | keep; patch | 0.1.153 | build agent |

## Checks

`cargo test` passes. `bench baseline check --spells` exits 0. `bench baseline verify --sample 40 --threads 4` matches 120 rows. Clippy output showed nothing on the changed lines. `scripts/slow-tests.sh` was not run: the new tests are planner unit tests.

## Audit

Council round 1: claude (claude-opus-5-6) APPROVE 9; gpt (Copilot `default` model, reply said unknown, so the company is not confirmed) APPROVE 9. `gpt-6.1-sol` was not offered. Gemini skipped (weekly quota used up). No problems, none declined.
