---
id: 171
title: Dodge as an action any creature can take
type: grilling
mode: HITL
status: closed
blocked_by: [158, 169]
claimed: false
---

## Question

Should an uncommanded summon's Dodge gain the benefit, and may any creature choose to Dodge?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [120 Bestow Curse choice](120-bestow-curse-choice-of-curses.md), Resolution.
- The source ticket expected moved summon rows and a `RULES_EPOCH` bump. Neither holds: see Resolution, Versioning.

## Resolution

**Yes to both, in live. In batch only an uncommanded summon Dodges.** Resolved in auto mode: a grilling subagent answered three rounds. Decision report: [../assets/171-dodge-as-an-action-any-creature-can-take-report.md](../assets/171-dodge-as-an-action-any-creature-can-take-report.md).

**The benefit.** Every Dodge gives what the forced Dodge gives today, through the one `dodging` flag: until the creature's next turn starts, attacks against it have Disadvantage if it sees the attacker, and its Dexterity saves have Advantage. Incapacitated or Speed 0 suspends it, read when the roll is made. An uncommanded summon's Dodge gets it too.

**Who and when, in live.** Any creature that can act, on its own turn, with its Action unspent: a PC, a monster, a commanded or `free` summon. It is refused while the creature can't act or a no-action effect holds it. At Speed 0 it is allowed, and the log says it has no effect while Speed is 0. The engine never Dodges for a summon nobody commanded: the agent or user types it, and the live skill text says to.

**Command.** The built-in id, widened: `bench action <actor> dodge [--extra]`. No `bench dodge`. An ability with id `dodge` in the actor's stat block wins over the built-in, as with `command`, except that an uncommanded summon always gets the built-in. `--extra` follows the path of `disengage --extra`: refused with no extra action or when the grant has an `only` list; otherwise it spends the extra action and leaves the Action. The `only` list gains no `dodge` use, because SRD Haste doesn't allow it.

**Wording.** A spent Action on a Dodging creature is refused with "action already used: <id> is Dodging". The save-roll label becomes "Dodge" for both kinds. No new stored field. The log is outside `game_hash`, so wording can't break a replay.

**Batch.** The policy never chooses Dodge, a known bias to record in ADR 0012. A fallback Dodge on a turn with no plan would never have been a legal gain in the fights measured: one fight at each of levels 3, 8 and 14 for the 163 fixtures that run without an `--assume` (the other 178 are refused, so unmeasured) gave 2,844 Action decisions, 31 with no plan. In 20 the creature was Incapacitated, Paralyzed or Unconscious. The other 11 were all a vampire in mist form, whose trait says it "can't take any actions", so a fallback would have given it a Dodge the rules forbid ([script](../assets/171-count-no-plan-turns.py)). Homebrew may differ. A scored Dodge would weigh damage avoided like damage dealt without seeing that foes switch targets, so weak attackers under focus would Dodge every round. `command` is still valued against a Dodge worth 0, now because summon soak is unvalued, not because Dodge does nothing.

**Versioning.** One new last rules vintage step, `Dodge`. Below it an uncommanded summon's `dodge` stays the old no-op that spends the Action, with or without `--extra`, and any other creature's is refused as today. The same commit raises the `summons` feature epoch from 0 to 1. `RULES_EPOCH` and `POLICY_VERSION` stay. No committed spell has a `summon` effect yet, so no row goes stale and no regen is needed.

**Known limit.** The engine doesn't model a trait like the mist form's "can't take any actions", so live accepts its Dodge as it accepts its Disengage. The live skill text says to check the trait.

**Left out.** Dodge as a Bonus Action or an ability effect (Patient Defense): no fixture or party member uses one, and the vocabulary grows on demand.

**Records.** `CONTEXT.md` gains **Dodge** now, and **Forced Dodge** leans on it. No new ADR. The build amends ADR 0026 (the no-op text and the rejected "Dodge condition"), 0012 and 0035.

**New tickets** (the master numbers them):

1. **Build the Dodge action**: task, AFK, not blocked. Everything above, plus the live skill text. Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`. No committed entry has a summon, so tests build their own. Test: the benefit ends at the summon's next turn start and on a skipped turn; a creature's own `dodge` ability still runs, and an uncommanded summon with one still gets the built-in; `--extra` with an open grant, an `only` grant and none; a save below the `Dodge` vintage with a summon's `dodge` (also with `--extra`) replays to the same hash. Two spots: `intercept_action` takes no `extra` today, and `engine/tests/turn_start.rs` asserts the old refusal text. Check with `bench baseline status` and `bench baseline verify --sample 40 --threads 4`.
2. **Speed 0 while Paralyzed, Petrified or Unconscious**: task, AFK, blocked by 1. Found while measuring: batch walks such creatures into melee ("troll is unconscious", then "troll moves to engaged"), because `walk_speed` zeroes Speed only for Grappled and Restrained. In the 2024 rules those three conditions also set Speed 0; the text of Stunned and Incapacitated doesn't (`data/srd/2024/5e-SRD-Conditions.json`). It needs a vintage step and a `RULES_EPOCH` bump, so a full regen, which needs the user's say-so. Retest the Dodge's Speed 0 cases.

"SRD summon entries" (093) also takes a block on build 1, so the rows of Animate Objects are generated once, under the new rule. "Skill: summon spells" (095) already waits on 093.

Timing: wall 10m, active 10m, user 0s, wait 0s, blocked 0s | grill 7m, implement 37s, audit 1m (2 rounds), fix 56s | tools 51 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 176k | cost $2.58 opus-5-6 + $0.02 haiku-5-5 + $0.13 sonnet-5-5
