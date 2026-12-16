---
id: 132
title: Skill: zones in live mode and batch reports
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Extend the homebrew-bench skill so a zone spell is run in live mode (`bench zone enter|leave`, the zone events in the log) and read in batch reports. 089 covered intake only.

## Notes

- Skills: `writing-for-agents`, `domain-modeling`, `code-review`. Edit `.agents/skills/homebrew-bench/`.
- Source: [89 Skill: zone spells at intake](089-skill-zone-spells-at-intake.md) (report: ../assets/089-skill-zone-spells-at-intake-report.md) (Resolution: intake text only; live mode and batch reports were left out).

## Resolution

Zone spells are now covered in live mode and batch reports, docs only. `live-mode.md` has a "Zone spells" section: cast (aura takes no target, placed zone takes the roster, take the zone id from the `ZONE ... begins` line since `digest` lists no zones), moments fire by themselves (including ask-mode dice prompts for a PC caster), an aura's members move with `bench move`, `bench zone enter|leave` for what the engine did not see (it already drops a placed member on a move, forced move or teleport), endings read from `zone_end`, and agent clauses applied by judgment. `spell-batch.md` has a "Zone spell" entry under Reading a row: per-cast figure counts only the cast step (Spirit Guardians reads 0.0, a placed zone with `appear` reads 13.3, lift still measured), members, once per turn, never-cast causes (no DECISION line for an unchosen plan), and what the engine leaves out. `spell-zones.md` points to both. `while` and `actions: none` are not documented. Report: ../assets/132-skill-zones-in-live-mode-and-batch-reports-report.md.

Timing: wall 12m, active 11m, user 0s, wait 1m, blocked 0s | implement 5m, audit 5m (2 rounds), fix 1m | tools 121 (14 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 156k | cost $3.47 sonnet-5-5 + $0.03 haiku-5-5
