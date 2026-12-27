# 213 decision report: why batch never casts Storm of Vengeance

Cause and evidence: [213-why-batch-never-casts-research.md](213-why-batch-never-casts-research.md). A research ticket: no code, data or baseline changed.

## Decisions

| Question | Choice | Who |
|---|---|---|
| How to split the research | One haiku subagent per spell, as the runner says | main thread |
| Trust the subagents' notes | No. Their claim that the planner reads `dc: 0` was false (zones arrive with DC 18 and 19), Earthquake's was partial at its context limit. Re-measured in the main thread and replaced both files with one | main thread |
| Ticket premise "one cast, 0 lift" | True at `08ab99ed`, not at HEAD (`never_cast`). Answered both | main thread |
| Test a longer horizon | Run it as a temporary counterfactual, ship nothing. It shows a longer horizon alone makes Storm of Vengeance lower the party's win rate | main thread |
| Follow-up | One grilling ticket on the zone horizon. No ticket for Earthquake: at horizon 10 it is cast 9 times with a lift whose interval spans 0 | main thread |

## Audit

council-audit, auto (two-seat; gpt skipped: Copilot credits 17 <= 20).

- Round 1: claude DISAPPROVE 6, gemini DISAPPROVE 7. All problems fixed.
- Round 2: claude DISAPPROVE 7, gemini APPROVE 9. Both claude problems fixed.
- Round 3: claude APPROVE 8.
- Round 4: gemini APPROVE 9 (confirming the round 2 fixes). Result: APPROVE.

Declined: claude round 3, the file does not say why turns past 3 change nothing for Storm of Vengeance. Any reason would be inferred; no fight was traced.

## Temporary changes, all reverted

Debug prints in `tactics.rs`, `tactics/zone.rs` and (in a scratch worktree of `08ab99ed`, now removed) `spell_lift.rs`; an `H213` horizon override in `zone.rs`. Two research subagents edited the shared worktree at once; the tree was checked clean afterwards and every number here comes from my own later builds.

## Skipped gates

Requirement and implementation confirmations, the commit question (child of wayfinder-master), deslop (documents only), CI, map edits (the master's).
