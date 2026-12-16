# Decision report: Regeneration policy for reference data (ADR 0033)

Ticket: [001](../tickets/001-regeneration-policy-adr-0033.md). Type: grilling, resolved in auto mode. The main thread ran `grilling` and `domain-modeling`, wrote each question with options and a recommendation, and a sonnet grilling subagent decided them, standing in for the user. Three rounds, 14 questions. No code.

## Decisions

| # | Question | Options | Choice | By |
|---|---|---|---|---|
| Q1 | What invalidates rows when rules change | one `RULES_EPOCH`; per-feature epoch table | One epoch; per-feature table deferred to 058 pending phase 1 measurements. Epoch constant carries a changelog comment | Recommendation, accepted by grilling subagent |
| Q2 | Who bumps it; fix on canary failure | ticket wording "bump or regen named rows"; cause decides the fix | Author bumps in the same commit, audit checks. Cause decides: changed code → bump + full rebuild; fingerprint gap → fix fingerprint, regen what it stales; nondeterminism → fix bug, keep failing run, no regen. Never a hand edit. Failure message names the causes | Main thread refined the ticket's wording; subagent accepted and added the failure-message condition |
| Q3 | Where rows live | committed JSON with per-row fingerprints; separate row files; local cache | Committed JSON, deterministic order, aggregates rebuilt from rows, ADR 0013 holds | Recommendation, accepted |
| Q4 | Do spell edits stale curve rows | yes via spell closure; no (today's gap) | Yes. Brief's "never re-runs curve rows" holds only for spells outside every curve closure (58/116 today + new spells). Closure follows summons and granted spells | Recommendation, accepted with closure condition |
| Q5 | Adoption of committed rows | stamp tables whose whole-file stamp is current; evidence for every row; full regen | Evidence for every row in all three tables, because d823112 hand-bumped the curve and panel stamps. Bit-for-bit differential run against the binary at the table's last generation commit (from git history). Rows whose data inputs changed, rows exposed to a rule changed since then, and rows that differ or lack evidence are regenerated at full fight count, never adopted (tightened after council round 1). Exposure from a mechanical check; undetermined exposure is regenerated. Provenance recorded. Larger canary after. Full regen only as fallback | Main thread found the hand bump and changed the recommendation; subagent accepted and added the exposure rule |
| Q6 | Stamp-only changes | — | Confirmed: touch nothing under `data/baseline/`. Generating engine version kept as provenance only; a test proves a version bump stales nothing | Recommendation, accepted |
| Q7 | When is a report stale | any row of the table; only rows it reads | Only rows it reads; report says how many and why; missing row counts stale; set computed by the reading code | Recommendation, accepted with conditions |
| Q8 | Policy version | one value in every fingerprint; split by feature | One value; constants hashed from the whole struct; split deferred with 058 | Recommendation, accepted |
| Q9 | Spell table's dependence on the panel | whole panel file; level's members | Level's members (fixture hash, shape, copies, seed, fixed order); cell numbers join only if ever read | Recommendation, accepted |
| Q10 | Fingerprint fields | — | Seed, fights, max rounds, lighting, copies, shape; lift rows add tested entry, cast level, upcast. Test enforces knob coverage. Assumptions out while rows run with none | Recommendation, accepted with enforcement test |
| Q11 | Glossary terms | — | Row, Row fingerprint, Rules epoch, Spell closure, Canary, Full rebuild, Row journal | Recommendation, accepted |
| Q12 | "Policy epoch" as a term | new term; keep policy version | Keep policy version; "policy epoch" on the avoid list | Main thread flagged the subagent's proposed term; accepted |
| Q13 | "Adopted row" as a term | glossary term; provenance note only | Provenance note only | Recommendation, accepted |
| Q14 | Fixture list for exposed rows in the ADR | list in ADR; general rule | General rule in ADR; lists in 013, 014, 018 from a mechanical check | Recommendation, accepted with mechanical-check condition |

## Documents

- `docs/adr/0033-row-fingerprints-and-the-rules-epoch.md`: new.
- ADR 0011: staleness sentence marked superseded by 0033. ADR 0020: both "Spell baseline" paragraphs point to 0033. ADR 0012: fingerprint sentence checked, holds per row, note added. ADR 0013: checked, holds, no edit.
- `CONTEXT.md`: seven terms added.

## Audit

Council audit, auto mode (two-seat: claude and gemini; gpt skipped both rounds, Copilot credits 18, at or under 20). Verdict: APPROVE in round 2 of 5.

Round 1, claude seat: APPROVE 8, four minor problems.
1. ADR 0011 note read as an amendment, not a supersession. Fixed: now "Superseded for staleness by ADR 0033", and it says a release no longer stales the curve.
2. CONTEXT "Spell closure" omitted granted spells. Fixed.
3. Timings (19/28/68 s) and "about 1.5 million fights" unsourced. Rebutted: the timings are the equality-pass costs in the map's Notes (map.md "Outcomes do not move"), and the fight count is in ticket 001's question. The seat dropped it in round 2.
4. "The audit checks both" named no audit. Fixed: it now names the ticket's own review loop, with the canary as backstop.

Round 1, gemini seat: DISAPPROVE 7. All six fixed in b44c431.
1. Blocking: adoption let a row adopt on a low-fight diff even when its data inputs had changed. Fixed: rows with changed inputs, rule exposure, a difference or no evidence are regenerated outright. This also settles minor 3 (stored-fight-count differential cost twice a regen).
2. Blocking: the per-level panel refusal was not in the ADR. Fixed: ADR 0033 defines it (refuse one level when a cell deciding its membership is stale), and ADR 0020's note says so.
3. Minor: see 1.
4. Minor: control-run fingerprint lacked the control spell level. Fixed.
5. Minor: closure said "the fixture". Fixed in CONTEXT.md to "every fixture in them". Granted spells were already fixed.
6. Minor: ADR 0020 "Report, as built" kept whole-table staleness. Fixed with a note.

Round 2, both seats on the hunks changed since round 1 (27e34fc..b44c431): claude APPROVE 8, gemini APPROVE 8. No blocking problems. Two minor problems, both declined:
- Claude: ADR 0013 carries no note pointing to 0033. Declined: the Done-when asks for 0013 to be "checked and noted", and the check is noted in ADR 0033's "Where rows live" bullet ("ADR 0013 holds") and in the Resolution. 0013's decision (embedded committed tables) is unchanged, so editing it would add nothing.
- Gemini: ADR 0033's spell-closure sentence still says "the fixture", while CONTEXT.md says "every fixture in them". Declined: CONTEXT.md is the canonical definition, and the sentence after it and the fingerprint bullet already cover multi-fixture rows. It is a wording-only fix, and making it would stale both approvals for no change in substance. Ticket 012, which builds the closure, should follow the CONTEXT.md wording.

## Map follow-ups for the master

- Decisions line for map.md.
- The map Notes and brief quote "a spell change never re-runs monster curve rows". Qualify it per Q4.
- Ticket 013's question says "Stamp the committed curve without re-running it". That is now adoption on evidence (Q5).
- Ticket 012: build the spell closure over every fixture in a row's fights, per CONTEXT.md.
- Surfaced tickets: none.
