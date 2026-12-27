# 094 Build repeat spell attacks: decision report

Engine 0.1.83, batch policy v16, ADR 0030. Gate used: wayfinder-runner's (the repo defines no ticket loop); the master's overrides apply (commit without asking, no CI, no map edit). Local `nice -n 19 cargo test` is the gate.

## Decisions

| Question | Options | Choice | By | Audit |
|---|---|---|---|---|
| How does a spell declare a repeat? | agent clause; summon; a `repeat: true` flag on the entry | the flag; the loader refuses it on a non-concentration spell, on a spell with no effects, with delayed effects, or with effects other than `attack` and `saving_throw` | ticket 081 (build list), implementer | approved, round 4 |
| Where is the grant kept? | a modifier; a zone; a `RepeatGrant {spell_id, level, armed}` on the combatant | the combatant field. `armed` is false on the cast turn, set by `finish_turn`, and set at once by `pre_cast_spell` | implementer | approved, round 4 |
| What does the repeat cost and need? | slot and engagement as the cast; none | no slot, no engagement check, no move, the entry's target cap at the cast level | ticket 094 question | approved, round 4 |
| How does batch value a repeat? | ignore; price in the policy | `repeat_plan` scores it as an attack plan and takes it when it beats every other Bonus Action plan; a cast adds `repeat_gain` (repeat score times `repeat_rounds`, the buff horizon cut to rounds left, weighted by concentration keep); `dismissal_cost` counts it | implementer | approved, round 4 |
| What does the repeat score count? | damage and control only; those plus survival | the same terms as any attack plan: expected damage, control and survival at the policy weights (`repeat_value`), so a repeat is compared with other Bonus Action plans on one scale | implementer | approved, round 4 |
| Who gets the damage? | the repeat as its own action; the cast | `tally_casts` credits `repeat` events to the cast | ticket 094 question | approved, round 4 |
| Conjure Fey fear duration | exact "until the start of your next turn"; `until_end_of_next_turn` | `until_end_of_next_turn` (the engine has no start-of-turn duration), recorded as an approximation | implementer | approved, round 4 |
| Grasping Hand grapple, Spiritual Weapon damage modifier | model both; leave both | left unmodeled, as before; the repeat takes one target in policy | implementer | approved, round 4 |
| Versions | engine 0.1.82 / ADR 0029 | 0.1.83 and ADR 0030, because 098 reserves 0.1.82 and 0029; the master reconciles at merge | master brief | n/a |
| Baselines | spell lift only; curve, panel and spell lift | all three, once, `--threads 4`, in the order curve, panel, rebuild, spell lift. The new party blocks changed the party fingerprint, so the curve and panel were stale too | implementer | approved, round 4 |

## Moved baseline rows

148 of the 430 spell-lift rows in both the old and new tables differ in some field (status, win lift, casualty change, casts, damage per cast, control win rate); 5 more are new (Arcane Sword, Conjure Fey), so the new table has 435. The curve and panel moved with the party. The panel kept its shape but two of 18 shape-levels changed members: level 11 single (adult-white-dragon replaced by iron-golem) and level 13 group (mage replaced by giant-ape). Of the 295 rows measured in both tables, 77 moved their win lift, with a mean absolute move of 0.0078 and a maximum of 0.0616 (Spiritual Weapon at level 13, cast level 7). Moves concentrate at party levels 11 and 13 (58 of 77), where the new panel members and the new Conjure Fey and Arcane Sword casts enter the standard party. One row moves outside its old interval: Hideous Laughter at level 13, cast level 7. Two rows went from measured to `never_cast` (Bane 17/9, Hold Person 13/7); each had one cast in 600 fights before.

Every moved row, old to new with its interval, casts, damage per cast and casualty change, is in [094-moved-rows.md](094-moved-rows.md) (153 rows: 148 of the 430 shared rows moved, plus 5 new). The four spells' rows (old to new, win lift with casts and damage per cast):

| Spell | Row | Party level | Cast level | Old | New |
|---|---|---|---|---|---|
| spiritual-weapon | headline | 3 | 2 | +0.0950 (984 casts, 3.33/cast) | +0.1250 (722 casts, 8.94/cast) |
| spiritual-weapon | upcast | 5 | 3 | +0.0500 (991 casts, 5.83/cast) | +0.0767 (838 casts, 10.72/cast) |
| spiritual-weapon | upcast | 7 | 4 | +0.0333 (497 casts, 8.43/cast) | +0.0333 (497 casts, 9.32/cast) |
| spiritual-weapon | upcast | 9 | 5 | +0.0383 (407 casts, 12.85/cast) | +0.0533 (407 casts, 16.95/cast) |
| spiritual-weapon | upcast | 11 | 6 | +0.0367 (445 casts, 14.69/cast) | +0.0533 (466 casts, 19.01/cast) |
| spiritual-weapon | upcast | 13 | 7 | +0.0567 (399 casts, 20.67/cast) | +0.1183 (398 casts, 35.75/cast) |
| spiritual-weapon | upcast | 15 | 8 | +0.0450 (434 casts, 22.71/cast) | +0.0633 (434 casts, 30.64/cast) |
| spiritual-weapon | upcast | 17 | 9 | +0.0567 (493 casts, 25.48/cast) | +0.0783 (493 casts, 37.78/cast) |
| arcane-hand | headline | 9 | 5 | +0.0000 (45 casts, 17.42/cast) | -0.0017 (52 casts, 20.17/cast) |
| arcane-hand | upcast | 11 | 6 | not_measured | not_measured |
| arcane-hand | upcast | 13 | 7 | not_measured | not_measured |
| arcane-hand | upcast | 15 | 8 | not_measured | not_measured |
| arcane-hand | upcast | 17 | 9 | not_measured | not_measured |
| arcane-sword | headline | 13 | 7 | - | +0.0083 (58 casts, 24.17/cast) |
| conjure-fey | headline | 11 | 6 | - | +0.0000 (60 casts, 13.62/cast) |
| conjure-fey | upcast | 13 | 7 | - | +0.0483 (298 casts, 31.22/cast) |
| conjure-fey | upcast | 15 | 8 | - | +0.0250 (316 casts, 26.41/cast) |
| conjure-fey | upcast | 17 | 9 | - | +0.0183 (154 casts, 50.75/cast) |

Spiritual Weapon's damage per cast rises as it should (3.33 to 8.94 at level 3), its casts fall where the repeat takes the Bonus Action from other plans, and its lift rises at every level but one, which is flat. Arcane Hand's lift stays within noise of zero (headline -0.0017, interval -0.0049 to +0.0016); its upcast rows stay `not_measured`. Arcane Sword and Conjure Fey are new rows.

## Declined minor problems

- `repeat_value` carries the one-shot kill term of `plan_for_inner`, which `repeat_gain` and `dismissal_cost` multiply over the buff horizon (Gemini, minor). Declined: a repeat that can kill a target can do so again on the next target, and the same shape prices summons; the horizon is already cut by the concentration-keep weight.
- `dismissal_cost` adds a weight-scaled repeat value that `plan_for` scales by `weights.survival` again (Gemini, minor). Declined: no effect at the default weight of 1.0, and `weights.survival` is a policy override that a spell run does not set.
- The moved-rows table omits `control_win_rate` (Gemini, minor, round 4). Declined: a row that moved only in that field moved because the panel's members moved, not the spell; the two changed panel shape-levels are named in the report.
- `repeat_gain` returns no gain when a cast-level lookup fails (`.ok()?`), instead of surfacing an error. Declined, minor, one seat: the planner only plans casts the engine accepts, and the sibling gain functions follow the same shape.

## Council

Auto, two seats (GPT out of quota: Copilot credits 18 <= 20). Round 1: Claude DISAPPROVE 7 (1 blocking: moved rows listed for four spells only, fixed with the full table), Gemini APPROVE 8. Round 2: Claude DISAPPROVE 6 (count mismatch, fixed). Round 3: Claude APPROVE 8. Round 4 (confirming): Gemini APPROVE 8. Scores: claude 8, gemini 8, gpt skipped. Minor problems declined: 3.
