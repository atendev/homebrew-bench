# 248 decision report

Grilling ticket, run in auto mode. An opus stand-in answered in the user's place, in two rounds. No engine code, data or regen.

| Question | Options | Choice | Who |
|---|---|---|---|
| What to do about verdicts that new dice change? | nothing, mark them, 1000 fights by default, both when marked | mark them | stand-in, as recommended, with limits on the wording |
| What counts as a change? | any change of verdict kind, only a change of direction | direction | stand-in, as recommended |
| Mark effective CR and every level too? | headline only, effective CR, every level | headline only, plus one fixed sentence by effective CR | stand-in, softened the sentence |
| Mark the fixtures' closeness? | yes, no | no, but record it and print one decimal | stand-in, disagreed with the reason given and added both |
| Which rule? | 80% interval, count of fights, flip percentage | 80% interval | stand-in, as recommended |
| Where does it show? | boolean plus text, one text field, new verdict kinds | one text field | stand-in, changed the recommendation |
| Wording? | see the ticket | rerun keeps the user's options and this report's effective CR | stand-in, corrected a false claim that a one-level run gives no effective CR |
| Same seed for the rerun? | same, new | new, because the default report folder is named by monster and seed, so the same seed would write over this report | main thread, after the rounds |
| Below 100 fights? | show both notes, hide one | show both | stand-in, as recommended |
| Glossary and ADR? | now, with the build, new ADR | ADR 0011 bullet now, glossary with the build | stand-in, changed the recommendation; also renamed the term to band-edge verdict |
| Where does the build go? | a ticket on this map, leave to the user | a small ticket on this map, marked outside its scope | stand-in, as recommended |

## Measurement

Engine 0.1.132, commit 90fb2b25, `fast` build from the main checkout. All 341 SRD monsters, each at the party level its headline uses, 100 fights on each of master seeds 1001 to 1020. Unmodeled abilities were ignored as in the curve. No report called the baseline stale. The [script](248-verdict-edge.py) prints every figure below from the [saved runs](248-verdict-edge-runs.json), and can fight them again.

| Between two runs, of 341 | Mean of ten pairs | Range |
|---|---|---|
| Verdict changed | 68.1 | 56 to 75 |
| Direction against the fixtures changed | 49.2 | 40 to 56 |

| Rule | Marks, of 341 | Change direction, marked | Unmarked | Changes caught |
|---|---|---|---|---|
| Interval, z = 0.67 | 32 | 45% | 10.9% | 30% |
| Interval, z = 1.0 | 89 | 36% | 6.2% | 67% |
| **Interval, z = 1.28** | 93 | 35% | 6.1% | 68% |
| Interval, z = 1.4 | 93 | 35% | 6.1% | 68% |
| Interval, z = 1.44 | 298 | 15% | 7.4% | 93% |
| Interval, z = 1.96 | 303 | 15% | 7.2% | 94% |
| Within one fight of an edge | 65 | 38% | 8.4% | 51% |

Between z = 1.4 and 1.44 the interval on 0 deaths in 100 fights reaches 2%, so nearly every flawless run is marked. At z = 1.28 the rule marks 25 of 27 easier, 51 of 232 matching, 16 of 27 harder and 0 of 55 no threat verdicts.

With 1000 fights, 13 of 341 change direction between two runs instead of 49. Of 90 marked at 100 fights, 25 are still marked at 1000 other fights.

## Limits

The rule was chosen and scored on the same twenty runs, all of SRD monsters. Its result barely moves for z from 1.0 to 1.4, so it is not finely tuned to them. It treats wins and deaths as separate. The effective CR figures come from resampling the committed curve, not from reruns.

## Audit

Council of one: Claude (opus 5.6), round 1, approved (9), no problems raised. Gemini was skipped (1% of its 5-hour quota left) and GPT was skipped (17 Copilot credits left, more than 20 needed). None declined.

## Surfaced

Build the band-edge note on a monster's verdict: a small build ticket outside this map's scope, blocked by nothing. Its brief is in the ticket, under "For the build ticket".
