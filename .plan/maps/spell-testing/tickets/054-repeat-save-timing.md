---
id: 054
title: Repeat save timing
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: true
---

## Question

Should a repeat save roll at the end of the bearer's turn, as nearly every SRD spell says, instead of at its start?

## Notes

- Skills: `domain-modeling`, `grilling`.
- Surfaced by [Repeat save DC and modifier repeat saves](038-repeat-save-dc-and-modifier-repeat-saves.md). The engine rolls at the start of the bearer's turn today.
- A change needs its own settings flag, not `repeat_saves`, because moving the roll changes recorded histories on its own.
- Decision report of the source ticket: [../assets/038-repeat-save-dc-and-modifier-repeat-saves-report.md](../assets/038-repeat-save-dc-and-modifier-repeat-saves-report.md).

## Resolution

Resolved in auto mode: the main thread wrote the questions and a grilling subagent decided them in two rounds. The answer is yes. Behind a new `settings.end_of_turn_repeat_saves`, every `until_save` instance rolls its repeat save at the end of the bearer's own turn. With the flag off, the roll stays at the start of the turn. Decision report: [../assets/054-repeat-save-timing-report.md](../assets/054-repeat-save-timing-report.md).

**Facts the decisions rest on.** `start_next_turn` (`engine.rs:2069`) calls `process_repeat_saves` (defined at `engine.rs:2367`, called at `engine.rs:2127`) for the creature starting its turn, after `start_of_turn`, `reset_cooldowns`, `roll_recharge` and `roll_death_saves`. It never reaches a creature that is Dead, Unconscious or Stable, because the turn passes over those creatures. `finish_turn` (`engine.rs:1991`) runs the end of the active creature's turn in this order: the `end_turn` event, `end_of_turn` (which expires `until_end_of_turn` instances), `decrement_durations`, then one `fire_on_end` batch. The legendary window runs between `finish_turn` and `start_next_turn`. `end_of_turn` and `decrement_durations` draw no dice, and neither ever ends an `until_save` instance. No file under `data/` uses `until_save`. 41 files under `data/` say "at the end of each of its turns". The only start-of-turn repeat save found there is the 2024 SRD Conjure Elemental ("At the start of each of its turns, the Restrained target repeats the save"). The Pit Fiend's poison deals damage at the start of a turn but repeats its save at the end. In live mode a PC's repeat-save die is asked inside the previous creature's `bench end-turn` today.

**Decisions.**

1. **Timing.** With the flag on, every `until_save` instance rolls at the end of the bearer's own turn. With it off, it rolls at the start, as today. Reason: this matches the SRD wording, and the flag keeps recorded histories intact.
2. **Flag.** The flag is a new `EncounterSettings` bool, `end_of_turn_repeat_saves`, with the serde pattern of `round_durations` (default off, skipped when false). It is independent of `repeat_saves`. It picks only the hook, `finish_turn` or `start_next_turn`. The save body is whatever `repeat_saves` selects. Flag on with `repeat_saves` off is legal and tested: the old body (DC 10, conditions only, one roll per instance) runs at turn end. `bench start`, the live start spec and batch encounters set both flags. Reason: the two changes are orthogonal, each changes old histories on its own, and every existing setting is a plain bool.
3. **No per-instance timing.** `until_save` gets no `at` field. A text with another timing ("at the start of each of its turns", "each time it takes damage", "at the end of its next turn") keeps that repeat save as an agent clause. The spell-intake reference gains a line saying so. Reason: the only other timing found under `data/` is the 2024 SRD Conjure Elemental, which is not in the modeled set (`data/spells/effects.json` has no entry for it). No modeled entry needs another timing, and the agent clause already covers rare wordings without inventing a default. If a modeled entry ever needs a start-of-turn save, a ticket can add an `at` field then.
4. **Place in `finish_turn`.** The repeat-save pass runs after `end_of_turn` and `decrement_durations` and before the one `fire_on_end` batch. It covers only the bearer's own `until_save` instances, and with `repeat_saves` on it keeps that ticket's order: every group rolls, then successful members are removed, then the ended modifiers are queued. Modifiers ended by a repeat save join the batch after the ones that expired, so `on_end` fires once, in a fixed order. So the save reads the bearer after its `until_end_of_turn` conditions and modifiers are gone: a Restrained or Stunned that lasted "until the end of its turn" no longer imposes disadvantage or an automatic failure, and a save bonus that lasted that long no longer helps. Reason: the rules let the creature whose turn it is choose the order of simultaneous end-of-turn effects (Xanathar's Guide, "Simultaneous Effects"), and the engine has no prompt for that choice, so it fixes one order. An `until_end_of_turn` instance on a bearer at its own turn end is almost always a hindrance placed by another creature (the `until_end_of_next_turn` form, such as reduced speed or disadvantage), so expiring first is the order a bearer would usually pick. It is also deterministic: the steps before the save draw nothing, and the expiry list is complete before the saves add to it. In live mode the DM can still `bench override` a ruling the other way.
5. **Order against later end-of-turn work.** One rule covers every end-of-turn step: everything that expires at this turn end goes first, then the repeat saves, then anything that lands. So source-anchored end-of-turn expiries at the bearer's turn end ("Build source-anchored end-of-turn durations") run with the other expiries, before the saves. A delayed effect that lands at the bearer's turn end ("Build delayed spell effects") lands after the saves, so a delayed `until_save` effect first rolls at the bearer's next turn end. Reason: expiries before saves follows decision 4. Landings after saves keep a freshly landed effect from being saved against in the same instant it lands. The master adds a line pointing to this order to those two build tickets.
6. **Landing on the bearer's own turn.** An effect that lands during the bearer's own turn, from a reaction or a readied spell, rolls at the end of that same turn. Reason: that is what the text says, and it needs no tracking of the landing turn.
7. **Bearer not Active.** A bearer that is Dead, Unconscious or Stable when `finish_turn` runs makes no repeat save. A bearer dropped during its turn and healed back to Active before the turn ends rolls normally. The check reads the end state when `finish_turn` runs. Reason: this matches the set of creatures that roll today.
8. **Die order.** Everything draws from the one encounter stream. With the flag on, the order is: `end_of_turn` and `decrement_durations` (no draws), then the repeat-save dice, then `on_end` draws, then the legendary window, then `start_next_turn`'s own draws in today's order (the `on_end` effects of `expire_long_durations` when the round wraps and of `tick_source_rounds`, then the next Active creature's recharge and death saves). With the flag off, the draws stay inside `start_next_turn` after death saves. Reason: every other roll shares the one stream, and the flag already marks the history change. A separate sub-stream would add machinery for no gain.
9. **Live mode.** A PC's repeat-save die is asked inside that PC's own `bench end-turn`. No new prompt kind is added. The live-mode reference's `bench end-turn` step says repeat saves roll at the end of the bearer's own turn. Any doc text that places the PC's die in the previous creature's end-turn changes too.
10. **Build slice.** A new build ticket, "Build repeat save timing", is blocked by "Build repeat saves", because both edit the repeat-save path and the `on_end` batch. It regenerates only what the engine version and settings change require, with `--threads 4` or lower, and diffs every cell. The forecast is that no baseline cell moves, because no data file uses `until_save`. If a cell moves, the build names it.

**Build notes for "Build repeat save timing".**

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Add `end_of_turn_repeat_saves` to `EncounterSettings` and the live start spec beside `round_durations`, and set it in `bench start` and batch encounters.
- In `finish_turn`, when the flag is on and the bearer is Active, run the repeat-save pass after `decrement_durations` and add the modifiers it ends to the `ended` list before `fire_on_end`. In `start_next_turn`, call `process_repeat_saves` only when the flag is off.
- Tests:
  - With the flag off, the same seed reproduces the start-of-turn saves and a refold keeps its hash and its draw order.
  - With the flag on, an `until_save` condition rolls in the bearer's `finish_turn` and not at its next start.
  - A success ends an `until_save` modifier, and its `on_end` fires in the same batch after the expired modifiers.
  - A bearer dropped to 0 HP during its turn makes no save, and one healed back before the turn ends does.
  - With the flag on and `repeat_saves` off, the save rolls at DC 10 at turn end.
  - A fixed-seed event sequence shows the order: saves, `on_end`, the legendary window, then the next creature's recharge. The next creature in the test is Active and has a recharge action, so it is not passed over. An `until_end_of_turn` or `rounds` instance draws no repeat-save die.
  - A bearer with an `until_end_of_turn` Restrained and an `until_save` Dexterity effect rolls its save without the Restrained disadvantage.
  - A live PC's repeat-save die is asked in its own end-turn.
- Docs: the CONTEXT.md "Repeat save" term states the timing, ADR 0005 records it, the live-mode and spell-intake references change as in decisions 3 and 9, plus a CHANGELOG entry and an engine version bump.

## Handoff

- Branch `t3/repeat-save-timing-auto-mode`, wip commit `ac6120b`. Context hit 152k after the audit gate.
- Done: grilling (two rounds, sonnet subagent), Resolution written, decision report at `../assets/054-repeat-save-timing-report.md`. Council APPROVE in round 3 of 5: claude 8, gemini 9, gpt 9. No open problems, no declined minors.
- Left, in order:
  1. Run the Timing close: `python3 -I ~/.claude/skills/wayfinder-runner/wf-time.py close --slug spell-testing --ticket 054 --name 'Repeat save timing' --ticket-file .plan/maps/spell-testing/tickets/054-repeat-save-timing.md` (tag `wfm-spell-testing-054-1796621611`).
  2. Set frontmatter `status: closed`, `claimed: false`. Delete this Handoff section.
  3. Commit (no co-author line), push the branch without forcing. No PR, no CI.
  4. Return DONE to the master with: Decision line "[Repeat save timing](tickets/054-repeat-save-timing.md): behind `settings.end_of_turn_repeat_saves`, every `until_save` instance rolls at the end of the bearer's own turn, after that turn's expiries and before landings; no per-instance timing; the build is its own slice". Surfaced: "Build repeat save timing | task | blocked by Build repeat saves". Also ask the master to add the order pointer (decision 5) to "Build delayed spell effects" and "Build source-anchored end-of-turn durations".
- Map.md stays untouched (the master edits it).
- Read first: this ticket's Resolution, then the report.
