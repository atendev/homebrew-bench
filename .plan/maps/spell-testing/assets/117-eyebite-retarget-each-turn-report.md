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
| 15 | Uses that can't name an option (reaction, legendary action, Opportunity Attack, pre-cast) | add a way; refuse | Refuse until something needs it | main thread, after the grilling |

## Skipped gates

The user interview (auto mode), the commit question and CI (the master's rules).
