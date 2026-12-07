---
id: 053
title: Build repeat saves
type: task
mode: AFK
status: closed
blocked_by: [037]
claimed: true
---

## Question

Build the repeat saves decided in [Repeat save DC and modifier repeat saves](038-repeat-save-dc-and-modifier-repeat-saves.md), behind a new `settings.repeat_saves`.

## Notes

- Read the "Decisions" and "Build notes" in the Resolution of [Repeat save DC and modifier repeat saves](038-repeat-save-dc-and-modifier-repeat-saves.md) and follow them.
- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Blocked by [Build flat save bonuses](037-build-flat-save-bonuses.md), because both edit `process_repeat_saves`.
- Decision report of the source ticket: [../assets/038-repeat-save-dc-and-modifier-repeat-saves-report.md](../assets/038-repeat-save-dc-and-modifier-repeat-saves-report.md).

## Resolution

Built as decided, engine 0.1.56. With `settings.repeat_saves`, a repeat save uses the DC of the save that landed the effect or a written `until_save.dc`, `until_save` modifiers roll and fire `on_end`, and instances sharing source, `source_ability`, ability and DC roll once. A bare `until_save` outside a save's `on_failure`, or a `dc` below 1, is refused at load with or without the setting. The baselines moved only their version stamp. `cargo test` passes 705 with 1 ignored. Council round 4 APPROVE (claude 9, gemini 9, gpt 9). See [the decision report](../assets/053-build-repeat-saves-report.md).

Timing: wall 1h09m, active 1h04m, user 0s, wait 4m, blocked 0s | implement 59m, audit 4m (3 rounds), fix 2m, handoff 2m | tools 222 (9 subagent) | limits 0, compactions 0, handoffs 2 | ctx peak 158k | cost $4.85 sonnet-5-5 + $0.02 haiku-5-5
