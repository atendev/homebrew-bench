---
id: 064
title: Build shared-pool counter pricing
type: task
mode: AFK
status: closed
blocked_by: [066]
claimed: false
---

## Question

Build the decision from [Mage still reads easier than before counters](051-mage-still-reads-easier-than-before-counters.md): a counter from a per-day pool shared with a reserve-priced reaction also pays a use cost equal to the reaction reserve (policy v9).

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Read the Resolution of 051 first ("The rule", "Fallback", "Acceptance yardstick", "Records"), then its decision report: [../assets/051-mage-still-reads-easier-than-before-counters-report.md](../assets/051-mage-still-reads-easier-than-before-counters-report.md) and the evidence file [../assets/051-counter-ab-evidence.md](../assets/051-counter-ab-evidence.md).
- Edit `decide_counter` and the reason line. Bump the policy to v9 and the engine version. ADR 0019 gets the "as built" bullet 051 describes.
- Acceptance is the same-engine A/B yardstick in 051, with the gated rule first and the ungated fallback if it misses. If the fallback also misses, stop and surface a grilling ticket on counter pricing instead of tuning a constant.
- This is a regen ticket: do not batch it with the other regen tickets (048, 050, 062, 063). [Build spell-cast reaction effect pricing](067-build-spell-cast-reaction-effect-pricing.md) waits for it because both edit `decide_counter` and the policy version.
- Regenerate baselines with `nice -n 19` and `--threads 4` or lower, and diff every cell.

## Resolution

Built. A counter from a per-day pool shared with a reserve-priced reaction now also pays a `use` cost equal to the reaction reserve (policy v9, engine 0.1.67), together with ticket 066's one-round revive value on the spell-cast window (`origin`, redo gate, `revive 1 round` reason tag). The 051 same-engine A/B yardstick passes with the gated rule, so the ungated fallback was not needed: counters-on minus counters-off party wins at seed 20261102, 1000 fights, are Mage levels 2 to 4: -3, +3, -7; Archmage levels 5 to 9, 11, 12: +3, +17, -6, +21, +7, +18, +14, all inside the 30-win bound. The first gated build missed on the Archmage (levels 6 to 8 by 74, 67, 37 wins) because its counters were Cure Wounds revives valued at 2×; the 066 revive rule closed that gap, not a constant.

Baselines regenerated and diffed: the curve moves 3 of 341 fixtures (Mage 7 cells, Archmage 15, Lich 1), the spell panel 3 of 9 levels, the spell lift table 85 rows in 45 spells. 819 tests pass. `WindowTrigger::SpellCast.origin` is `#[serde(skip)]` so no saved prompt's state hash changes.

**Lich control: met per 066 (Lich cell moved, A/B in bound).** 066's Resolution, "Build" paragraph, says: "The Lich control changes: the revive value reaches unlimited counters, so its baseline may move. The build reports the Lich's baseline diff; if any Lich cell moves, it runs the same A/B for the Lich at those levels against the same 30-win bound." That supersedes 051's "empty Lich baseline diff" for this build. The Lich cell at level 16 moved 3 to 4 wins of 100, and the Lich A/B at levels 15 to 17 reads -2, +5, -57, inside the one-sided bound. Seed caveat: the attribution runs (use charge off, revive rule off) used the standalone seed 20261102, not the curve's per-fixture seeds, so they show the mechanism (8 to 7), not the curve cell's exact direction; the revive rule is the likely cause, and a rerun on the curve seeds was not done.

Council: full three-seat, four rounds, approved at round 4 (claude 8, gemini 8, gpt 8); no minor problems declined. Report: [../assets/064-build-shared-pool-counter-pricing-report.md](../assets/064-build-shared-pool-counter-pricing-report.md). Evidence: [../assets/064-counter-ab-evidence.md](../assets/064-counter-ab-evidence.md). Branch `t3/shared-pool-counter-pricing-build-2`, PR https://github.com/atendev/homebrew-bench/pull/29 against `wayfinder/spell-testing-master`. Engine 0.1.67 also appears on the 069 and 070 branches; the master renumbers at merge.

Timing: wall 2h39m, active 1h36m, user 0s, wait 43m, blocked 0s | setup 43s, implement 2h09m, audit 8m (4 rounds) | tools 245 (14 subagent) | limits 0, compactions 0, handoffs 3 | ctx peak 159k | cost $7.59 sonnet-5-5 + $0.03 haiku-5-5
