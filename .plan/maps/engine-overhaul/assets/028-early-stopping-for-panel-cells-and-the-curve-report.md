# 028 Early stopping for panel cells and the curve: decision report

Grilling ticket, resolved in auto mode. The main thread wrote the questions, options and evidence. One grilling subagent (sonnet) decided over two rounds. The council (single-mode, Claude seat) audited. No engine code, no regen, no fights run.

## Evidence

The main thread computed the stopping rule exactly with `assets/028-early-stopping-dp.py` (dynamic programming over checkpoints, no simulation). For a cell with final wins W of 100, it assumes the fights arrive in a random order and gives the chance the rule stops the cell early, and the expected fights it runs. Savings use the 3,069 curve cells at the panel's levels (1, 3, ..., 17) as a proxy for panel singles, as the architecture audit did. 93 of them end in the band. Group cells are not modeled. Cost is `rounds_median` times fights.

| interval | check step | all-win stops at | all-loss stops at | worst risk, W 40..80 | worst risk, W 50..70 | fights kept | fight-rounds kept |
|---|---|---|---|---|---|---|---|
| 99% | 5 | 30 | 10 | 8.5e-3 | 7.5e-4 | 32% | 37% |
| 99% | 10 | 30 | 10 | 7.0e-3 | 6.3e-4 | 32% | 38% |
| 99% | 20 | 40 | 20 | 2.2e-3 | 4.5e-5 | 42% | 46% |
| 99.9% | 5 | 45 | 20 | 5.2e-5 | 1.8e-7 | 46% | 50% |
| 99.9% | 10 | 50 | 20 | 4.1e-5 | 1.6e-7 | 51% | 54% |
| 99.9% | 20 | 60 | 20 | 1.1e-5 | 8.8e-8 | 59% | 60% |
| 99.99% | 10 | 70 | 30 | 1.8e-7 | 1.2e-10 | 68% | 68% |

An all-win prefix of n fights has Wilson lower bound n/(n+z²). It clears 0.80 only when n > 4z², so n ≥ 44 at z = 3.291. That is why the ticket's 10 to 15 CPU-min estimate does not hold at 99.9%.

Code facts checked: `spell_panel::generate` gives a group cell to every single with `win_rate > 0.80 + 1e-9`. `select` ranks only `in_band` members. A fight's seed is `derive_fight_seed(master_seed, (level-1)*fights + i)` (`batch::fight_index`), so it depends on the per-level fight count passed to `run_fights`. Ticket 019 stores every panel cell with wins, fight count and fingerprint, so after it a full panel pass happens only on a rule change.

## Decisions

| # | Question | Options | Choice | Made by | Audit |
|---|---|---|---|---|---|
| 1 | Panel early rejection at all? | yes; no (saving lands only on rule-change regens, after 019) | Yes. The subagent called it marginal, about 5 wall-min, so it asked for a value floor (decision 10) | main thread recommended, grilling subagent accepted | see Audit |
| 2 | Interval and confidence | Wilson 99%, 99.9%, 99.99%; Clopper-Pearson 99.9% | Two-sided 99.9% Wilson, z = 3.291. 99% saves about 7 CPU-min more at about 170 times the edge risk | main thread, accepted | |
| 3 | Check step | every fight; 5; 10; 20 | Every 10 (checks at 10 to 90). Every 5 saves 4 points more, with twice the looks | main thread, accepted | |
| 4 | Seeds of a chunked cell | nominal 100 in the fight index; chunk size as `fights` | Nominal 100. The chunk size changes seeds for levels above 1 and breaks equality | main thread, accepted | |
| 5 | Rule in the fingerprint? | panel cell fingerprint input; `RULES_EPOCH` bump; neither | Panel cell fingerprint input. A bump stales curve and lift for nothing, and leaving it out lets cells made under an old rule pass as current | main thread, accepted | |
| 6 | Canary for a stopped cell | replay k fights with nominal indices, bit equality, and the rule stops at k | Accepted. The subagent added: a cell that ran 100 has no check that rejects, and 034 tests it | main thread, subagent amended | |
| 7 | Group trigger | stop side decides; partial rate decides | The existing `win_rate > 0.80` test decides. A stopped cell's partial rate lies outside the band (a Wilson interval contains its point estimate). 034 checks that nothing else reads a non-member's fight count | main thread, subagent flagged the check | |
| 8 | ADR 0020 note wording | draft; edits | Draft with the subagent's edits: per-cell risk, seeds kept, "stopped anyway" in place of "by mistake", and the saving tied to whole-panel reruns. Text in the ticket's Resolution | main thread drafted, subagent edited over two rounds | |
| 9 | Curve early stopping | yes with ADR 0011 amendment and full regen; no and move fog to Out of scope; no and keep fog | No. Fog line moves to Out of scope with the reason and the 45% figure. Recording an early-stopped unanimous cell as 100/100 was rejected: it invents fights and breaks the canary | main thread, accepted. The subagent first asked to keep it as fog and withdrew that in round 2 | |
| 10 | The 10 to 15 CPU-min estimate | record about 23 and measure; add a floor | Corrected to about 23 CPU-min (proxy). Floor: 034 first runs the same computation on 019's stored cells. Below 15 CPU-min saved, or below 35% of the measured pass, 034 closes without code | subagent proposed the floor, main thread made it a pre-build check, subagent accepted | |

The subagent's missed questions were answered in round 2. Stopped cells never reach the ranking or the spellcaster swap, because they lie outside the band. 019's rows already store fight counts. The proxy-versus-real gap is handled by the floor check, which reads real cells.

## For the master

- Ticket 034 needs these amendments: the floor check as step one, the nominal-count seeds, the rule in the panel cell fingerprint, the canary check, and the expected pass of about 23 CPU-min.
- Move the fog line "Fewer curve fights" to Out of scope.
- No new tickets. No ADR change in this ticket: 034 adds the ADR 0020 note, and ADR 0011 stays as written.

## Audit

Council single-mode, Claude seat only (Gemini and GPT seats are out of quota).

- Round 1: APPROVE, 8, two minor problems. (1) The 43-to-23 CPU-min saving was stated as if measured, though it rests on the curve proxy. Fixed: the ticket now labels it a proxy estimate and says 034's value floor replaces it with numbers from real cells. (2) The ticket said the fog line "moves" to Out of scope, but map.md is not in this diff. Fixed: it now says the master should move it.
- Round 2 (confirming): APPROVE, 9, no problems.
- Declined: none.

Deslop: the diff holds no engine code, only the ticket, this report and a small analysis script, so the deslop pass found nothing to remove.
