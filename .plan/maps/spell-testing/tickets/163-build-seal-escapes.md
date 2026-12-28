---
id: 163
title: Build seal escapes
type: task
mode: AFK
blocked_by: [098, 099]
---

## Question

Build escapable seals per 119's Resolution, item 1 of "Tickets to add", with a test for each of its three planner points.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [119 Maze Study-action Intelligence escape](119-maze-study-action-intelligence-escape.md) (scope under "Tickets to add").
- No shipped entry uses an escapable seal, so no regen and no policy or engine version bump is expected (119 asks for both bumps, which contradicts "no regen"). Use a feature epoch only if rows move; `bench baseline verify --sample N` checks that.
- From [156](156-creatures-that-leave-the-fight.md): owns the short-seal rule, with a test for a one-round seal on the last standing party member, and drops the known limit from the seal ADR.
- From [165](165-phantasmal-force.md): shares `EscapeCheck`, `choose_escape` and the concentration helper with [214](214-build-source-turn-start-modifiers-and-modifier-escapes.md). Whichever lands first adds them and the others reuse them. Never run 163, 167 and 214 side by side.

## After the engine overhaul

`intelligence_investigation` and seal support in `holds_by_concentration` (`engine/concentration.rs`) are not built. `EscapeCheck` (`effect.rs`) and `choose_escape` (`tactics.rs`) exist for ability checks.

## Resolution

<Filled in at close: the decision and the reason for it.>
