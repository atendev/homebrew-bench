---
id: 059
title: Roll modifiers in spell entries do nothing when cast
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

A `roll_modifier` in a spell entry has no effect when the spell is cast. Should the engine apply it, or should the loader refuse it?

## Notes

- Skills: `domain-modeling`, `grilling`.
- Surfaced by [Batch pre-cast for long spells](039-batch-pre-cast-for-long-spells.md), where roll modifiers do not carry into the fight.
- Decision report of the source ticket: [../assets/039-batch-pre-cast-for-long-spells-report.md](../assets/039-batch-pre-cast-for-long-spells-report.md).

## Resolution

The loader refuses it. A spell entry that holds a `roll_modifier` anywhere fails to load, and the engine gains no cast behavior for one.

Reason: the glossary defines a roll modifier as a trait's standing Advantage or Disadvantage with no duration, and ADR 0005 already refuses one anywhere but the top level of a stat block trait. A spell's Advantage or Disadvantage is a Modifier: `timed_modifier` with `change: advantage` or `disadvantage` already carries the duration, bearer and end rules a cast needs. Applying a `roll_modifier` on cast would duplicate that vocabulary, and a silent rewrite into a `timed_modifier` would drop the lighting key and hide an authoring mistake.

Decisions:

1. **Refuse, don't apply.** The error points the author to `timed_modifier` with `advantage` or `disadvantage`. Lighting-gated spell text, such as "while in sunlight the target has Disadvantage", goes in `agent_clauses`.
2. **Every position.** The refusal covers top-level `effects`, an attack's `on_hit`, a save's `on_failure`, an area's effect, a `timed_modifier`'s `on_end`, and each `delayed` effect. `Effect::holds_roll_modifier` learns to walk `on_end`. That also closes the same gap in stat blocks: today a `roll_modifier` inside a `timed_modifier`'s `on_end` loads in an action, reaction or trait and does nothing. No data file holds one there (checked across `data/` and `bench-core/`).
3. **Every entry, ungated.** SRD and homebrew entries go through the same parse. The refusal fails the whole entry, with no partial load and no settings flag, because it changes no entry that did anything. A saved homebrew list holding one fails to load, with no migration. This matches the `until_save` refusal from [Build repeat saves](053-build-repeat-saves.md).
4. **One rule.** "No roll modifier in a spell" fires before any lighting check, so a spell never reaches the `unspecified`-lighting refusal.
5. **Error text.** It names the spell id and the path, such as `effects[1].on_hit` or `delayed[0]`. It says a roll modifier is a trait effect and to use `timed_modifier` with `advantage` or `disadvantage`.
6. **Records, written by the build.** No new ADR: this extends ADR 0005's rule. The build adds one sentence to ADR 0005's roll-modifier bullet, adds "A spell never carries one; a spell's Advantage or Disadvantage is a Modifier." to the glossary's Roll modifier entry, and adds a line to the homebrew-bench skill's spell intake reference.
7. **Pre-cast note.** The note in [Batch pre-cast for long spells](039-batch-pre-cast-for-long-spells.md) that roll modifiers "do not carry" into a pre-cast fight becomes moot, because no spell can hold one. `pre_cast.rs` needs no change.
8. **Build shape.** One surfaced build ticket, "Build roll modifier refusal in spell entries", test-first. Its tests cover a roll modifier in each spell position, in a spell's `timed_modifier` `on_end`, and in a stat block action's `timed_modifier` `on_end`. Another test shows a valid `timed_modifier` with `advantage` still loads. It needs no settings flag and no policy change. The engine version is bumped per repo convention, and no baseline cell should move.

Made by the main thread and the auto-mode grilling subagent in one round. Decision report: [../assets/059-roll-modifiers-in-spell-entries-do-nothing-when-cast-report.md](../assets/059-roll-modifiers-in-spell-entries-do-nothing-when-cast-report.md).

Timing: wall 4m, active 3m, user 0s, wait 38s, blocked 0s | grill 1m, audit 2m (1 round) | tools 44 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 119k | cost $1.78 opus-5-5 + $0.11 sonnet-5-5 + $0.01 haiku-5-5
