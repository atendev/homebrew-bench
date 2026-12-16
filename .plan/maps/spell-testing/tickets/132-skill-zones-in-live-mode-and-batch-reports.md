---
id: 132
title: Skill: zones in live mode and batch reports
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Extend the homebrew-bench skill so a zone spell is run in live mode (`bench zone enter|leave`, the zone events in the log) and read in batch reports. 089 covered intake only.

## Notes

- Skills: `writing-for-agents`, `domain-modeling`, `code-review`. Edit `.agents/skills/homebrew-bench/`.
- Source: [89 Skill: zone spells at intake](089-skill-zone-spells-at-intake.md) (report: ../assets/089-skill-zone-spells-at-intake-report.md) (Resolution: intake text only; live mode and batch reports were left out).

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch t3/skill-zones-live-batch-reports, SHA 05f049b (docs only; claim stays on this ticket). Audit round 1 of 5 used.

Done:
- live-mode.md: new "Zone spells" section (cast, automatic moments, aura by engagement, `bench zone enter|leave`, endings, agent clauses).
- spell-batch.md: "Zone spell" entry in Reading a row (per-cast figure counts only the cast step: Spirit Guardians reads 0.0, a placed zone with appear read 13.3; roster limits; once per turn; never-cast causes; clauses left out).
- spell-zones.md: pointer to both. Probed with a built bench 0.1.83 in the scratchpad (cast, zone enter/leave, move-fires-enter, placed zone roster, batch of spirit-guardians and a placed zone).

Council round 1 (claude seat only returned; gemini cancelled at handoff, gpt out of credits): claude DISAPPROVE 6. Its 3 blocking items say endings (live-mode step 5), turn moments (step 2) and never-cast strings (spell-batch) are unevidenced, because the seat read only the named files. Evidence to rebut with: docs/adr/0025-zones.md (Moments, Endings, Caster-turn moments), docs/adr/0028-zone-planning.md, bench-core/src/engine/zone.rs (zone_end at line 325), bench-core/src/tactics.rs ~924-950 (note strings). Minor 4 (per-cast scope inferred) is backed by the two batch runs above. Minor 5 fixed in 05f049b.

Left, in order:
1. New two-seat council (claude + gemini; `delegate_task` needs runtimeMode auto-accept-edits). Name the ADR files, zone.rs, tactics.rs and the batch run results in each brief so seats can verify.
2. Fix what survives, up to round 5.
3. Write the decision report to assets/132-skill-zones-in-live-mode-and-batch-reports-report.md, commit, run wf-time close, record Resolution, delete this section, push, open PR to wayfinder/spell-testing-master.

Read first: live-mode.md "Zone spells", spell-batch.md "Zone spell" bullet, the ADRs. Diff: git diff 9891746 HEAD -- .agents
