---
id: 248
title: Should a monster's verdict say when it sits close to a band edge?
type: grilling
mode: HITL
blocked_by: []
claimed_by: wayfinder-master
claimed_at: 2026-12-30T16:45:24Z
---

## Question

New dice alone change 63 to 78 of the 341 headline monster verdicts. Should a verdict say when it sits close to a band edge?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [241](241-should-a-small-threat-gap-decide-whom-every-foe-attacks.md) (report: ../assets/241-should-a-small-threat-gap-decide-whom-every-foe-attacks-report.md). Monster testing sits outside this map's scope; added here so it is not lost.

## Answer

Yes. The headline monster verdict gets a note when it sits close to a band edge. No fight result, baseline row, epoch or default changes, and no regen. This ticket writes no engine code; the build is a separate ticket. All choices were made in auto mode. Measurements and options: [248 report](../assets/248-should-a-monster-verdict-say-when-it-is-close-to-a-band-edge-report.md).

1. **Mark it, and do not fight more by default** (decided in auto mode). Over twenty reruns of all 341 SRD monsters, new dice changed 68 verdicts between two runs on average. 19 of those are only no threat against easier, which is one PC death. The other 49 changed direction against the fixtures, and none went from harder to easier. At 100 fights the Low edge lies between 1 and 2 deaths, so one death decides many verdicts.
2. **The rule** (decided in auto mode). Take a Wilson interval at z = 1.28 (80%) on the monster's win rate and on its death rate, from its own fight count and unrounded. Band the best corner (high wins, low deaths) and the worst corner (low wins, high deaths) with `Band::of`. The verdict is close to an edge when the two corners read in different directions (below, same as, above) against the fixtures' band. It marks 93 of 341. Marked verdicts change direction on a rerun 35% of the time, unmarked ones 6%, and it catches 68% of the changes. A 95% interval marks 303, so it says nothing. The 80% is a tuning value, not the chance that a verdict is right.
3. **No threat against easier is not marked** (decided in auto mode). Both say the monster is below the fixtures.
4. **The note** (decided in auto mode). One optional string on `Comparison`, `band_edge_note`, null when unmarked or when the verdict is `unavailable`. `verdict_kind` keeps its values. Text, with the verdict's own level: "Close to a band edge: new dice alone could change this verdict. For a steadier reading at party level 2, run the same command with a new seed and `--levels 2 --fights 1000`, and keep the effective CR from this report." At 1000 fights or more, only the first sentence. It must not say that more fights settle it (25 of 90 marked verdicts stay marked at 1000), nor that an unmarked verdict is certain. It appears with the verdict in the HTML report, and the agent says it with the headline (`batch-mode.md`, step 2).
5. **Effective CR and the level table get no mark** (decided in auto mode). The report's effective CR text gains one fixed sentence: "New dice can move this by a level." Resampling the curve moves it in about 70 of 341 monsters, by more than one level in about 6.
6. **The fixtures' side is a named limit, not a mark** (decided in auto mode). The table does not change between reports, so new dice cannot move it. It does sit near the 2% death edge at many CRs: CR 7, 12, 16 and 19 read Low at 1.5% to 1.9%, and CR 8, 9, 11 and 14 read Moderate at 2.1% to 2.4%. CR 21 reads High at exactly 15%. A regen can flip those bands. So the verdict sentence prints all four rates to one decimal.
7. **Below 100 fights** (decided in auto mode) the thin-data warning and the note may both show. At 80 fights or fewer, even a monster that won nothing and killed nobody is marked against Low or Moderate fixtures.
8. **Records** (decided in auto mode). ADR 0011 has the decision, marked not yet built. The glossary entry goes in with the build.

Excluded: leaving it alone, 1000 fights by default (a 20-level ogre batch took 0.5 s and 1000 fights at one level 0.3 s, so about 60% more), extra fights only when marked, a count rule (within one fight of an edge catches 51%), a stated flip percentage, new `verdict_kind` values, and a new ADR. Comparing rates instead of bands would address the cause, but it is a redesign of monster testing, outside this map, and gets no ticket.

### For the build ticket

Small, outside this map's scope, blocks nothing. Implements points 2 to 7. Glossary entry for `CONTEXT.md`:

> **Band-edge verdict**:
> A headline verdict that new dice alone could plausibly turn, because the monster's win rate or death rate sits close to a difficulty band edge. It covers the monster's own fights, not the fixtures'.
> _Avoid_: Close verdict, borderline monster

Done when:

- Tests at 100 fights, all won: against Moderate and Low fixtures 1 and 3 deaths are marked, 0 and 4 are not. Against High fixtures none of the four is marked.
- Tests at 80 and 81 fights, all won with no death: marked at 80 against Low and Moderate fixtures, not against High; not marked at 81.
- A monster with no claimed CR, or no fixtures near it, gives a null note.
- At 1000 fights a marked verdict shows only the first sentence.
- The note is in the JSON and the HTML; the four rates have one decimal; the effective CR sentence is in the HTML.
- `batch-mode.md` step 2 and the glossary are updated, and ADR 0011's bullet no longer says not yet built.
- `bench baseline status` reads the same before and after.
