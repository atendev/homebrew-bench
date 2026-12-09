---
id: 061
title: Build roll modifier refusal in spell entries
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Build the decision from [Roll modifiers in spell entries do nothing when cast](059-roll-modifiers-in-spell-entries-do-nothing-when-cast.md): the loader refuses a `roll_modifier` anywhere in a spell entry.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`. Read the Resolution of 059 and its decision report (`../assets/059-roll-modifiers-in-spell-entries-do-nothing-when-cast-report.md`) first; they set the shape.
- Refuse in every position: top-level `effects`, an attack's `on_hit`, a save's `on_failure`, an area's effect, a `timed_modifier`'s `on_end`, and each `delayed` effect. SRD and homebrew entries go through the same parse. No settings flag, no partial load, no policy change.
- `Effect::holds_roll_modifier` learns to walk `on_end`, which also closes the same gap in stat blocks.
- The error names the spell id and the path (such as `effects[1].on_hit` or `delayed[0]`) and says to use `timed_modifier` with `advantage` or `disadvantage`.
- Test first: a roll modifier in each spell position, in a spell's `timed_modifier` `on_end`, and in a stat block action's `timed_modifier` `on_end`. A valid `timed_modifier` with `advantage` still loads.
- Records: one sentence in ADR 0005's roll-modifier bullet, one line in the glossary's Roll modifier entry ("A spell never carries one; a spell's Advantage or Disadvantage is a Modifier."), and one line in the homebrew-bench skill's spell intake reference. No new ADR.
- Bump the engine version per repo convention. No baseline cell should move; if one does, stop and say so. If the baselines are regenerated, this is a regen ticket: do not batch it with other regen tickets (048, 050).

## Resolution

<Filled in at close: the decision and the reason for it.>
