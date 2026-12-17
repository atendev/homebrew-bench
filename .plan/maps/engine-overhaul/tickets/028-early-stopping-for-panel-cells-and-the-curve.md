---
id: 028
title: Early stopping for panel cells and the curve
type: grilling
mode: HITL
status: closed
blocked_by: [018]
claimed: true
---

## Question

Two ways to run fewer fights trade a little certainty for speed. The user decides each.

1. **Panel cells.** The panel runs 100 fights in each of about 5,600 cells to find the few the control party wins 40 to 80% of the time. Most cells are far outside that band. May a cell stop early once a conservative interval (for example 99.9% Wilson) lies wholly outside the band? Cells still in contention get all 100 fights, so stored members keep 100. Estimated saving: the panel pass drops from about 43 CPU-min to 10 to 15. Risk: a borderline cell could stop early and change the selection. The check is that the new panel equals the committed one.
2. **Curve cells.** 87% of the 6,820 curve cells are unanimous (100 of 100, or 0 of 100). Stopping them early would save about 45% of fight-rounds. But pooled cell rates sum wins over fights (`baseline.rs:533-537`), so unequal fight counts re-weight the pools and move difficulty bands. It contradicts ADR 0011's fixed 100 fights and needs an amendment, a full curve regen and a calibration check. Is this on the table at all?

Recommended: yes to 1, with the equality check. No to 2; the architecture audit calls it speculative.

## Done when

- [x] Both answers are recorded.
- [x] If 1 is yes: the interval and its confidence are fixed, and the wording of the ADR 0020 note is agreed.
- [x] (Not needed: 2 is no.) If 2 is yes: a build ticket and an ADR 0011 amendment are surfaced, and the fog line in the map is cleared.

## Notes

- Skills: `grilling`, `domain-modeling`.
- Sources: A10, architecture audit section 6 question 4, data analysis M5.
- [Panel early rejection](034-panel-early-rejection.md) builds point 1.

## Resolution

Resolved in auto mode: the main thread wrote the questions and the evidence, a grilling subagent decided over two rounds, and the council audited. Full record in [the report](../assets/028-early-stopping-for-panel-cells-and-the-curve-report.md). The numbers come from an exact computation in [028-early-stopping-dp.py](../assets/028-early-stopping-dp.py), not from fights.

**Point 1, panel cells: yes.** The saving is smaller than this ticket estimated, and [Panel early rejection](034-panel-early-rejection.md) must clear a value floor before it is built.

- **Rule.** Check a cell after 10, 20, ..., 90 fights. Stop at the first check where the two-sided 99.9% Wilson interval (z = 3.291) on its win rate lies wholly outside [0.40, 0.80]. A cell still in contention runs all 100.
- **Risk, per cell.** For a cell that would end in the band, given its final wins and a random order of its fights: at most 4.1e-5 at the band's edge (40 or 80 wins), at most 1.6e-7 between 50 and 70 wins, where members sit.
- **Saving, corrected (a proxy estimate, not a measurement).** Proxy: the 3,069 curve cells at the panel's levels. Singles only, groups not modeled, cost is rounds times fights. All-win cells stop at 50, all-loss cells at 20. The rule keeps 51% of fights and 54% of fight-rounds, so the panel would go from the audit's 43 CPU-min to about 23, not 10 to 15. 034's value floor replaces both figures with numbers from the real cells. Only a 99% interval reaches about 16 CPU-min, at about 170 times the edge risk (7.0e-3 per edge cell).
- **Seeds.** Chunks use the nominal 100 in the fight index (`fight_index(level, i, 100)`), so a stopped cell's fights are the first fights of today's run. Calling `run_fights` with the chunk size changes seeds for levels above 1.
- **Fingerprint.** The rule (confidence and check step) is an input to every panel cell's row fingerprint. Changing it stales panel cells only. No `RULES_EPOCH` bump.
- **Canary.** `verify` replays a stopped cell's stored k fights with nominal-count indices, demands bit equality, and demands that the rule stops at k: no earlier check rejects, and the check at k does. A cell that ran 100 has no check that rejects.
- **Selection.** A Wilson interval contains the point estimate, so a stopped cell's partial rate lies outside the band. `in_band` is false for every stopped cell, so the ranking and the spellcaster swap never read one. A cell stopped above the band has a rate above 0.80, so the existing `win_rate > 0.80` test still gives it its group cell.
- **Value floor.** Before writing code, 034 runs the same computation on the cells that [Panel cells as stored rows](019-panel-cells-as-stored-rows.md) stores (real singles and groups, weighted by stored rounds if present, else by fights). If the expected saving is under 15 CPU-min or under 35% of the measured panel pass, 034 closes as not worth it with a line in the map. The exact-equality check stays the correctness gate.
- **ADR 0020 note**, agreed wording, added by 034 as a bullet after "Fight count and interval, as built":

  > **Early rejection, as built (engine-overhaul ticket 034).** A panel cell runs its fights in seed order and is checked after 10, 20, ..., 90 fights. It stops at the first check where the two-sided 99.9% Wilson interval on its win rate lies wholly outside the 40 to 80% band. Its fights keep today's seeds, so a stopped cell's fights are the first fights of the full run, and a cell still in contention runs all 100. Every member therefore keeps the panel's full count, and lift rows do not change. A stopped cell is stored with the fights it ran, and the rule is part of its fingerprint. A fixture stopped above the band counts as beaten more than 80% of the time for the group shape. A fixture that would have ended in the band is stopped anyway about 4 times in 100,000 or less per cell when it ends at the band's edge, and under 2 in 10 million when it ends between 50 and 70%. The rule saves most when the whole panel reruns, after a rule change; a fixture edit reruns only that fixture's cells, so it saves little.

**Point 2, curve cells: no.** Unequal fight counts re-weight pooled rates (`baseline.rs:533-537`) and move difficulty bands, which the map's Out of scope forbids. ADR 0011 fixes 100 fights per cell. Curve rows already regenerate per row, so a full curve pass happens only after a rule change. No one has defined the calibration bar the change would need. Recording a unanimous cell that stopped early as 100 of 100 was rejected: it invents fights and breaks the canary. No build ticket and no ADR 0011 amendment. The fog line "Fewer curve fights" should move to Out of scope (a master edit; this ticket leaves map.md alone) with this reason and the audit's figure of about 45% of curve fight-rounds, for a later map whose scope allows outcome changes.

**For the master.** Amend [Panel early rejection](034-panel-early-rejection.md): the value floor as its first step, the nominal-count seeds, the rule in the fingerprint, the canary check above, and the expected panel pass of about 23 CPU-min in place of 10 to 15.

Timing: wall 5m, active 5m, user 0s, wait 0s, blocked 0s | grill 4m, audit 1m (2 rounds) | tools 29 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 121k | cost $2.05 opus-5-5 + $0.01 haiku-5-5 + $0.16 sonnet-5-5
