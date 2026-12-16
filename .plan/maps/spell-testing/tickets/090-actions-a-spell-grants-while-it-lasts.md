---
id: 090
title: Actions a spell grants while it lasts
type: grilling
mode: HITL
status: open
blocked_by: [084]
claimed: true
---

## Question

Which spells grant their caster an action for as long as they last, and how does the effect vocabulary express that? Cover Call Lightning's bolt, Moonbeam's move and similar, such as Flaming Sphere. Spiritual Weapon is handled by 094's repeat Bonus Action.

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [080 Persistent zone and aura spells](080-persistent-zone-and-aura-spells.md) (decision and build list in its Resolution) (build list item 5).
- Moonbeam's entry (088) holds the move as an agent clause until this lands.

## Resolution

A **spell-granted action** is an action or Bonus Action that a concentration spell gives its caster for as long as the spell lasts. There are two families. An **action repeat** widens 094's repeat grant (ADR 0030): `repeat` names the action it costs, and it may repeat an `area`. A **granted move** widens 096's `move` key (ADR 0025): the caster spends an action or a Bonus Action to re-pick a placed zone. Call Lightning, Sunbeam and Vampiric Touch are in as action repeats. Moonbeam and Flaming Sphere are in as granted moves. Resolved in auto mode: a grilling subagent answered two rounds and accepted every recommendation with amendments. Decision report: [../assets/090-actions-a-spell-grants-while-it-lasts-report.md](../assets/090-actions-a-spell-grants-while-it-lasts-report.md).

- **Which spells (SRD 2024).** Action repeat: Call Lightning ("you can take a Magic action to call down lightning in that way again"), Sunbeam ("take a Magic action to create a new Line of radiance"; its entry now models the first Line only) and Vampiric Touch ("make the attack again on each of your turns as a Magic action"; built by 128 with this vocabulary). Granted move: Moonbeam ("a Magic action on later turns to move the Cylinder") and Flaming Sphere ("As a Bonus Action, you can move the sphere"). Already built by 094: Spiritual Weapon, Arcane Hand, Arcane Sword and Conjure Fey. Not in, each for a stated reason:
  - Produce Flame and Flame Blade. The cast fires nothing and only readies an attack that can be used on the cast turn. That is a different shape, so it goes to fog.
  - Eyebite. It has the action-repeat shape, but its choose-one condition and its "can't target a creature again if it has succeeded on a save" rule need their own work, and it is not in the curated set. Fog.
  - Heat Metal. It needs to know whether a stat block carries metal, which is not modeled. Agent clause.
  - Telekinesis. Its contest and forced movement are not modeled, so its agent clause stays.
  - Expeditious Retreat, and Conjure Woodland Beings' Disengage. These are extra-action self modifiers, 080's existing vocabulary.
  - Hex and Hunter's Mark moving their mark. The on-hit rider tickets own them.
  - Summon commands. 081 and ADR 0026 own them.
  - Compulsion. It is caster-directed control, already fog.
  - Phantasmal Force and Storm of Vengeance. They act on the caster's turn with no action, so they are caster-turn moments (100).
  - Mage Hand, the illusions, Arcane Eye, Levitate, Control Water and the other non-combat grants. The map puts non-combat play out of scope.
- **`repeat` names its action.** The boolean becomes `repeat: "bonus_action" | "action"`. The four `repeat: true` entries (Spiritual Weapon, Arcane Hand, Arcane Sword, Conjure Fey) and `engine/tests/repeat.rs` migrate to `"bonus_action"`. The loader refuses `true` with a message that names the two values. Batch and live read the same value. Rejected: a mixed bool-or-string type, and a sibling `repeat_with` key. Both keep two spellings for one fact.
- **Area repeats.** A repeated effect may be an `area` whose inner effect is an `attack` or a `saving_throw`. It still may not be a zone or a delayed effect. Each repeat runs the area pick afresh at the cast level, with no roster carried over. Batch uses the existing area pick with the allies it catches, and a `self_` origin such as Sunbeam's Line is taken from the caster's position at that moment. In live mode the user names the targets, up to the area's size-class count, as in a live cast of that area. 0030's "one target in policy" stays for non-area repeats. Call Lightning: a 5-ft-radius Sphere at `target_point` holding a Dex save, 3d10 lightning, half on success, plus 1d10 per slot level. The rule that the point must lie under the cloud, and the extra 1d10 in an outdoor storm, are agent clauses. Rejected: keeping Call Lightning and Sunbeam one-shot.
- **`move` names its action.** `move: "with_caster" | "action" | "bonus_action"`, on placed zones only. The loader refuses `move` on an aura. With `action` or `bonus_action`, the caster may spend that action on a later turn to move the zone. The move runs `with_caster`'s re-pick: `tactics::zone_repick` picks and the engine applies `repick_zone`. Ties keep current members, dropped members leave, added members join and fire `enter`, and the move logs `zone_move`. The difference is that it runs on the spent action, not at turn start. Moonbeam: `move: "action"` with `on: ["appear", "enter", "end_turn"]`. The re-pick firing `enter` covers "when the spell's area moves into its space". Rejected: a separate `granted_move` key, and treating a move as a repeat of the zone effect.
- **The `moved_into` moment.** This is a new zone moment. On each move, by any `move` value including `with_caster`, it fires on at most one creature: the first creature the re-pick adds, in the pick's own order (threat, then the keep-current rule). A creature that was already on the roster is never moved into. A `zone enter` command never fires it. The once-per-turn record covers it like every moment. Flaming Sphere: a placed zone, Sphere radius 5 at `target_point`, `on: ["moved_into", "end_turn"]`, `move: "bonus_action"`, a Dex save for 2d6 fire with half on success, and 1d6 more per slot level. It has no `appear`, because the text deals no damage at creation. The cap of one follows "the sphere stops moving for the turn". Homebrew whose area hits every creature it moves into uses `enter`, and intake flags that a creature walking in also triggers it. Rejected: `on: ["enter", "end_turn"]`, which would wrongly fire a save in live mode when a creature walks up to the sphere.
- **Lifetime.** Every spell-granted action needs a concentration spell. The loader refuses both `repeat` and `move: "action" | "bonus_action"` on a non-concentration spell, and its message names both keys. A grant ends when concentration ends, and a move grant also ends whenever its zone does. A caster therefore holds at most one spell-granted action at a time.
- **Arming.** No grant can be used on the cast turn. Every grant arms at `finish_turn`, and a pre-cast spell arms its grant at once (0030). That matches Moonbeam ("on later turns"), Call Lightning and Vampiric Touch, whose cast already spent the action. Flaming Sphere's text would allow a cast-turn ram. Losing it is a recorded understatement, and it is cheaper than a `from` knob for one spell.
- **Planning an action repeat.** `repeat_plan` for an `action` repeat is an action plan, and the policy takes it when it beats every other action plan. A `bonus_action` repeat stays a Bonus Action plan (0030). For a cast's value, `repeat_gain` for an `action` repeat nets out the action it costs. Per round, the gain is the repeat score minus the score of the caster's best slot-free action plan that keeps concentration (a cantrip or a weapon attack). That difference is floored at 0, then multiplied by `repeat_rounds`. The baseline is computed once per cast evaluation and is the same plan the turn competition uses, so the two can't disagree and the scores stay reproducible. A `bonus_action` repeat keeps 0030's gross gain. Rejected: using the gross gain for both kinds, which overstates Call Lightning against Fireball.
- **Planning a granted move.** When a caster has an armed move, the move plan runs `tactics::zone_repick`. If the roster would not change, the plan is worth 0 and is never taken. Otherwise it scores two things:
  - the net value of what the move fires on the members it adds (`enter`, and `moved_into` on the capped creature), opponents minus allies;
  - the change in the zone's net per-round trigger value, new roster minus old, times `repeat_rounds`.

  A move plan competes only with plans of its own action kind. That direct competition is its opportunity cost, so a Magic-action move needs no further netting. One Bonus Action is spent per turn, whichever Bonus Action plan wins. The cast value of a zone with a granted move stays 086's value, with no move gain. That is a recorded understatement. In batch no creature joins a placed zone after the cast (ADR 0025, "Placed zone roster"), so a static roster only shrinks as members die or move away, and a move is what refills it.
- **Live mode.** An action repeat uses the live act `repeat`, which spends the action that its `repeat` value names. A granted move gets `bench zone move <cast> <creatures...>`. It spends the granted action and sets the roster to the creatures named. Dropped members leave, and added members fire `enter` and `moved_into` as the batch re-pick does. The DM names the creature the sphere stops at, so the first named creature takes `moved_into`. Both refuse a spent or unarmed grant with the messages `repeat` already uses. `with_caster` still has no command.
- **Known limits.**
  - Flaming Sphere's cast-turn ram is lost.
  - In batch the pick's order chooses which creature the sphere stops at, standing in for the caster's choice.
  - A zone with a granted move gains nothing at cast.
  - No move distance. Moonbeam's 60 feet and Flaming Sphere's 30 feet are not modeled. The engine reads position only as bands and engagement, with no grid ([082](082-barrier-cage-and-terrain-spells.md), ADR 0003). So a granted move re-picks from the whole fight, as the cast's own area pick and `with_caster`'s re-pick already do. This overstates the 30-foot sphere most. A homebrew move distance is accepted and recorded as an intake flag, not refused.
  - Call Lightning ignores where the cloud is.
  - The action-repeat baseline counts only slot-free plans. A second leveled spell that keeps concentration (Fireball) is not netted, so a caster with slots left is slightly overvalued.
- **Records.** This design ticket writes no ADR. The build tickets amend ADR 0030 (action and area repeats, the `repeat` values and the migration) and ADR 0025 (granted moves and `moved_into`). They replace 0025's line "Ticket 090 reuses `move` for Moonbeam's action-gated move" with how it does so, and update the CONTEXT.md entries Repeat grant and Movable zone. A new ADR is written only if a build finds an amendment too large.
- **Builds** (the master numbers them):
  1. *Build action and area repeats* (AFK, regen; no open blockers). It covers the `repeat` values and their migration, area repeats, the action-plan `repeat_plan`, the netted `repeat_gain`, the live `repeat` with an area, a new `call-lightning` entry, and Sunbeam moved to `repeat: "action"` with its agent clause dropped. It amends ADR 0030 and CONTEXT Repeat grant. 128 (Build Vampiric Touch lifesteal) is re-blocked on it and uses `repeat: "action"`.
  2. *Build granted zone moves* (AFK, regen; blocked by 088 for Moonbeam's entry). It covers `move: "action" | "bonus_action"`, `moved_into` with its cap, the move plan, `bench zone move`, Moonbeam on `move: "action"`, and a new `flaming-sphere` entry. It amends ADR 0025 and CONTEXT Movable zone. Flaming Sphere's entry may land before 088 if needed, because only Moonbeam's part waits.
  3. *Skill: spell-granted actions at intake* (AFK; blocked by 1 and 2). It covers the `repeat` values, area repeats, the `move` values, `moved_into`, the out list above and the intake flags. It extends 095's repeat-grant text and 089's `references/spell-zones.md`.
- **Fog.** Spells whose cast only readies an attack usable on the cast turn: Produce Flame and Flame Blade. Eyebite's choose-one condition, and its rule that it never targets a creature that saved.

## Handoff

- Branch `t3/spell-lasting-actions-design`, SHA b342bc2 (pushed). Child of wayfinder-master, tag `wfm-spell-testing-090-1797386584`, auto mode.
- Done: two grilling rounds (sonnet subagent accepted every recommendation with amendments, folded into the Resolution above). Resolution drafted (4060dfe). Round 1 fixes (b342bc2).
- Council round 1 (two-seat auto: claude + gemini; gpt skipped, Copilot credits 18 <= 20). claude seat: DISAPPROVE 7. (1) blocking: move distance (60/30 ft) unmodeled and not in Known limits. Fixed: a "No move distance" known limit citing 082's no-grid decision. (2) minor: "a placed roster only shrinks" had no evidence. Fixed: cites ADR 0025 "Placed zone roster". gemini seat: no verdict. The first try stalled on a shell-command approval (runtime full-access is refused under the parent's auto mode). The retry, briefed to use file-read tools only, was cancelled at handoff while still running.
- Last audit round: 1. Next: a new council from round 2. Send the claude seat its two ledger rows with the fixes, and give the gemini seat the full brief, telling it to use file-read tools only with no shell commands.
- Left in order: council to APPROVE (max round 5), the decision report at `.plan/maps/spell-testing/assets/090-actions-a-spell-grants-while-it-lasts-report.md` (decisions Q1-Q9 and R1-R7 are all in the Resolution; every one was made by the main thread and accepted by the grilling subagent), the Timing close, then set the ticket closed/unclaimed, delete this section, commit, push, open a PR against `wayfinder/spell-testing-master` and return DONE. Leave map.md alone.
- Read first: this ticket's Resolution, `docs/adr/0030-repeat-spell-attacks.md`, `docs/adr/0025-zones.md` lines 28-36.
- Brief files for the council (scratch, may be gone): `/tmp/claude-1000/-home-aten--t3-worktrees-homebrew-bench-t3-5f8265f2-0c25d246e190683a/6b19c343-e3a4-4a0b-b55d-1b89208ffdf0/scratchpad/090-brief-r1.md` and `090-context.md`.
