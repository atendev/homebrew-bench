---
id: 151
title: Build Hit Point bands
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build the `hit_point_bands` effect, the `dies` effect, the refusal of a written `hp_gate`, the planner arm, the ADR 0005 bullet and the intake text, with the Power Word Kill, Solar's Slaying Bow and Nightmare entries. Follow 118's Resolution, ticket item 1.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [118 Divine Word hit point bands](118-divine-word-hit-point-bands.md) (decision in its Resolution).
- Regen ticket: regenerate the stale spell-baseline rows once at the end. Never run beside another regen ticket.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/hit-point-bands-auto-mode-2`, work commit `031cce5`. No audit round run yet (rounds used: 0). Master branch: `wayfinder/spell-testing-master`.

**Done:** code, tests, three entries, party blocks (`scripts/generate-party.py`), ADR 0005 bullet, intake text, regen of curve, panel and spell rows. `cargo test` all pass, `baseline status` and `status --spells` show 0 stale, `verify --sample 5` passes. No slow-tests run (no simulation test added).

**Left, in order:**
1. `deslop` on the diff against the master branch.
2. `council-audit`, up to 5 rounds (ticket question, 118's Resolution item 1, map Notes, diff without `data/baseline`).
3. Report at `assets/151-build-hit-point-bands-report.md`, timing close, resolution, delete this section, push, PR.

**For the report:**
- Power Word Kill dropped its agent clause; Slaying Bow is now `modeled`; Nightmare keeps only the waking clause.
- Planner: `strike_plan` takes the top threat even when a lower threat could be killed by a band (pinned in `a_strike_takes_a_band_kill_only_when_no_bigger_threat_is_above_the_band`). Surface: "Strike plans prefer a band kill over a higher threat | grilling | none".

**Read first:** ticket 118's Resolution, `git diff origin/wayfinder/spell-testing-master -- bench-core/src`.
