---
id: 058
title: Per-feature rules epochs
type: task
mode: AFK
status: open
blocked_by: [001, 018, 057]
claimed: true
---

## Question

Optional. Only if ADR 0033 chose a per-feature table, or chose to add one later and the user now asks for it. Otherwise close this ticket as out of scope with a line in the map.

With one rules epoch, a behavior change in one feature re-runs every row. Give each engine feature its own epoch, and have a row read only the epochs of the features its inputs use.

## Done when

- [ ] A `RULES` table in code lists the features, for example `core`, `zones`, `summons`, `repeat_saves`, `reactions`, `counterspell`. `core` is in every row.
- [ ] The features a row uses come from walking its inputs' effect trees with `Effect::children()`, so the list cannot drift from the vocabulary.
- [ ] A test bumps one feature and sees exactly the rows whose inputs use it go stale. Bumping `core` stales everything.
- [ ] The committed tables are re-stamped with no simulation, no result field changes, and a canary sample passes on each table.

## Notes

- Skills: `tdd`, `deslop`, `domain-modeling`, `verify-homebrew-bench`.
- Sources: Q1 (the `RULES` table and "features used"). Conflict C1 in [merge notes](../assets/merge-notes.md).
- The risk the audit itself names: a person choosing which feature a change touches is a person computing a dependency fingerprint by hand. The canary is the guard, so the ADR must say when it runs.
- Policy changes are not covered by this table. The policy version stays one number unless ADR 0033 says otherwise.
- Baseline: fingerprints are re-stamped. No number moves. No regen.

## Scope change from ADR 0033 (ticket 001)

Stays optional. It is taken up only on phase 1's measurements, and it also covers splitting the policy version by feature.

## Go-ahead (2026-12-23)

The user asked for this ticket, which meets the ADR 0033 condition. The re-stamp of the committed tables is done by code, with no simulation and no hand edits.

## Resolution

