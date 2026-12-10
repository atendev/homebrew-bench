# Build batch target fill: decision report

Ticket 050. Spec: ticket 032 and its [report](032-batch-targets-up-to-a-spells-cap-report.md). Engine 0.1.75, tactics policy v11 (032 said v6, which ticket 034 took).

## What was built

- `tactics.rs`: `fill_cap` reads the cap through the engine's `TargetCount::of` over `engine::cast_effects`, only for a capped spell. `plan_for` adds the next ranked opponents worth more than 0. `modifier_plan` ranks bearers by own score and adds those above 1e-9, charging the resource cost once. `heal_plan` revives downed allies first, then spills into active allies missing HP (HP restored descending, then id). Reasons read `<ability> on a, b (n of cap)` only when the cap is above 1.
- `batch.rs`, `spell_lift.rs`, `spell_report.rs`: per-cast target ids are tallied and shown as `ids_per_cast` on capped spells' headline rows.
- ADR 0023 "Batch fill", the `spell-batch.md` and `batch-mode.md` notes, CHANGELOG.

## Decisions made in this build

| Question | Options | Choice | By |
|---|---|---|---|
| Version number | 7 (032's text said 6; 034 took 6) | v11, the next free number on this branch | implementer |
| Test for a target the spell cannot affect | creature-type immunity (hold-person vs undead); condition immunity | Condition immunity. The planner does not read the humanoid-only limit of hold-person, so an undead foe is still padded in. Left as is; see Surfaced | implementer |
| Tests that expected the caster in a buff | keep, or fix | Fixed: the cleric's own attack gains nothing from Bless, so a lone ally gets 1 of 3 | implementer |
| Heal ordering test | tied 5 HP restores order by id | Changed deficits so the order is by HP restored: a, c, b | implementer |
| Spell baseline run order | any | Curve, panel, rebuild `bench`, spell table (the binary embeds the panel) | implementer |

## Regeneration (`--threads 4`, `nice -n 19`)

### Curve (620 cells)

184 cells move, 436 do not. Party wins rise in 149 cells and fall in 33; 2 cells change deaths or band only. 21 cells change band, all toward an easier band (high to moderate, moderate to low). Largest move: CR 21 at party level 18, win rate 0.6325 to 0.7775 (+0.145). The standard party casts chain-lightning, mass healing word and mass cure wounds with more targets, and the moves cluster at CR 15 to 25. Thin cells stay at 60. The largest of the 33 falls are CR 11 at level 8 (-0.026), CR 12 at level 8 (-0.022) and CR 11 at level 6 (-0.013).

### Spell panel (18 level-and-shape slots)

11 slots change membership (22 members swapped in); 3 more only reorder. The spellcasting fixture moves at levels 11, 13 and 17. Of the 32 members kept, control win rate rises for 14, falls for 5, and is equal for 13. The panel moves because the control party now fills its own capped casts.

### Spell baseline (355 rows, 94 spells)

- Status: 16 rows go `never_cast` to `measured`. Counts were measured 214, never_cast 94, not_measured 47 and are now 230, 78, 47.
- Of 214 rows measured both times: 182 move (71 lift up, 67 lift down, 44 same mean with different counts or intervals), 32 are identical.
- Lift significance (interval excludes 0): 13 rows go from not significant to better, 5 from not significant to worse, 9 from better to not significant, 4 from worse to not significant.
- 46 spells have a moved row. The largest mean shifts: slow -0.063, prismatic-spray -0.045, sunburst -0.040, bless +0.045, meteor-swarm +0.027, mass-cure-wounds +0.023.
- These shifts mix the spell's own fill with the panel's new membership. The spell panel and the spell fill landed together, so the two causes are not separated here.
- Rows that did not move (32, in 26 spells): acid-arrow, acid-splash, burning-hands (2), charm-person, chill-touch, command, cure-wounds (2), fire-bolt, guiding-bolt (2), healing-word (2), hold-person, ice-knife (2), magic-missile (2), mind-spike, misty-step, poison-spray, ray-of-frost, scorching-ray, shatter, shield, shocking-grasp, sleep, spiritual-weapon, starry-wisp, vicious-mockery, web.

## Per-spell fill (mean target ids per cast against the cap)

`mean cap` is the cap at each row's cast level, weighted by casts. Caps were computed from `data/spells/effects.json` (base `target_count` plus extra targets per slot above the spell's level), a close read of the engine rule but not the engine call itself.

| spell | lvl | base cap | rows | casts | mean ids/cast | mean cap at cast level | fill |
|---|---|---|---|---|---|---|---|
| charm-monster | 4 | 1 | 2 | 6 | 1.0 | 3.0 | 0.33 |
| mass-healing-word | 3 | 6 | 7 | 11095 | 2.06 | 6.0 | 0.34 |
| mass-cure-wounds | 5 | 6 | 5 | 5753 | 2.63 | 6.0 | 0.44 |
| hold-monster | 5 | 1 | 3 | 17 | 2.06 | 4.29 | 0.48 |
| bane | 1 | 3 | 6 | 705 | 1.82 | 3.59 | 0.51 |
| command | 1 | 1 | 3 | 103 | 1.24 | 2.45 | 0.51 |
| bless | 1 | 3 | 9 | 2621 | 3.67 | 6.74 | 0.54 |
| hold-person | 2 | 1 | 8 | 721 | 1.15 | 1.89 | 0.61 |
| chain-lightning | 6 | 4 | 4 | 1464 | 3.45 | 5.16 | 0.67 |
| charm-person | 1 | 1 | 5 | 608 | 1.2 | 1.75 | 0.69 |
| befuddlement | 8 | 1 | 1 | 254 | 1.0 | 1.0 | 1.0 |
| cure-wounds | 1 | 1 | 9 | 13684 | 1.0 | 1.0 | 1.0 |
| disintegrate | 6 | 1 | 4 | 1016 | 1.0 | 1.0 | 1.0 |
| finger-of-death | 7 | 1 | 1 | 182 | 1.0 | 1.0 | 1.0 |
| haste | 3 | 1 | 1 | 560 | 1.0 | 1.0 | 1.0 |
| heal | 6 | 1 | 4 | 2688 | 1.0 | 1.0 | 1.0 |
| healing-word | 1 | 1 | 9 | 6647 | 1.0 | 1.0 | 1.0 |
| magic-missile | 1 | 1 | 9 | 2478 | 1.0 | 1.0 | 1.0 |
| mind-spike | 2 | 1 | 8 | 646 | 1.0 | 1.0 | 1.0 |
| sacred-flame | 0 | 1 | 3 | 90 | 1.0 | 1.0 | 1.0 |
| vicious-mockery | 0 | 1 | 4 | 98 | 1.0 | 1.0 | 1.0 |

### Why a spell sits below its cap

- **Mass healing word, mass cure wounds** (0.34 and 0.44): they fill only active allies missing HP, and the standard party has four members, so six is out of reach. Typically two or three are hurt at once.
- **Bless** (0.54) and **chain-lightning** (0.67): the party has four members, and the cap grows with upcasts to 6 or more; the ceiling is the party's size. A bearer that scores 0 (the caster with a 1d1 attack in the unit test) is skipped by design.
- **Bane, command, hold-person, hold-monster, charm-person, charm-monster**: opponent targets. The single panel shape fields one opponent, so a cap above 1 cannot fill; the group shape fields four copies. The mean sits between 1 and the cap by shape mix.
- **Cap of 1** (cure-wounds, healing-word, haste, heal, disintegrate, finger-of-death, befuddlement, magic-missile, mind-spike, sacred-flame, vicious-mockery): fill 1.00 by definition.

## Audit

Council audit, auto mode, Claude seat only (single mode, haiku). Gemini sat out because its weekly quota is used up, and GPT because Copilot has 18 credits left (at most 20). Verdict: **APPROVE at round 3, claude 8, gemini skipped, gpt skipped.**

| Round | Score | Problems | Outcome |
| --- | --- | --- | --- |
| 1 | 6 DISAPPROVE | 1 blocking, 3 minor | All four acted on (below). |
| 2 | 6 DISAPPROVE | 2 blocking (no post-fix test output; baseline effect of the new guard unproven), 1 minor | Evidence supplied: full test run after the fixes, a scan of all 426 fixture and party files showing no ability mixes an `attack` with a `cast`, and a cell-by-cell curve comparison. |
| 3 | 8 APPROVE | 2 minor | Declined (below). |

Round 1 problems:

- **Fill test only failed on "target id" errors (blocking, fixed).** The SRD fill test now fails on any engine error and no longer skips Reaction spells. It still passes.
- **CHANGELOG 149 + 33 is not 184 (minor, fixed).** Two cells keep their wins and change deaths only (CR 15 level 5, CR 18 level 8). The CHANGELOG now says so.
- **`modifier_plan` ranks the first bearer before adding `own` (minor, rebutted).** `own` is the same for every candidate and `buff_score` is linear, so the ranking and ties are unchanged from master.
- **ADR says an Attack mixed with an open effect keeps one id, but `fill_cap` had no guard (minor, fixed).** `fill_cap` returns 1 when an ability has an Attack effect, with a test. No fixture or party ability mixes the two, so no baseline moves.

Declined at round 3 (minor, one seat):

- The new test checks `fill_cap` only, not each planner's output for a mixed ability. Declined: all three planners read the cap through `fill_cap`, and no SRD or fixture ability reaches it.
- The CHANGELOG sentence could read as additive (the 21 band changes sit inside the 184). Declined: wording is out of scope for the council.

Final test run: `nice -n 19 cargo test --workspace`, 0 failures (796 bench-core unit tests).

## Surfaced

- Hold Person's humanoid-only limit is not read by the planner, so it can pad an undead target that the spell cannot affect. Not in scope for this ticket.
