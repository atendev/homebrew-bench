---
id: 028
title: Early stopping for panel cells and the curve
type: grilling
mode: HITL
status: open
blocked_by: [018]
claimed: false
---

## Question

Two ways to run fewer fights trade a little certainty for speed. The user decides each.

1. **Panel cells.** The panel runs 100 fights in each of about 5,600 cells to find the few the control party wins 40 to 80% of the time. Most cells are far outside that band. May a cell stop early once a conservative interval (for example 99.9% Wilson) lies wholly outside the band? Cells still in contention get all 100 fights, so stored members keep 100. Estimated saving: the panel pass drops from about 43 CPU-min to 10 to 15. Risk: a borderline cell could stop early and change the selection. The check is that the new panel equals the committed one.
2. **Curve cells.** 87% of the 6,820 curve cells are unanimous (100 of 100, or 0 of 100). Stopping them early would save about 45% of fight-rounds. But pooled cell rates sum wins over fights (`baseline.rs:533-537`), so unequal fight counts re-weight the pools and move difficulty bands. It contradicts ADR 0011's fixed 100 fights and needs an amendment, a full curve regen and a calibration check. Is this on the table at all?

Recommended: yes to 1, with the equality check. No to 2; the architecture audit calls it speculative.

## Done when

- [ ] Both answers are recorded.
- [ ] If 1 is yes: the interval and its confidence are fixed, and the wording of the ADR 0020 note is agreed.
- [ ] If 2 is yes: a build ticket and an ADR 0011 amendment are surfaced, and the fog line in the map is cleared.

## Notes

- Skills: `grilling`, `domain-modeling`.
- Sources: A10, architecture audit section 6 question 4, data analysis M5.
- [Panel early rejection](034-panel-early-rejection.md) builds point 1.

## Resolution

