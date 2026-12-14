---
id: 083
title: Confusion random behavior
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: true
---

## Question

How should the engine run Confusion? It scores second among the area spells for importance (91) but its target acts on a random behavior table each turn.

## Notes

- Found by the spell priority ranking: [../assets/spell-priority.md](../assets/spell-priority.md), with the scores in [../assets/spell-priority-scored.json](../assets/spell-priority-scored.json). Two scoring passes (sonnet then opus) agree closely on importance and test value (rank correlation 0.95 and 0.94) and less on engine cost (0.75), so read cost as a guess.
- Skills: `grilling`, `domain-modeling`.
- Decide whether a random-action table fits the closed effect vocabulary (ADR 0005), whether live mode lets the agent roll it, and what the batch planner assumes. Other control spells that override a creature's turn would reuse the answer.

## Resolution

Resolved in auto mode: the main thread wrote the questions and a grilling subagent decided them in two rounds. The engine runs Confusion through a new closed-data timed-modifier target, the **behavior table**. The engine rolls the table die at the bearer's turn start in both modes and enforces the rolled behavior. The agent never rolls it, and batch tactics obey the same rule. Decision report: [../assets/083-confusion-random-behavior-report.md](../assets/083-confusion-random-behavior-report.md).

**Facts the decisions rest on.**

- ADR 0005 keeps the effect vocabulary closed and rejects scripting and parsing prose. Homebrew never gets a default.
- `ModifierTarget` (`effect.rs:425`) already has `reactions`, which blocks reactions with change `none`; `can_react` checks it at `engine.rs:1945`. Nothing blocks bonus actions.
- Effects on one creature from one source with the same ability name, save ability and DC share one repeat save, and a success ends them all (CONTEXT.md, Repeat save). So several modifiers in one `on_failure` with `until_save {wis, concentration: true}` act as one spell effect.
- `start_next_turn` (`engine.rs:2311`) already draws engine dice at turn start: `roll_recharge`, then `roll_death_saves`, then the start-of-turn repeat saves when `settings.end_of_turn_repeat_saves` is off. Every die comes from one ChaCha8 stream in a fixed order. In `pc_dice = ask` the engine draws, then swaps in the user's face (ADR 0007).
- The engine has no positions, only engagement and the bands near and far (ADR 0003). `bench move <actor> near` with no `--target` breaks every engagement and opens Opportunity Attack windows. Allies standing next to each other are not tracked.
- Batch tactics value a condition by the share of next-turn threat it removes (`condition_factor`, `tactics.rs:2343`).
- In `data/srd/2024/5e-SRD-Spells.json`, the Confusion text is cut short: table rows 1 and 7-8 are missing. SRD 5.2.1 has them.
- Gibbering Mouther's Gibbering is a d8 table with the same kinds of rows, imported `unmodeled` with default `skipped`. It is also an aura. Glabrezu lists Confusion under Spellcasting, which is `skipped` in its fixture. So the monster curve reads no Confusion entry.

**Decisions.**

1. **Vocabulary.** New `ModifierTarget::BehaviorTable { die, rows: [{from, to, behavior}] }` with change `none`. It goes in a save's `on_failure` beside the bonus-action and reaction blocks, with the same duration, so they share one repeat save. The table is closed data, so ADR 0005 holds. Rejected: a new top-level effect, which would need its own duration and save plumbing; approximating with Incapacitated, which removes every turn where the real spell removes about 70% and misses the melee row; and an agent clause, which batch can't run, though Confusion ranks second among the area spells.
2. **Closed behavior set.** Four behaviors:
   - `nothing`: no move, no action, no bonus action.
   - `move_away`: no action or bonus action. The bearer leaves every engagement.
   - `attack_random`: no move. One melee attack against a random creature in reach, or nothing if there is none.
   - `normal`: no restriction from the table this turn.

   Confusion maps 1 to `move_away`, 2-6 to `nothing`, 7-8 to `attack_random` and 9-10 to `normal`. A homebrew table with a row outside these four is refused, not defaulted.
3. **Bonus actions and reactions.** The existing `reactions` target plus a new `bonus_actions` target, both change `none` and both in the same `on_failure` with the same duration. The `bonus_actions` target refuses bonus actions while it is on. These modifiers cover every turn of the duration, so on a 9-10 Confusion still blocks both. The `nothing` and `move_away` behaviors also refuse bonus actions themselves, so a table used without the modifier, as Gibbering's would be, still follows its rows.
4. **Row 1 without positions.** If the bearer is engaged and its speed is above 0, it must move to `near` with no `--target`. That breaks every engagement and provokes Opportunity Attacks through the normal move rules (`no_provoke` still applies). If it isn't engaged, or its speed is 0, it does nothing. Its band does not change. Reason: a full-speed move in any of four directions leaves 5-foot reach in almost every case, and a random direction averages out to no change of band. The d4 direction die is never drawn.
5. **Row 7-8 target.** The engine picks one creature at random from those the bearer is engaged with. Allies are never picked, because the engine tracks no ally adjacency. This understates Confusion a little: the real spell can turn the bearer on its own allies, but here every 7-8 attack lands on the caster's side. The entry's notes say so. The bearer picks the one melee attack: never Multiattack and never a bonus-action attack. A bearer with no melee attack does nothing.
6. **Roll, order and who rolls.** The engine rolls the table die in `start_next_turn` after recharge and death saves, from the one stream. A PC in ask mode gets a dice prompt, as a death save does. Draw order at turn start: the table die, then the target draw, but only when the row is `attack_random` and at least one creature is engaged with the bearer. One rule covers both modes: the table die always takes its slot in the stream, and the face in effect decides whether the target draw follows. That face is the drawn face, or in ask mode the user's face that replaces it. On a face outside `attack_random`, no target draw is made and the stream does not advance for it. The history records the face in effect, so a refold makes the same choice and lands at the same stream position. The target draw is an engine draw, never a dice prompt. A start-of-turn repeat save works the same: it takes its slot first, and the face in effect decides whether the table die follows. No die is drawn and no behavior is set when the bearer can't act (`can_act` false), and any behavior left from its last turn is cleared. With `end_of_turn_repeat_saves` off, the start-of-turn repeat save runs first, and the table die rolls only if the effect survives it. With the flag on, the repeat save rolls at turn end as usual. A creature that fails the save mid-round first rolls at its next turn start. The agent never rolls the die in live mode. The turn-start draw rule is added to ADR 0007's draw order. Reason: one rule path keeps replay intact and keeps live and batch alike.
7. **Enforcement.** The engine sets a per-turn behavior on the bearer and shows it in `digest.turn_behavior`: the die face, the row, the drawn target, or the reason none was set (can't act, save ended it, no engaged creature). Commands outside the behavior are refused, with the reason:
   - actions and bonus actions under `nothing` and `move_away`;
   - moves under `nothing` and `attack_random`;
   - under `move_away`, any move but one `bench move <actor> near` with no `--target`, made while the bearer is engaged and has speed above 0. A move to `far` or `engaged`, a second move, and any move by an unengaged or speed-0 bearer are refused;
   - under `attack_random`, anything but one single melee attack against the drawn target. That is one attack in total across the action and any extra action.
   - Under `nothing` and `move_away`, the extra action is refused too.

   `bench end-turn` is refused under `move_away` while the bearer is still engaged and has speed above 0. It is also refused under `attack_random` while a target is drawn and the bearer has a melee attack it has not made, because the text says the bearer takes the Attack action. The check reads the current behavior, so it lifts the moment the behavior clears. When the effect ends mid-turn (the caster loses concentration, or an override removes the modifier), the behavior clears at once. The rest of the turn is normal, but a spent action stays spent and a committed move finishes.
8. **Batch planner.**
   - Valuing a cast: a behavior table removes a share of threat equal to the row-weighted mean of fixed per-behavior factors: `nothing` 1.0, `move_away` 1.0, `attack_random` 0.5, `normal` 0.0. For Confusion that is 0.1 + 0.5 + 0.2 × 0.5 = 0.70, beside `condition_factor`. The `move_away` value overstates the loss for a ranged bearer, but that row is only 10%.
   - The confused creature's turn: tactics obey the rolled behavior. Under `attack_random` they pick the single melee attack with the best expected damage against the drawn target. Under `normal` they play as usual, with bonus actions and reactions blocked.
9. **Live mode.** The live-mode reference gains a step: at a bearer's turn start, read `digest.turn_behavior`. Under `move_away`, run `bench move <actor> near` before `bench end-turn`. Under `attack_random`, run one melee `bench action` against the drawn target; a PC's user picks which melee attack. Under `normal`, the turn runs as usual: the user decides for a PC, the agent for a monster. No new prompt kind is added beyond the dice prompt.
10. **Scope and slice.** One build ticket, "Build behavior tables and Confusion", adds:
    - the two modifier targets and the turn-start roll;
    - enforcement and the batch tactics;
    - text in the live-mode and spell-intake references;
    - a Confusion entry in `data/spells/effects.json`, written from the SRD 5.2.1 text because the bundled description is cut short;
    - a CONTEXT.md term, "Behavior table", and an ADR 0005 consequence line;
    - the turn-start draw rule in ADR 0007.

    It is a regen ticket for the spell baseline only, and it must not run beside another regen ticket (077 to 079). The monster curve does not move. Gibbering stays skipped until an aura can trigger it, and then it reuses the target with a d8.
11. **Other turn-override spells.** Only random-table effects reuse the behavior table. Caster-directed control (Dominate Beast, Compulsion, Command) is a separate question and goes to Not yet specified. Irresistible Dance and Hideous Laughter need no table.

**Build notes for "Build behavior tables and Confusion".**

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Tests:
  - A seed that lands each row sets the matching `digest.turn_behavior`.
  - A refused action, move, bonus action, reaction and extra action, each with its reason.
  - Row 1 while engaged opens Opportunity Attack windows, and `end-turn` is refused until the move. Row 1 while unengaged or at speed 0 is a no-op.
  - Row 7-8 attacks only the drawn engaged creature, and does nothing with no engagement or no melee attack.
  - A bearer that can't act draws no die.
  - With the flag off, a successful start-of-turn repeat save skips the die.
  - One shared repeat save ends all three modifiers.
  - Concentration broken mid-turn clears the behavior.
  - A refold keeps its hash for histories with no behavior table.
  - A PC in ask mode gets a d10 prompt.
  - The tactics factor for Confusion is 0.70.

## Handoff

- Branch `t3/confusion-random-behavior-design`, last commit "wip: fix council round 1 problems on confusion". Pushed, no PR yet.
- Done: grilling in two rounds (17 questions, all recommendations accepted, refinements folded in), the Resolution above, and a draft decision report at `../assets/083-confusion-random-behavior-report.md`. Its `## Audit` section still says `AUDIT_PLACEHOLDER`.
- Council round 1 was a two-seat auto run (gpt skipped: Copilot 18 credits, at or below 20). claude (haiku) DISAPPROVE 7; gemini DISAPPROVE 6.
- Fixed after round 1, all now `fixed`:
  - gemini 1 (blocking): Decision 2 and 3 disagreed on bonus-action blocks.
  - gemini 2 (blocking): `move_away` didn't limit which moves are allowed.
  - gemini 3 (blocking): ask-mode draw-order claim was false.
  - gemini 4 and claude 1 (minor): ally bias ran the wrong way.
  - gemini 5 (minor): `end-turn` under `attack_random`.
- Left, in order:
  1. Run council round 2 on the Resolution's changed hunks (Decisions 3, 5, 6, 7), with each seat's own ledger rows.
  2. Repeat until APPROVE. The cap is five rounds, and one is used.
  3. Fill in the report's Audit section and commit.
  4. Push, then open a PR against `wayfinder/spell-testing-master` and link it.
  5. Run the Timing close (slug spell-testing, ticket 083).
  6. Set status closed and claimed false, and delete this section.
  7. Commit, push, return DONE.
- Read first: this ticket, then the report.
