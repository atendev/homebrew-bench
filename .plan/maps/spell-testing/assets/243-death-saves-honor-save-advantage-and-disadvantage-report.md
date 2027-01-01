# Decisions: death saves honor save Advantage and Disadvantage

All choices were made by the agent in auto mode. No grilling ran.

| Question | Options | Choice |
| --- | --- | --- |
| Which sources reach a death save | modifiers only; modifiers and lighting traits that reach every saving throw | both: a death save is a saving throw. Magic Resistance, Dodge and Restrained stay off it |
| How to keep old saves replaying | new vintage step | `DeathSaveModifiers` |
| Epoch | raise `RULES_EPOCH` (full regen); new feature epoch | new feature `death_save_modifiers` at 1 |
| A stat block trait on all saves | count it on every block; only on a block that dies | only a dying block, or monster traits such as Sunlight Weakness would stale 19 curve rows for nothing |
| Holy Aura does not reach a death save as modeled | widen the entry here; follow-up ticket | follow-up: the entry is caster-only by ticket 130, and reaching allies is new modeling |

## Audit

- Round 1: claude (opus) DISAPPROVE 7, gpt APPROVE 10. The GPT seat ran Copilot's `default` model because `gpt-6.1-sol` is no longer offered. Gemini was skipped: weekly quota used up.
- Round 2: claude (opus) APPROVE 9, gpt APPROVE 10.
- Fixed (blocking): the changelog said Holy Aura now helps a downed party member, which is false.
- Fixed (minor): the live-mode reference did not mention Advantage on death saves.
- Declined: none.

## Checks

`cargo test --no-fail-fast` passes. Clippy reports nothing new in the changed lines. The regen re-ran 2 spell rows (foresight, holy-aura); only foresight's numbers moved. `bench baseline verify --sample 40` matched (120 rows) and `bench baseline check --spells` exits 0. `scripts/slow-tests.sh` was not run: the new tests are small unit tests, not simulations. No live run was driven by hand.
