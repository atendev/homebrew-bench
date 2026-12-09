---
id: 061
title: Build roll modifier refusal in spell entries
type: task
mode: AFK
status: closed
blocked_by: []
claimed: true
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

A spell entry that holds a `roll_modifier` anywhere fails to load, with the spell id, the path (`effects[1].on_hit[0]`, `delayed[0]`) and advice to use a `timed_modifier` with `advantage` or `disadvantage` (engine 0.1.63).

- `Effect::roll_modifier_path` walks `on_hit`, `on_failure`, area and `on_end`; `holds_roll_modifier` uses it, so a stat block's `timed_modifier` `on_end` is refused too.
- The check runs in `SpellEffect::parse` and in `check_homebrew_list`, so SRD and homebrew entries, saved state and batch specs all refuse. No settings flag, no policy change.
- Only `engine_version` moved in the curve, spell panel and spell lift baselines after regenerating them; no cell moved.
- Records: ADR 0005 roll-modifier bullet, the glossary's Roll modifier entry, `spell-intake.md`, CHANGELOG.
- Council round 1: claude 8, gemini 10, gpt 9. Decision report: [../assets/061-build-roll-modifier-refusal-in-spell-entries-report.md](../assets/061-build-roll-modifier-refusal-in-spell-entries-report.md).

Timing: wall 42m, active 41m, user 0s, wait 37s, blocked 0s | implement 38m, audit 3m (1 round) | tools 59 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 138k | cost $1.68 sonnet-5-5 + $0.01 haiku-5-5
