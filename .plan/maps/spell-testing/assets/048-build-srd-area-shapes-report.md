# Decision report: Build SRD area shapes (ticket 048)

Built the shapes decided in ticket 033. Engine 0.1.74 (base 0.1.73). Audit: single-mode council (Gemini weekly quota used up, Copilot at 20 credits), claude seat only, haiku. Round 1 APPROVE 8, round 2 APPROVE 8.

## Decisions

| Question | Options | Choice | Made by |
| --- | --- | --- | --- |
| Which shapes | per ticket 033 | fireball sphere r20 target_point; shatter sphere r10 target_point; burning-hands cone 15 self_; lightning-bolt line 100x5 self_; save becomes the Area's inner effect; target_count unset; scaling stays effect_index 0 | ticket 033 (grilling), implementer |
| Guard scan: how to find a shape noun in the "each creature in a/the ..." sentence | substring match, whole-word match | whole word after round 1 flagged "outline" matching "line" | implementer, council seat |
| Two engine tests read fireball as a plain SavingThrow | change tests to look through Area, or leave fireball out | tests now match `Effect::Area` and check the inner save (DC 15, 8d6) | implementer |
| Version | bump or not | 0.1.73 to 0.1.74 (marks the curve stale, per 033) | ticket 033 |
| Seats | full council, single | single: `get_usage` council.mode single | auto rule |

## Regeneration (all `--threads 4`, 100 fights per cell, base seeds unchanged)

Order: curve, rebuild, panel, rebuild, spell lift. `bench baseline status` reports ok.

**Curve (341 fixtures).** 91 cells changed win count: 19 up, 72 down, largest rise +7 and largest fall -12 of 100. Cells moved at party levels 3 to 20, most at 5 to 9 and 12. Largest: adult-blue-dragon P10 73 to 61, ancient-blue-dragon P14 13 to 20, P19 92 to 85, P12 0 to 4, archmage P5 39 to 35. **No cell crossed 50 wins, so no direction-of-win change.** About 1,650 values moved in all, mostly dpr_median and death counts, plus the engine_version fingerprint. The cause of the fall-heavy pattern was not investigated. Tactics can catch engaged allies with the medium and large areas (ticket 033 noted this).

**Spell panel.** Members changed at 10 of the odd-level slots (P3 group, P5 group, P7 single and group, P9 single and group, P11 single and group, P13 group, P17 single), plus the P17 spellcasting fixture. The panel follows the curve's control win rates, so these are consequences of the curve moving, not of any spell entry.

**Spell lift (94 spells, 355 rows, 214 measured, 94 never cast, 47 not measured).** The four spells, headline rows (win lift, then group lift):

| Spell | Row | Old lift | New lift | Old group | New group |
| --- | --- | --- | --- | --- | --- |
| burning-hands | P1 | +0.072 | +0.138 | +0.030 | +0.163 |
| shatter | P3 | -0.003 | +0.093 | -0.040 | +0.153 |
| fireball | P5 | -0.060 | +0.042 | -0.210 | -0.007 |
| lightning-bolt | P5 | -0.110 | +0.088 | -0.310 | +0.087 |

Direction changes at headline rows: shatter (zero to positive), fireball (negative to positive, interval now spans zero) and lightning-bolt (negative to positive). Burning-hands stays positive. Upcast rows: burning-hands P3 -0.045 to +0.070, P5 -0.043 to -0.060; lightning-bolt P13 -0.002 to +0.018, P15 -0.005 to +0.035; fireball P13 +0.015 to +0.048. Casts rise on most rows (fireball P17 3 to 134, lightning-bolt P17 1 to 146).

115 other measured rows moved, mostly inside their intervals from the panel change. Lift signs flipped on acid-arrow P7, bless P5, chill-touch P1, cone-of-cold P11, guiding-bolt P5 and P7, hypnotic-pattern P5, ice-knife P7, magic-missile P7/P9/P11, mind-spike P3/P7/P11, poison-spray P5, ray-of-frost P1, scorching-ray P7/P11, starry-wisp P1, vitriolic-sphere P9. Status changes: guiding-bolt P11 and hold-person P13 never_cast to measured, sacred-flame P1 measured to never_cast. None of these spells' entries changed.

## Other changes

- `.agents/skills/homebrew-bench/references/spell-intake.md`: one line, a spell that puts each creature in a shaped area gets an `area` effect, copying fireball or cone-of-cold.
- CHANGELOG entry for 0.1.74. No ADR, no CONTEXT.md change, per 033.
- Tests: 786 lib tests pass, plus all other suites. The two guard tests are new.

## Audit

- Round 1 (claude 8): minor, CHANGELOG does not list moved cells. Declined: the ticket's resolution and this report record them, as 033 asked. Minor, substring match for "line" would catch "outline". Fixed with whole-word matching.
- Round 2 (claude 8): minor, whole-word matching misses plurals. Declined: SRD shape nouns are singular ("a 15-foot Cone"), the scan finds all five current entries, and the test asserts it.

Minor problems declined: 2.
