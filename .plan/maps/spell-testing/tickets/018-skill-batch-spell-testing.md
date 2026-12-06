---
id: 018
title: "Skill: batch spell testing"
type: task
mode: AFK
status: open
blocked_by: [010, 017]
claimed: true
---

## Question

Write the agent steps for testing a homebrew spell in batch ([ADR 0020](../../../../docs/adr/0020-spell-lift-as-the-spell-value-metric.md), [ADR 0021](../../../../docs/adr/0021-homebrew-spell-entries-written-by-the-agent.md)) into the `homebrew-bench` skill.

## Notes

- Skills: `writing-for-agents`, `domain-modeling`, `code-review`.
- After intake: resolve clauses through the assumptions file, run `bench batch --test-spell <id> --spell <file>`, and read the report: placement, neighbours, "level with", thin data, "never cast", "not measured", stale baseline.
- Honest output rules from `SKILL.md` apply. Never turn placement into a pass or fail.
- Point `SKILL.md` at the new steps for a pasted spell, beside the monster flow.

## Resolution

<!-- Filled in at close. -->

## Handoff

Branch `t3/spell-testing-batch-auto-mode`, work SHA 5816949 (this section is the commit after it).

Done: new `references/spell-batch.md`; `SKILL.md` and `spell-intake.md` point to it; CHANGELOG line. Claims checked against real runs of the 0.1.48 binary. No engine change, no version bump.

Left, in order:
1. Triage round 1 minors (all claude seat):
   - `--seed`/`--levels` refused: valid, `--levels 1-20` (the default) passes (`bench/src/main.rs` run_lift). Fix wording.
   - "id contains caster": rebut, `party.rs` role_rank uses `contains`.
   - New vocabulary terms unverified: rebut, `CONTEXT.md` lines 151-176.
   - Cantrip levels and `data.*` layout: rebut, `plan_rows` uses CANTRIP_LEVELS; a real run's JSON had `data.rows`, `data.text`.
2. Council round 2+ (new council).
3. Decision report to `assets/018-skill-batch-spell-testing-report.md`; note code-review ran inline (no extra subagents), no grilling.
4. Timing close, resolution, commit, push (no force), PR against `wayfinder/spell-testing-master` if the repo uses PRs, return DONE. Leave map.md alone.

Council: round 1 used. claude APPROVE 8 (4 minors above), gpt APPROVE 9 (none), gemini no reply after 20 min, cancelled. No open blocking problem. Gemini has not judged the work.

Read first: `.agents/skills/homebrew-bench/references/spell-batch.md`, this ticket. Commits carry no Co-Authored-By line.
