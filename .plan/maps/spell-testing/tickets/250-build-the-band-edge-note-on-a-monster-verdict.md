---
id: 250
title: Build the band-edge note on a monster's verdict
type: task
mode: AFK
blocked_by: [248]
claimed_by: wayfinder-master
claimed_at: 2026-12-30T17:59:07Z
---

## Question

Build the band-edge note 248 decided. Its brief and done-when list are in 248 under "For the build ticket". No fight, baseline row or epoch changes. Monster testing sits outside this map's scope and blocks nothing.

## Notes

- Skills: `tdd`, `code-review`.
- Source: [248](248-should-a-monster-verdict-say-when-it-is-close-to-a-band-edge.md).

## Answer

Built as [248](248-should-a-monster-verdict-say-when-it-is-close-to-a-band-edge.md) decided, points 2 to 7. A monster verdict close to a band edge now carries `comparison.band_edge_note` in the JSON and shows it beside the verdict in the HTML report. The verdict prints its four rates to one decimal, and the effective CR text says new dice can move it by a level. ADR 0011, the glossary and `batch-mode.md` step 2 are updated.

The council found one bug, now fixed: the monster's win rate was printed from a value already rounded to a whole percent, so 946 wins of 1000 read 95.0%.

The Wilson interval is now one function, `baseline::wilson`, which the spell panel's cell check also calls.

No fight, baseline row or epoch changed, and nothing was regenerated. `bench baseline status` read the same before and after. All tests pass, and no test is over 10 s. Report: [250 report](../assets/250-build-the-band-edge-note-on-a-monster-verdict-report.md).
