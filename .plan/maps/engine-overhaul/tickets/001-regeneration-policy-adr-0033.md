---
id: 001
title: Regeneration policy for reference data (ADR 0033)
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: true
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


Resolved in auto mode. The main thread wrote three rounds of questions with recommendations, and a grilling subagent decided them. Recorded in [ADR 0033](../../../../docs/adr/0033-row-fingerprints-and-the-rules-epoch.md).

1. **One rules epoch** replaces the crate version in every row fingerprint. The per-feature table waits in [Per-feature rules epochs](058-per-feature-rules-epochs.md) until phase 1 measures bump frequency and full-rebuild cost.
2. **Who bumps it.** The author of an outcome-moving change bumps the epoch, or the policy version for a policy change, in the same commit, and the audit checks it. When the canary fails, the cause decides the fix. Changed code: bump and run a full rebuild, never just the named rows. Fingerprint gap: fix the fingerprint, then regenerate what it stales. Nondeterminism: fix the bug, no regen. Never a hand edit.
3. **Rows live in the three committed JSON files**, a fingerprint on every row, embedded as today (ADR 0013 holds). The row journal is local and git-ignored.
4. **Spell edits stale every row whose spell closure holds the spell**, curve included. The brief's "a spell change never re-runs monster curve rows" holds only for spells outside every curve fight's closure (58 of 116 today, and every new spell). The master should correct that wording where the map quotes it.
5. **Adoption needs evidence for every row in all three tables.** The curve and panel stamps were hand-bumped in d823112, so a current stamp is not evidence. A row is adopted only after a bit-for-bit differential run against the binary at its table's last generation commit. A row is regenerated outright, never adopted, when its data inputs changed since then, when it is exposed to a rule changed since then, or when it differs or lacks evidence. Exposure comes from a mechanical check. Each row records its provenance.
6. **Stamp-only changes touch nothing** under `data/baseline/`. The generating engine version may stay as provenance, but staleness never reads it.
7. **A report is stale only by the rows it reads.** It says how many and why, a missing row counts as stale, and the reading code computes the set.
8. **The policy version stays one value in every fingerprint.** Constants are hashed from the whole struct.

Also settled: a lift row or control run fingerprints its own level's panel members, not the panel file. Every generation knob is in the fingerprint or on an explicit "not an input" list, and a test enforces that. Assumptions are not a field while reference rows run with none.

ADRs: 0011's staleness sentence and 0020's two "Spell baseline" paragraphs point to 0033. 0012's fingerprint sentence holds, now per row, with a note. 0013 holds unchanged and gets no edit. `CONTEXT.md` gains Row, Row fingerprint, Rules epoch, Spell closure, Canary, Full rebuild and Row journal. "Policy epoch" goes on the avoid list, and "adopted row" is not a term.

Tickets whose scope changes:
- [Row keys, spell closure and row fingerprints](012-row-keys-spell-closure-and-row-fingerprints.md): the closure follows summons and granted spells. Lift and control fingerprints cover their level's panel members. Constants are hashed from the whole struct. Add the knob-enumeration test.
- [Curve cells carry fingerprints](013-curve-cells-carry-fingerprints.md): "stamp the committed curve without re-running it" becomes adoption on differential evidence against the curve's last generation commit (7b0bfff, from git history), with exposed rows regenerated. Rows record provenance. Add a version-bump test that stales nothing. The monster batch report counts stale rows among those it reads.
- [Lift rows and control runs carry fingerprints](014-lift-rows-and-control-runs-carry-fingerprints.md): the same adoption rule for the panel. Generation refuses one level, when a panel cell deciding its membership is stale, not the whole table on the panel stamp. The `--test-spell` report counts stale rows among those it reads.
- [Canary: bench baseline verify](015-canary-bench-baseline-verify.md): the failure message names the three causes and forbids hand edits. A failing nondeterminism run is kept as evidence. It runs on a larger sample after adoption.
- [Incremental generation with a full rebuild option](016-incremental-generation-with-a-full-rebuild-option.md): `--full` is the response to an epoch or policy bump, and a partial regen never repairs a canary failure caused by changed code.
- [Generator CLI: selectors, dry run and one job pool](017-generator-cli-selectors-dry-run-and-one-job-pool.md): unchanged. The ADR 0033 provenance and evidence rules apply to rows it writes.
- [First incremental regen turns main green](018-first-incremental-regen-turns-main-green.md): its differential run is now the one adoption procedure for all three tables. Exposure lists come from a mechanical walk, and rows of undetermined exposure are regenerated.
- [Panel cells as stored rows](019-panel-cells-as-stored-rows.md): a cell's numbers changing without a membership change stales no lift row.
- [Stored control outcomes for spell tests](020-stored-control-outcomes-for-spell-tests.md): if it goes ahead, the stored outcomes are rows under ADR 0033.
- [Per-feature rules epochs](058-per-feature-rules-epochs.md): stays optional. It is taken up only on phase 1's measurements, and it also covers splitting the policy version by feature.

Surfaced tickets: none.

## Handoff

Branch `t3/regeneration-policy-reference-data`. Context hit the 150k limit before audit round 2.

Done: grilling (3 rounds, every answer settled), ADR 0033, ADR 0011/0012/0020 notes, CONTEXT.md terms, Resolution above, and the decision report at `assets/001-regeneration-policy-adr-0033-report.md`. Council round 1 (auto, two-seat; gpt skipped, Copilot credits 18): claude APPROVE 8 (4 minor: 3 fixed, 1 rebutted), gemini DISAPPROVE 7 (2 blocking, 4 minor: all fixed in b44c431).

Left, in order:
1. Council round 2, the next round of five. Dispatch gemini (dissenter) and claude (its approval went stale after the fixes) together, with the changed hunks `git diff 27e34fc..b44c431`. Give claude its rebuttal: the 19/28/68 s timings come from map.md's "Outcomes do not move" note, and "1.5 million fights" comes from this ticket's question.
2. On APPROVE, add round 2 to the report's Audit section, set `status: closed` and `claimed: false`, delete this section, run the Timing close, commit, push and return DONE.

Read first: `docs/adr/0033-row-fingerprints-and-the-rules-epoch.md` and the report.
