# 058 Per-feature rules epochs: decision report

Verdict: APPROVE in round 2 (claude 8, gemini 8).

## Decisions

| Question | Options | Choice | By |
| --- | --- | --- | --- |
| How to add the epochs without re-stamping by hand | Re-stamp the committed tables by code; leave an epoch of 0 out of the fingerprint | Leave 0 out. No committed fingerprint moved, so no re-stamp and no regen | Implementer |
| How a row knows its features | A list kept by hand; a walk over `Effect::children()` | The walk, with a match that has no wildcard arm | Ticket, implementer |
| What `core` is | A new number; the existing `RULES_EPOCH` | `core` is `RULES_EPOCH` | Implementer |
| Split the policy version by feature too | A separate split; a policy change confined to a feature raises that feature's epoch | No separate split (ADR 0036). The policy version stays one number | Implementer |
| When the canary runs | Never required; after every feature bump | `baseline verify --sample 40` after a bump and its regen | Implementer |
| Summon templates walked at `Inputs::LOW` only | Walk every corner; keep LOW | Keep LOW. `calc` only swaps in integers, so it cannot change which effects exist | Implementer |

## Audit

Seats: claude (haiku) and gemini. gpt was skipped, Copilot credits at or under 20.

Round 1: claude DISAPPROVE 6, gemini cancelled with no verdict. Its three problems were rebutted:

- LOW-only summon walk: `summon::resolve` replaces only `calc` nodes, always with an integer.
- `"reactions":[` matching an empty list: an empty `StatBlock.reactions` is never serialized.
- No canary after a bump: no epoch was bumped. The sample on the committed tables ran (15 per table, 45 rows pass).

Round 2: APPROVE. claude 8, gemini 8. No blocking problem.

Declined minor problems:

- claude: no new test bumps `core`. The existing test `the_rules_epoch_and_the_constants_change_every_fingerprint` (`row_fingerprint/tests.rs:499`) already does.
- gemini: editing only the `core` entry of `RULES` would stale nothing, because `Rows::epochs` reads `rules_epoch`. The entry is the `RULES_EPOCH` constant, and the doc comment and AGENTS.md say to raise that constant.

## Evidence

- `bench baseline check --spells` (release): 0 stale, 6820 rows and 532 spell rows.
- `bench baseline verify --sample 15`: 45 rows pass.
- `cargo test`: 1283 pass. The ignored `row_fingerprint` tier 2 tests pass.
- `scripts/slow-tests.sh`: one entry, `a_fixture_that_gains_a_feature_joins_exactly_the_rows_that_fight_it_to_that_bump`, 16.0 s. It is new with this ticket.

## Gates

This run is a child of wayfinder-master. The runner's commit gate was replaced by the brief: commit with no question, the master merges. CI was not started.
