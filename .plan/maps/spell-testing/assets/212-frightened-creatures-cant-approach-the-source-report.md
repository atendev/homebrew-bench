# 212 decision report: Frightened creatures can't approach the source

Auto mode. The main thread wrote the questions and recommendations. "Subagent" is the sonnet grilling subagent, which answered one round of 13 questions and accepted each recommendation, some with conditions.

| # | Question | Options | Decision | Decided by |
|---|---|---|---|---|
| 1 | What is "closer"? | any nearer band; only near to engaged | Any nearer band to the source | Subagent |
| 2 | Engaging a creature engaged with the source | allow; refuse | Allow, recorded as an approximation | Subagent |
| 3 | Untargeted move to near, source far | refuse whole; move all but the source | Refuse whole, message points to `--target` | Subagent |
| 4 | Does sight matter? | no; same rule as the Disadvantage | No, the text has no sight clause here | Subagent |
| 5 | No source named | bar nothing and log; bar every approach | Bar nothing, log an assumption | Subagent, on condition the line is loud |
| 6 | Dead or removed source | holds while a combatant; ends on death | Holds while a combatant | Subagent |
| 7 | Live behaviour | refuse; warn | Refuse before anything is spent | Subagent |
| 8 | `move_then_attack` | refuse; leave | Refuse, with the same check | Subagent |
| 9 | Batch | next opponent, else stay; Dodge | Next opponent, else stay | Subagent, on condition planner and engine share one check |
| 10 | Price of Frightened | keep 0.25; raise for melee-only targets | Keep | Subagent |
| 11 | Versioning | vintage step and a `frightened` feature; `RULES_EPOCH` | Vintage step and feature at epoch 1 | Subagent, on condition detection covers stat blocks as well as spells |
| 12 | Order against Build Fear's lost turns | after it; folded in | After it | Subagent |
| 13 | Records | amend 0012, 0017, 0035, 0036; new ADR | Amend | Subagent |
| 14 | Band when none is stored | near, as the planner; engaged, as `price_move` | Near. Reading it as engaged would let every such move through | Main thread |
| 15 | Who creates the `frightened` feature? | this build; Build Fear's lost turns | This build. The other ticket changes only an entry, which its row's fingerprint already covers | Main thread |

The subagent also asked for tests with two sources, and for the record to say that Opportunity Attacks, Dash and Disengage are unaffected. Both are in the ticket.

## Evidence

`212-prototype.patch` (against 937b8712) puts the check in `move_combatant`, `strike_plan` and `fallback`, switched on by `PROBE_FEAR`. It covers the batch path only: no vintage step, no `move_then_attack`, no assumption line. `212-probe.py` runs both arms from that one binary, and `212-probe-output.txt` holds the output (1000 fights a row, seed 212; spells use the panel's fixed seeds). The prototype source was reverted after the run.

Limits: the monsters are fixtures with an added at-will bonus action fear cone and their unmodeled parts ignored, so the size of the effect is indicative. The monster rows were run again at 4000 fights (`212-probe-output-4000.txt`), and the ticket quotes those. The same four Hydra and Tyrannosaurus rows lose win rate at both sizes.

## Audit

Council round 1: claude APPROVE 8, gemini APPROVE 8, gpt skipped (Copilot credits 17, below the 20 floor). Five minor problems, all fixed: the scan behind the stale-row claim, intervals for the monster rows, a feature-detection test for stat blocks, which plans can move a creature, and the reason for allowing a move to a third creature.

Round 2: gemini APPROVE 9, claude DISAPPROVE 7. Claude held that the scan skipped monster stat blocks. Rebutted: `data/fixtures` is the monster stat blocks, and the probe's monsters are scratch copies outside the repo's data. Its two minor points on the statistics wording were fixed.

Round 3: APPROVE, gemini 9, claude 8. Claude raised two minor problems. The 4000-fight output was untracked: fixed by this commit. The 1.7-point Stone Giant precision has no method given: declined, it is the usual two-sample binomial 95% interval at 4000 fights an arm (1.96 x sqrt(2 x 0.19 x 0.81 / 4000)).

## Skipped gates

The user interview and the commit question were skipped, as auto mode and the master's brief say. CI was not run. `deslop` was not run: the diff has no engine code.
