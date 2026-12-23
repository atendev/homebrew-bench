---
id: 117
title: "Add a rule to verify-homebrew-bench: time per-fight claims at 5 or more fights per cell"
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Ticket 027 timed per-fight savings at `--fights 1`, where a fixed cost of about 7 to 8 s per curve pass swamps the per-fight cost, and so reported "no change" against savings that were real (ticket 108). Add a rule to the `verify-homebrew-bench` skill (`.agents/skills/verify-homebrew-bench/SKILL.md`): time a per-fight claim at 5 or more fights per cell, never at `--fights 1` alone, and say why.

## Done when

- [x] `verify-homebrew-bench` carries the rule in the timing section, with the reason in one or two sentences.
- [x] The rule says a `--fights 1` timing may be reported as fixed cost only.

## Notes

- Source: surfaced by [Find where per-fight CPU went](108-find-where-per-fight-cpu-went.md). Findings: `assets/108-findings.md`. Report: `assets/108-find-where-per-fight-cpu-went-report.md`.
- Skills: `writing-for-agents`.
- Skill and doc edit only. No code, no regen.

## Resolution

Added a `Timing a per-fight claim` bullet to `## Rules` in `.agents/skills/verify-homebrew-bench/SKILL.md` (the skill has no timing section). Time at `--fights 5` or more per cell; a `--fights 1` timing is fixed cost only. Council round 1: claude 8, gemini 10. Report: `assets/117-add-a-rule-to-verify-homebrew-bench-time-per-fight-claims-at-5-or-more-fights-report.md`.

Timing: wall 2m, active 1m, user 0s, wait 23s, blocked 0s | implement 55s, audit 1m (1 round) | tools 15 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 76k | cost $0.43 sonnet-5-5 + $0.01 haiku-5-5
