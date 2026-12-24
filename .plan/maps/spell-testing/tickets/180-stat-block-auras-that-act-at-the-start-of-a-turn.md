---
id: 180
title: Stat block auras that act at the start of a turn
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

Should a stat block carry an aura that acts at the start of a creature's turn (Vile Appearance, Ghast's Stench, Pit Fiend's Fear Aura)?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [155 Effects that need a condition on the target](155-effects-that-need-a-condition-on-the-target.md) (report: ../assets/155-effects-that-need-a-condition-on-the-target-report.md); see its Resolution.
- ADR 0025 refuses a zone on a stat block today.

## Resolution

**Yes. A trait may carry the existing `zone` effect as an always-on aura.** ADR 0025's refusal narrows: a zone stays refused everywhere on a stat block except as a top-level effect of an entry in `traits`. Four SRD traits need the start of a turn (Ghast and Hezrou Stench, Pit Fiend's Fear Aura, Sea Hag's Vile Appearance), and five Fire or Heat Auras fit the same shape through the end of the bearer's turn. A separate `aura` variant would copy the roster reading, log lines and live command the zone already has.

**Shape.** Pit Fiend's Fear Aura ("any enemy that starts its turn in the aura", "while it doesn't have the Incapacitated condition"):

```json
{"zone": {
  "area": {"emanation": {"radius": 20}}, "origin": "self_", "on": ["start_turn"],
  "spares": "chosen", "while_able": true,
  "effect": {"saving_throw": {
    "ability": "wis", "dc": 21, "half_on_success": false, "no_damage_on_success": true,
    "immunity_after_success": true, "damage": [],
    "on_failure": [{"condition": {"condition": "frightened", "duration": "until_start_of_next_turn"}}]
  }}
}}
```

Vile Appearance is the same with radius 30, DC 11, no `spares` or `while_able`, `"needs_sight": true` on the zone and `"creature_type_gate": ["beast", "humanoid"]` on the save. Ghast's Stench is radius 5, `con`, DC 10, `poisoned`, no `spares`, `while_able` or `needs_sight`. Hezrou's is radius 10, DC 16, and has no `immunity_after_success`.

**Loader.** On a trait the zone must have origin `self_`, and `duration`, `turns`, `move`, `hold` and the moment `appear` are refused, since nothing is cast. The other five moments are allowed. The trait may not have a `usage`. `while_able` and `needs_sight` are refused on a spell's zone. An aura that an action switches on stays an agent clause.

| Text | Moment |
| --- | --- |
| "starts its turn in/within" | `start_turn` |
| "ends its turn in/within" | `end_turn` |
| "enters ... for the first time on a turn" | `enter` |
| "at the start of each of the monster's turns" | `source_start_turn` |
| "at the end of each of the monster's turns" | `source_end_turn` |

**Life.** The aura goes up when its bearer joins the fight (start, `bench add`, summon), after ranges and engagement are set. It ends when the bearer dies or vanishes. While the bearer is down it has no members, and a healed bearer has its aura again. A condition it landed keeps its own duration when the bearer dies or the creature walks away.

**Two bearers.** Each bearer's trait is its own aura. The once-per-turn record (`ZoneFired`, `bench-core/src/encounter.rs:436`) keys on creature and spell id today, so two ghasts would share one save. For a stat block aura it also keys on the bearer. A spell's record is unchanged. A second Poisoned does not stack (`keep_one_copy`, `bench-core/src/engine/zone.rs`).

**New duration, `until_start_of_next_turn`.** No existing one fits: `rounds: 1` counts the source's turns, `until_end_of_turn` ends before the hag acts, and `until_end_of_next_turn` lasts one whole turn too long. The new one counts on the affected creature, not on the aura's bearer. It ends when that creature's next turn starts, in `start_of_turn` (`bench-core/src/engine/duration.rs:85`), which runs before the zone hooks, so the old Poisoned is gone before the new save. It also ends when that creature is down and its slot is skipped, and after one round when it is outside the initiative order. A turn already under way when it lands does not count. It is allowed wherever `until_end_of_next_turn` is.

**Aura immunity.** `immunity_after_success: true` gets a meaning on a save that is the direct effect of a stat block aura. A creature that succeeds is recorded against that bearer and that trait for the rest of the encounter, and the aura then skips it with no roll and one log line. A feature that turns a failure into a success counts. A creature skipped for its type or sight is not recorded. `bench zone enter|leave` does not clear the record. The record lives beside the zones in the encounter state, not on the zone. On a repeating spell the key means the saver bar, as [117](117-eyebite-retarget-each-turn.md) decided. 117 refuses the key everywhere else, and this ticket narrows that refusal by one more place: the build allows it on an aura's direct save and keeps the refusal for the rest. [161](161-save-immunity-after-a-success-on-monster-actions.md) still owns monster actions and can reuse the record.

**`while_able: true`.** The aura's moments do nothing while the bearer cannot act (`can_act`, `bench-core/src/engine.rs:320`). Only for text that says "while it doesn't have the Incapacitated condition".

**`needs_sight: true`.** A member that cannot see the bearer (`sees`, `bench-core/src/engine/rolls.rs:93`) is skipped with no roll. Moments fire by themselves, so a DM has no pause in which to rule on it. The "true form" part of Vile Appearance stays an agent clause: a DM playing a disguised hag uses `bench zone leave`, which lasts until that creature or the hag next changes band or engagement.

**Who is affected.** "Any enemy" and "of its choice" write `spares: "chosen"`. "Any creature" writes nothing, so ADR 0025's fill can take the bearer's allies at 10 feet or more. The roster reading does not change.

**Names and credit.** The zone shows the trait's id where a cast shows the spell id, and keeps a `zone-N` id, so `bench zone enter|leave` works as it is. Its events carry no source spell, so no spell tally counts them.

**Planner.** No change and no policy bump. The aura takes no decision, and no creature closes or keeps away because of it.

**Known limits.** A `near` archer who is not in melee escapes a 30-foot aura, as with Spirit Guardians. A 5-foot aura never reaches the bearer's allies. Batch creatures do not avoid an aura.

**Death Glare.** A creature that fails at the start of its own turn is Frightened until its next one. One hag turn falls between the two in either initiative order, so [181](181-switch-the-sea-hags-death-glare.md) should test both orders and expect the glare to reach it.

**Versions.** The build needs no rules vintage step, no epoch bump and no regen: the loader refused every zone on a stat block, so no saved fight or fixture has one, and the new keys are left out of the serialized form when absent. Switching a fixture needs no vintage step either, because a saved fight holds its own copy of each stat block (`StatBlockSnapshot`, `bench-core/src/encounter.rs:190`). A vintage gates a rule inside the engine so that an old save replays as it was played (ADR 0035: "the vintage protects replays of saves"). A fight started after the switch has no older rules to keep, and always runs `RulesVintage::CURRENT`. The switch moves that fixture's fingerprint, and the stale rows are regenerated.

**Left out.** Gibbering (a random behaviour table), Unnerving Gaze (a reaction), Mucus Cloud (underwater only) and Aura of Authority (a standing bonus with no moment) stay clauses.

**Records.** `CONTEXT.md` gains **Stat block aura** and **Aura immunity** now. The build adds a "Stat block auras" section to ADR 0025 and an ADR 0005 bullet for the duration. No new ADR.

**Tickets to add** (the master numbers them; this session leaves `map.md` alone).

1. **Build stat block auras**: task, AFK, no regen, not blocked. The loader rules, the registration when a creature joins, the per-bearer record, the duration, aura immunity, the two keys, the ADR text and the monster intake text with the moment table (a trait is `partly_modeled` only when a clause is left over). No fixture changes. Tests: two ghasts on one creature; a success skipped next turn and not by the second ghast; Poisoned gone before the new save, on a skipped slot, and outside the initiative order; an incapacitated Pit Fiend; a Blinded creature and an invisible hag; an Undead against the type gate; a creature that enters and is then at a second moment in the same turn, hit once; a bearer added mid-fight, killed, and healed from 0; each loader refusal; a spell's zone unchanged.
2. **Switch the SRD aura entries**: task, AFK, regen, blocked by 1. Ghast, Hezrou, Pit Fiend, Azer Sentinel, Balor, Salamander, Remorhaz and Fire Elemental (its burning stays a clause).
3. [181](181-switch-the-sea-hags-death-glare.md) stays open and is now blocked by 1 instead of this ticket.

Report: [180 report](../assets/180-stat-block-auras-that-act-at-the-start-of-a-turn-report.md).

Timing: wall 4m, active 4m, user 0s, wait 0s, blocked 0s | grill 3m, audit 51s (2 rounds) | tools 46 (4 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 182k | cost $2.33 opus-5-6 + $0.01 haiku-5-5 + $0.19 sonnet-5-5
