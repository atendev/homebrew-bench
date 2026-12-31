# 263 decision report: Price Faerie Fire's Advantage from hit chances

The rule, its tests and its acceptance check came from ticket 252. These are the choices made while building. The build agent made them.

| Question | Options | Choice |
|---|---|---|
| How to read the hit chance "with the Advantage" | upgrade the resolved roll; add a source before it resolves | a source added in `disposition_with`, carried on the planner's footing, as the rule asks |
| Which action each foe is read with | the same action both ways; the best action each way | best each way, the planner's usual read of a foe |
| How an attack's `on_hit` keeps marks in round 1 but drops the caster's Advantage | a second skip argument; a `through_hit` flag beside `action_cast` | the flag. Marks behave as before |
| Name of the `RULES` feature | | `granted_advantage`, epoch 1 |
| Engine version | keep; patch | 0.1.147 |

## Acceptance run

`bench batch --test-spell faerie-fire --fights 5000 --threads 4`, party level 1. "Before" is a build of the commit this one starts from.

| | Casts | Win lift | Single | Group | Change in losing a party member |
|---|---|---|---|---|---|
| Before | 75151 | +0.0007 [-0.0038, +0.0052] | +0.0099 | -0.0085 | +0.0003 [-0.0038, +0.0045] |
| After | 26468 | +0.0126 [+0.0097, +0.0154] | +0.0218 | +0.0033 | -0.0081 [-0.0107, -0.0055] |

Passed: fewer casts, and the win lift interval lies wholly above 0. The numbers match ticket 252's "both" probe row.

## Regen

- One row was stale, `lift faerie-fire at level 1 for party level 1`, and only it was regenerated. Stored row: casts 1510 to 527, win lift -0.015 to -0.005 [-0.025, +0.015].
- `bench baseline verify --sample 40 --threads 4` passed (120 rows).

## Checks

- `cargo test` passed. `cargo clippy --all-targets` shows no warning on changed lines.
- `scripts/slow-tests.sh` not run: the new tests are planner unit tests, with no simulation test added or changed.

## Audit

Council round 1: claude (claude-opus-5-6) APPROVE, 9, no problems. Gemini skipped (weekly quota used up). GPT skipped (17 Copilot credits left). No declined problems.
