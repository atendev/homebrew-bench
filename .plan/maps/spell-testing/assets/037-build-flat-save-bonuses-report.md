# Decision report: Build flat save bonuses

Task ticket. The design came from [Flat save bonuses on concentration and repeat saves](023-flat-save-bonuses-report.md). One thread built it and handed off before the audit; a second thread ran the council and closed it.

Gate used: the wayfinder-runner under a wayfinder-master. Commit without asking, no CI (the repo has no branch CI), no PR, no merge.

## What was built

- `settings.flat_save_bonuses` on `EncounterSettings`, same serde pattern as `round_durations`. `bench start` and batch set it. Older saves leave it off.
- With it on, concentration and repeat saves read what a spell save reads. A death save also reads a flat `add` on all saves.
- With it on, a flat `add` and a die on attack rolls or saving throws are not compared with each other.
- Docs: `CONTEXT.md`, ADR 0005, `spell-intake.md`, `live-mode.md`, CHANGELOG. Engine 0.1.54. Policy stays v6.

## Build decisions

| Question | Options | Choice | Who |
|---|---|---|---|
| How do concentration and repeat saves share the spell save rule under the gate? | A: gate each call site; B: one wrapper around `save_modifier` | B: `lasting_save_modifier` in `engine.rs`, so there is one rule for flat bonuses | implementer |
| How does a death save with a flat bonus show up in the log? | A: face only; B: the event also carries `total` | B, only when a flat bonus applies, so setting-off events are unchanged | implementer |
| How does the policy-versus-engine test reach damage? | A: test through a public path; B: make `apply_damage` `pub(crate)` | B | implementer |
| Which pairs stop competing? | A: every die change against every non-die change; B: only a flat `add` against a die (`stacks_beside`) | B, the scope the ticket names, so Advantage still competes with either | implementer |
| The ticket says "Unchanged at v5" for the policy, which is v6 now | A: leave the policy alone; B: change it | A: the point of the note is that this ticket does not touch the policy | implementer, confirmed by the master's brief |

## Regeneration

Curve, spell panel and spell lift were regenerated and diffed. Only `engine_version` moved (0.1.53 to 0.1.54), which matches the forecast.

## Tests

`cargo test`: 687 pass, 0 fail, run again in the closing thread.

## Audit

Round 1, auto mode (full): claude 8 APPROVE, gemini 10 APPROVE, gpt 8 APPROVE. COUNCIL APPROVE. No blocking problem.

Declined, both minor and from one seat each:

- claude: with the setting on, a die still competes with Advantage, so "a die change only with other die changes" is read narrowly. The ticket limits the split to `add` against `add_dice` and `subtract_dice`, and a test pins the Advantage case.
- gpt: the baseline diffs were left out of the audit diff, so the seat could not check them. The main thread checked them: `git diff 1dc3784 HEAD -- data/baseline` changes only the `engine_version` line in each of the three files.

## For the master

Sibling tickets in this batch may also take engine 0.1.54. No new tickets surfaced.
