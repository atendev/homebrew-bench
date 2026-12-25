---
id: 162
title: Forced Dash of a frightened creature
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

Can Fear and Eyebite's Panicked share a bounded form of the forced Dash, such as one lost turn?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [117 Eyebite retarget each turn](117-eyebite-retarget-each-turn.md) (scope under "Tickets to add").

## Resolution

**They share the lost action, not the duration.** Both entries put `while: [{"target": "actions", "change": "none"}]` on their Frightened condition. Fear lasts until a Wisdom save at the end of the creature's turn succeeds. Panicked lasts one lost turn. Neither needs engine work. Resolved in auto mode: a sonnet grilling subagent decided 10 questions in one round. Report: [162 report](../assets/162-forced-dash-of-a-frightened-creature-report.md), probe: [script](../assets/162-probe.py).

**Why the durations differ.** Each text ends the flight when the creature gets out of sight, which the engine can't test. So each entry assumes the exit is met as early as its own text allows:

- **Fear** allows a save only at the end of a turn spent out of sight. A save every turn is the most the text can give, so it is the shortest Fear can be expected to last. One lost turn is shorter than that. Duration: `{"until_save": {"ability": "wis", "concentration": true}}`.
- **Panicked** has no save. It ends once the creature is 60 feet away and out of sight, and a Speed 30 creature Dashes 60 feet. One lost turn is the minimum: `until_end_of_next_turn`, with Frightened ending too. The caster can use its next action to panic the creature again, with a new save. Held by concentration instead, one failed save could stop a lone boss for the whole fight.

This replaces 056's reading of Fear. 056 kept the repeat save as a clause because it depends on line of sight. It did not weigh modelling the lost action with it.

**Measured** for Fear: party level 5, 500 fights per panel member, control 55.8% wins, engine 0.1.111.

| Frightened, and | Win lift, points | Casualty change | Casts |
|---|---|---|---|
| nothing more (today) | -0.4 [-0.7, -0.1] | +0.3 | 128 |
| one lost turn, then it ends | +2.1 [+0.8, +3.4] | -1.4 | 2515 |
| **no action until a save (chosen)** | **+5.4 [+4.1, +6.8]** | **-4.6** | **2393** |
| no action while concentration holds | +12.1 [+10.6, +13.6] | -10.5 | 2002 |

The last row is Fear in the open, where nobody breaks line of sight. The chosen row is therefore a cautious estimate, not a neutral one, and the entry's `notes` say so with both numbers. A Panicked-only spell was cast 0 to 5 times in 600 fights (six panel members, 100 each) in every shape tried, so Panicked's duration rests on the text alone.

**Known limits,** for the entries' `notes`.

- Understated: no Opportunity Attacks as the creature leaves melee, and no turns spent coming back. Batch walks the creature toward its top opponent instead of away.
- Overstated: `actions: none` also takes the Bonus Action and any extra action (Haste), which the text leaves. A cornered creature ("nowhere to move") still loses its action.
- `until_end_of_next_turn` does not end with concentration, so Panicked can outlast it by up to a turn. In live, the agent clears it by override if concentration drops first.

**Live mode.** The agent knows the map, so an agent clause covers what the engine assumes: move the creature away on its turn (Opportunity Attacks apply), and drop held items for Fear. If the exit was not met when the engine ended the effect, put Frightened back by override with the caster as `source` and keep the creature fleeing by hand. If it is cornered under Fear, let it act by override. No live-only switch.

**Rejected.** `behavior_table` with only `move_away` rows: it makes the creature leave melee, but it needs a die that decides nothing, and the planner gives it no price inside a `while` (142 casts, lift -0.1). A new `flees` target: it would add only the Opportunity Attacks. Revisit it if a homebrew spell depends on them.

**Intake rule.** "Must take the Dash action and move away on each of its turns" is `while: [actions none]` on the condition. Its duration is the text's repeat save if it has one, else `until_end_of_next_turn` when the text ends the effect on distance or line of sight. The agent flags the duration as inferred, names which case it used, and the user confirms it. A text with a fixed duration keeps that duration.

**Records.** The build adds one bullet to ADR 0034. No new ADR and no new glossary term.

**Tickets to add** (the master numbers them; this session leaves `map.md` alone).

1. **Build Fear's lost turns**: task, AFK, regen, not blocked. Edit `fear` in `data/spells/effects.json`: the duration, the `while`, the clauses and the `notes` above. Add the intake rule and the ADR 0034 bullet. Tests: a Fear target takes no action and saves at its turn end; a success frees its action; losing concentration ends it; a creature immune to Frightened keeps its action. Check that both live overrides work and put the exact commands in the live skill text. No `RULES_EPOCH`, policy or vintage step, because only an entry changes; as with 056's entries, an unfinished save that cast Fear can diverge on replay. Expect one stale row, Fear's: no fixture or standard party member casts it. If `bench baseline status` names more than that because of this edit, stop and ask.
2. **Frightened creatures can't approach the source**: grilling, not blocked. The rule says a Frightened creature can't willingly move closer to the source. Neither `bench move` nor batch follows it, and the batch fallback walks a creature with no plan toward its top opponent. It touches every source of Frightened, so it needs its own regen.

**Notes for other tickets** (the master copies them).

- [159 Build Eyebite entry](159-build-eyebite-entry.md): Panicked becomes `{"condition": {"condition": "frightened", "duration": "until_end_of_next_turn", "while": [{"target": "actions", "change": "none"}]}}`, replacing 117's sketch, with the limits above. The saver bar still applies. 117's "Panicked at 0.25 is low" no longer holds: it is worth 0.75 for one turn. So Panicked beats Sickened (0.25), except on a target immune to Frightened, where Panicked is worth 0 and Sickened wins.
- [206 Caster-directed control spells](206-caster-directed-control-spells.md): Command's Flee and Halt stay there, and `while` or a plain `actions: none` for one turn is available to them.

Timing: wall 12m, active 11m, user 0s, wait 1m, blocked 0s | grill 3m, research 4m, audit 3m (2 rounds) | tools 57 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 194k | cost $2.76 opus-5-6 + $0.11 sonnet-5-5 + $0.01 haiku-5-5
