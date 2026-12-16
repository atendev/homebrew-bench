---
id: 001
title: Regeneration policy for reference data (ADR 0033)
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: false
---

## Question

Staleness is one stamp per file today, and the stamp includes the crate version. So any release, spell edit or fixture edit makes about 1.5 million fights stale at once. What is the regeneration policy once each row carries a fingerprint of its own inputs? Settle the points below and record them as ADR 0033. It supersedes the staleness sentence in ADR 0011 and amends the spell baseline paragraphs of ADR 0020.

1. **What invalidates rows when rules change.** One `RULES_EPOCH` that people bump only when fight outcomes can move (architecture audit, A5)? Or a table of epochs per feature, such as `core`, `zones`, `summons` and `repeat_saves`, where a row reads only the epochs of the features its inputs use (quality audit, Q1)? Recommended: one epoch now. The per-feature table can follow in [Per-feature rules epochs](058-per-feature-rules-epochs.md) once the effect walker exists. One epoch is simpler and cannot be bumped for the wrong feature. Its cost: a behavior change to a shared rule or to the policy re-runs everything (about 26 to 29 min wall after phase 1, resumable).
2. **Who bumps it.** Is this the rule: the author of a behavior change bumps the epoch in the same commit, the audit checks it, and when the canary fails the fix is "bump the epoch or regenerate the rows it names"?
3. **Where rows live.** Keep the three committed files as the row store, with a fingerprint on every row (recommended)? Or separate row files under `data/baseline/`, or a local cache outside git? The crash journal is local in every case.
4. **Spell edits and the curve.** When a spell that the standard party or a fixture casts is edited, do the curve cells, panel cells, control runs and lift rows whose fights can cast it go stale? Recommended: yes. Those rows no longer reproduce. Facts: 58 of the 116 entries are cast by neither the party nor any fixture, and every new spell starts that way, so most spell work touches no curve row. The other option keeps today's gap: the curve ignores spell edits and the canary names the rows that moved.
5. **Adoption.** Stamp fingerprints onto the committed rows without re-running them (recommended), or run one full regen at the switch (about 46 min wall today)? Recommended rule: a table whose whole-file stamp is current gets its rows stamped; the stale spell table gets a row stamped only on evidence, as [First incremental regen turns main green](018-first-incremental-regen-turns-main-green.md) describes.
6. **Stamp-only changes.** Confirm that a version bump, a doc change or a refactor with the epoch unchanged touches nothing under `data/baseline/`.
7. **Stale reports.** ADR 0011 says a report computed against a stale baseline says so. With per-row staleness, is a report stale when any row of the table is stale, or only when a row it reads is stale?
8. **Policy version.** Does it stay one number in every row's fingerprint, so a policy change stales every row?

## Done when

- [ ] `docs/adr/0033-*.md` records the answers to points 1 to 8, written with `domain-modeling`.
- [ ] ADR 0011's staleness sentence and ADR 0020's "Spell baseline" paragraphs point to ADR 0033. ADR 0012's fingerprint sentence and ADR 0013 are checked and noted.
- [ ] `CONTEXT.md` has the new terms the session settles on (candidates: row fingerprint, rules epoch, spell closure, canary, full rebuild, row journal).
- [ ] The Resolution lists every ticket whose scope the answers change (012 to 020 and 058).

## Notes

- Skills: `grilling`, `domain-modeling`.
- Sources: Q1, Q16, A1, A5. Quality audit section 6 question 2. Architecture audit section 6 questions 1 to 3. Conflicts C1 to C6 in [merge notes](../assets/merge-notes.md).
- Read: ADR 0011 (19 lines), ADR 0020 lines 14 to 26, `baseline.rs:33-42, 130-164, 199-225`.
- The brief for this map says "a spell change never re-runs monster curve rows". Point 4 is where the user confirms how far that goes.
- No code in this ticket. The agent never answers for the user.

## Resolution

