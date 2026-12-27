# Decision report: Eyebite retarget each turn (117)

Auto mode. One grilling subagent (opus) answered two rounds. It accepted or amended every recommendation and rejected none. The resolution is in [the ticket](../tickets/117-eyebite-retarget-each-turn.md). No engine code changed; `CONTEXT.md` gained two terms.

| # | Question | Options | Choice | Decided by |
| --- | --- | --- | --- | --- |
| 1 | Worth adding? | full model; Asleep only; leave out | Full model | recommended, accepted. The Blindness/Deafness reason was dropped: Deafened has planner factor 0, so only live play gains there |
| 2 | Shape of the choice | `choose_one` effect; spell-level variants; separate entries | `choose_one`, defined by expansion | accepted; the subagent added the `effect_index` rule and the one-per-use limit |
| 3 | One option per use or per target | per use; per target | Per use; each repeat picks again | accepted |
| 4 | How batch picks | best variant and target pair | Best score, ties to the first listed | accepted |
| 5 | Asleep on a lone monster | ignore; change every `ends_on_damage` value; only inside a choice | Only inside a choice, as a stopgap | accepted; the wide change is surfaced |
| 6 | Saver bar | dormant `immunity_after_success`; new key; implicit | The dormant key, on repeating spells only | accepted; the subagent added the cast's own save, Legendary Resistance and the area refusal |
| 7 | Target a creature that failed again? | yes; no | Yes, at marginal value | subagent amended: Sickened on Panicked is worth 0 |
| 8 | Cast value | one repeat times rounds; sum over distinct opponents | Sum over distinct opponents | subagent corrected the weights to the terms of `weighted_rounds` |
| 9 | Panicked | Frightened plus clause; add `actions: none` | Frightened plus clause, as Fear | accepted; forced Dash surfaced |
| 10 | Live mode | `--choose`; pending prompt | `--choose` | accepted; the subagent added the refusal when there is no choice |
| 11 | Stat block actions | allow; refuse | Allow, no fixture migrated | subagent added the Multiattack refusal |
| 12 | Builds | two tickets | Two builds, three grilling tickets | accepted; 120 stays unblocked |
| 13 | Old saves | fill on refold; refuse; a setting | `fold` fills the first option | subagent placed the fill in `fold` only |
| 14 | Target order | threat order; best variant value | Best variant value, for saver-bar spells only | subagent amended |
| 15 | Uses that can't name an option (reaction, legendary action, Opportunity Attack, reaction spell, pre-cast) | add a way; refuse | Refuse until something needs it, counted through `use_action` and `cast` | main thread, after the grilling; both council seats asked for the `cast` reach |

## Audit

Council in auto mode with two seats, claude and gemini. gpt was skipped (Copilot credits 17, needs more than 20).

| Round | claude | gemini |
| --- | --- | --- |
| 1 | APPROVE 8 | DISAPPROVE 7 |
| 2 | APPROVE 8 | APPROVE 9 |
| 3 | APPROVE 8 | APPROVE 9 |

| Problem | Status |
| --- | --- |
| The row 15 refusal missed a choice behind a `cast` and reaction spells (both seats; gemini called it blocking) | fixed: the reach rule, the reaction spell refusal and tests |
| The batch pre-cast was unspecified (gemini) | fixed: refused in batch and live |
| Dropping a spent Eyebite could free held creatures at no cost (claude) | rebutted for ordinary casts by `breaks_own_concentration`, now cited; the summon gap is a known limit |
| The value of a recast while someone is held was not stated (claude) | rebutted by the same guard, now cited |
| The diff claims tickets 119 and 151 (gemini) | rebutted: that is the master's commit b1a33e3, on the local `wayfinder/spell-testing-master` and not yet pushed |
| The per-list load hook can't enforce the reach rules (claude, round 2) | fixed: the checks go in `check_block_casts` |
| The `casting_time: reaction` refusal depends on the spell alone, so `check_block_casts` would miss a spell no stat block casts (claude, round 3) | declined as an edit, since it changes no rule: Build choose-one effects puts that one check at spell load |

## Skipped gates

The user interview (auto mode), the commit question and CI (the master's rules).
