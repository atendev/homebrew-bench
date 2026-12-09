---
id: 070
title: Build refusal of ability assumptions that resolve nothing
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Build the decision from [Ignored assumption on a modeled ability does nothing](065-ignored-assumption-on-a-modeled-ability-does-nothing.md): batch, its replay and spell lift refuse an `abilities.<id>` assumption that has nothing to resolve, and the `ignored` label becomes "Left out by assumption".

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Read the Resolution of 065 first ("The rule", "The report", "Build", "Acceptance", "Records"), then its decision report: [../assets/065-ignored-assumption-on-a-modeled-ability-does-nothing-report.md](../assets/065-ignored-assumption-on-a-modeled-ability-does-nothing-report.md).
- The builder first greps committed assumption files, fixtures and tests for `abilities.<id>` assumptions that would now be refused and fixes them in the same change.
- Engine version bump; no policy bump and no baseline regeneration, since a refusal changes no fight.
- Docs: `batch-mode.md`, `spell-batch.md` and `CONTEXT.md` ("Standing assumption") as 065's Records say. No new ADR.

## Resolution

Built as decided in 065, engine 0.1.67. `batch::prepare` now calls `check_ability_assumptions`: an `abilities.<id>` with nothing to resolve (modeled, inert, or partly_modeled without clauses) or naming no ability of the monster is refused before any fight, for batch and its replay. `spell_lift::check_assumptions` (called by `run` and `replay_fight`) refuses every `abilities.` path and holds the old spell-clause checks. The `ignored` label is "Left out by assumption", and an `ignored` ability whose effects run and which has clauses gets the note "Modeled effects run; agent judgment left out: <clauses>". Council added two fixes: `member_fights` made private, and `abilities.spells.*` ids refused so they cannot masquerade as spell clause paths. No committed assumption was refused by the new check; a test runs `ignoring_unresolved` on all 341 fixtures.

The ticket said no baseline regeneration, but the version bump alone makes curve, panel and lift stale (tests fail), so all three were regenerated; each diff is the `engine_version` line only, which confirms no fight moved. Parallel builds 064 and 069 also bump the version, so the master regenerates once after merging.

Decision report: [../assets/070-build-refusal-of-ability-assumptions-that-resolve-nothing-report.md](../assets/070-build-refusal-of-ability-assumptions-that-resolve-nothing-report.md).
Council APPROVE in round 1 (claude 8, gemini 8, gpt 9); 0 minor problems declined.


Timing: wall 1h14m, active 1h14m, user 0s, wait 2s, blocked 0s | implement 1h08m, audit 5m (1 round) | tools 97 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 151k | cost $2.61 sonnet-5-5 + $0.01 haiku-5-5
