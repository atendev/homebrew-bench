---
id: 070
title: Build refusal of ability assumptions that resolve nothing
type: task
mode: AFK
status: open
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

<Filled in at close: the decision and the reason for it.>
