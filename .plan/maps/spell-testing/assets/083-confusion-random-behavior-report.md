# Decision report: Confusion random behavior (ticket 083)

Grilling ticket, resolved in auto mode. The main thread wrote the questions and options from repo facts. A sonnet grilling subagent decided them in two rounds, accepting all 17 recommendations and adding refinements. A council audit (two seats: claude on haiku and gemini; gpt skipped because Copilot had 18 credits, at or below the 20-credit floor) checked the written resolution. The resolution lives in [../tickets/083-confusion-random-behavior.md](../tickets/083-confusion-random-behavior.md).

## Decisions

| # | Question | Options | Choice | Made by |
| --- | --- | --- | --- | --- |
| Q1 | How the table enters the closed vocabulary | A: new `ModifierTarget::BehaviorTable` in `on_failure`. B: new top-level effect. C: approximate as Incapacitated. D: agent clause only | A. Reuses durations, concentration and the shared repeat save; the table is closed data, so ADR 0005 holds | main thread, accepted by grilling subagent |
| Q2 | The closed behavior set | A: `nothing`, `move_away`, `attack_random`, `normal`. B: only lose-turn or normal | A. `normal` means no table restriction; the spell's own blocks still apply | main thread, refined by grilling subagent |
| Q3 | Blocks on bonus actions and reactions | A: existing `reactions` target plus a new `bonus_actions` target. B: flags on the table | A. The blocks are reusable alone | main thread, accepted |
| Q4 | Row 1 random direction without positions | A: engaged and speed above 0 means move to `near`, breaking every engagement and provoking; otherwise nothing; band unchanged. B: treat as nothing. C: random band too | A. Speed 0 and `no_provoke` follow the existing rules | main thread, refined by grilling subagent |
| Q5 | Row 7-8 target | A: uniform among engaged creatures (foes), never allies. B: allies with some odds | A. This understates Confusion a little, because the real spell can turn the bearer on its own allies; the entry notes it | main thread; the claude seat corrected the direction of the error in round 1 |
| Q6 | Who rolls and when | A: the engine, in `start_next_turn` after recharge and death saves; a PC in ask mode gets a dice prompt. B: the agent rolls in live mode | A. Keeps replay (ADR 0007) and live/batch parity; the agent never rolls. The table die always takes its stream slot, and the face in effect (the user's face in ask mode) decides whether the target draw follows | main thread, accepted; the draw rule was pinned after the claude seat's round-2 problem |
| Q7 | Enforcement | A: the engine refuses commands outside the behavior and shows `digest.turn_behavior`. B: advisory | A. `end-turn` refusal under `move_away` lifts when the bearer can't move or the behavior clears | main thread, refined by grilling subagent |
| Q8 | Batch planner | Value = row-weighted per-behavior factors (1.0, 1.0, 0.5, 0.0), giving Confusion 0.70; tactics obey the rolled behavior, best single melee attack on `attack_random` | As written. `move_away` at 1.0 overstates a ranged bearer's loss slightly, on a 10% row | main thread, accepted |
| Q9 | Scope and regen | A: one build ticket with engine, tactics, references, data entry, CONTEXT term, ADR lines. B: split engine and data | A. Regen of the spell baseline only, not beside 077 to 079; the monster curve does not move | main thread, accepted |
| Q10 | Reuse for other turn-override spells | A: only random tables reuse it; caster-directed control is new fog | A | main thread, accepted |
| Q11 | The d4 direction die | A: never drawn. B: drawn and discarded | A. One fixed draw rule: table die, then the target draw only for `attack_random` with an engaged creature | main thread, accepted |
| Q12 | A bearer that can't act | A: no die, no behavior, stale behavior cleared. B: draw anyway | A | main thread, refined by grilling subagent |
| Q13 | Order against start-of-turn repeat saves | A: save first, die only if the effect survives | A | main thread, accepted |
| Q14 | No melee attack on `attack_random` | A: does nothing | A | main thread, accepted |
| Q15 | Extra actions (Haste) | A: behavior covers the whole turn; one melee attack in total | A | main thread, accepted |
| Q16 | Behavior ends mid-turn | A: clears at once; spent action stays spent | A | main thread, accepted |
| Q17 | `move_away` with `no_provoke` | A: existing move rules apply | A | main thread, accepted |

## Audit

Council audit, auto mode, two seats: claude (haiku) and gemini (gemini-4-neon). gpt was skipped in every round because Copilot had 18 credits, at or below the 20-credit floor. Verdict: **APPROVE in round 4 of 5**, claude 8, gemini 10, gpt skipped.

| Round | Seats | Verdicts | Outcome |
| --- | --- | --- | --- |
| 1 | claude, gemini | claude DISAPPROVE 7; gemini DISAPPROVE 6 | Six problems, all fixed (below) |
| 2 | claude, gemini | claude DISAPPROVE 7; gemini APPROVE 9 | One blocking problem from claude, fixed |
| 3 | claude | claude APPROVE 8 | Two minor problems, both declined |
| 4 | gemini (confirming round after the Decision 6 fix) | gemini APPROVE 10 | Gate opens |

Problems and how they were handled:

- gemini, round 1, blocking: Decisions 2 and 3 disagreed on whether behaviors block bonus actions. Fixed: the modifiers block on every turn, and `nothing` and `move_away` refuse bonus actions themselves.
- gemini, round 1, blocking: `move_away` didn't limit which moves are allowed. Fixed: Decision 7 allows only one `bench move <actor> near` with no `--target`, made while engaged with speed above 0.
- gemini, round 1, blocking: the ask-mode draw-order claim was false. Fixed in Decision 6, then tightened in round 2.
- gemini and claude, round 1, minor: the ally bias ran the wrong way. Fixed: never picking allies understates Confusion.
- gemini, round 1, minor: `end-turn` under `attack_random` was unrestricted. Fixed: refused while a target is drawn and the melee attack is unmade.
- claude, round 2, blocking: it wasn't clear whether the target draw is consumed or skipped when the user's face replaces a 7-8. Fixed: one rule for both modes. The table die always takes its stream slot, and the face in effect decides whether the target draw follows. The history records that face, so a refold lands at the same stream position. The target draw is an engine draw, never a prompt.

Declined minor problems:

- claude, round 3: Decision 6 doesn't say the engagement check reads turn-start state. Declined: Decision 6 already makes the target draw conditional on "at least one creature is engaged with the bearer", and a refold reads the same state.
- claude, round 3: the ADR 0007 draw-order line is claimed but not in the diff. Declined: Decision 10 makes that line a deliverable of the build ticket, and this design ticket writes no ADR text.

## Surfaced

- Build behavior tables and Confusion: build, regen ticket (spell baseline only), no blocking ticket; must not run its regen beside 077 to 079.
- Fog for Not yet specified: caster-directed control spells (Dominate Beast, Compulsion, Command).
