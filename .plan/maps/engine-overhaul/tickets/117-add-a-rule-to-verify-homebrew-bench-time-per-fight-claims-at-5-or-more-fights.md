---
id: 117
title: "Add a rule to verify-homebrew-bench: time per-fight claims at 5 or more fights per cell"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Ticket 027 timed per-fight savings at `--fights 1`, where a fixed cost of about 7 to 8 s per curve pass swamps the per-fight cost, and so reported "no change" against savings that were real (ticket 108). Add a rule to the `verify-homebrew-bench` skill (`.agents/skills/verify-homebrew-bench/SKILL.md`): time a per-fight claim at 5 or more fights per cell, never at `--fights 1` alone, and say why.

## Done when

- [ ] `verify-homebrew-bench` carries the rule in the timing section, with the reason in one or two sentences.
- [ ] The rule says a `--fights 1` timing may be reported as fixed cost only.

## Notes

- Source: surfaced by [Find where per-fight CPU went](108-find-where-per-fight-cpu-went.md). Findings: `assets/108-findings.md`. Report: `assets/108-find-where-per-fight-cpu-went-report.md`.
- Skills: `writing-for-agents`.
- Skill and doc edit only. No code, no regen.

## Resolution
