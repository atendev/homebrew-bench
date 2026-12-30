# Decision report: Grapples landed by attacks

Grilling ticket 182. The user answered two rounds of questions. No engine code changed.

| # | Question | Options | Choice | Decided by |
| --- | --- | --- | --- | --- |
| 1 | How an entry writes a grapple | new `grapple` effect; keys on the condition effect | new effect | user, as recommended |
| 2 | What ends it besides an escape | grappler Incapacitated or too far apart; the same plus dragging; only when it can't act | Incapacitated or apart | user, as recommended |
| 3 | Limit on creatures held | enforce; no limit | enforce | user, as recommended |
| 4 | Which shipped monsters switch | all that grapple; only those with a follow-up; none | all, in a separate ticket | user, as recommended |
| 5 | What a grapple carries | conditions only; conditions and damage each turn | conditions only | user, as recommended |
| 6 | When a held creature escapes in batch | when it beats attacking; always; never | when it beats attacking | user, as recommended |
| 7 | Disadvantage on the check | mimic now and Poisoned later; both now; neither | mimic now, Poisoned later | user, as recommended |
| 8 | Grappling with an Unarmed Strike | leave out; follow-up ticket | leave out | user, as recommended |
| 9 | Second hit on a held creature; immunity; two grapplers; no value for a held target | shown as defaults to object to | as shown | user, no objection |

Settled by the agent as details of those choices: the hold is kept as a range band, because the engine has no distances; the Grappled instance and its extra conditions share one mark; the Animated Rug and the Shambling Mound do not switch; the `Grapples` feature; the ticket split.

Skipped gate: the grilling skill's final "shared understanding" check, because round 2 left no open choice. The commit question is skipped by the master's brief.

## Audit

Council audit, two seats (Claude and Gemini; GPT skipped, 17 Copilot credits left).

- Round 1: Claude DISAPPROVE 7, Gemini DISAPPROVE 6. Four blocking problems, all fixed: a teleport could not end a grapple held at Near; the Kraken's Swallow and Fling were missing; the Water Elemental's hold limit was not stated; Paralyzing Tentacles had no model. Four minor problems, all fixed: Advantage against a grappled target, where the Disadvantage flag is stored, the hold of a save-landed grapple, and the Vampire's bat form.
- Round 2: Claude APPROVE 9. Gemini DISAPPROVE 7, one blocking problem, fixed: the two conditions of Paralyzing Tentacles need the same `source_ability` to share a repeat save.
- Round 3: Claude APPROVE 9, Gemini APPROVE 10. No problem was declined.
