---
id: 026
title: Skills and docs for the new regen workflow
type: task
mode: AFK
status: closed
blocked_by: [018]
---

## Question

The verification skill, the `homebrew-bench` skill and `AGENTS.md` still describe whole-table stamps, full regens of about 46 minutes and a rebuild between tables. Rewrite them for per-row staleness, incremental regen, the canary and the wrapper script.

## Done when

- [x] The verification skill's doctor reports stale rows per table. Its baselines journey runs green in a scratch run with saved evidence: status, a `--dry-run`, a one-spell regen into scratch that runs only that spell's rows, a stop and resume, and `verify --sample`.
- [x] `.agents/skills/verify-homebrew-bench/SKILL.md` section 7 says when a change needs a regen ("the rows `status` names") and no longer says nothing checkpoints or that a rebuild is needed between tables.
- [x] The heavy-job lock resolves to the same file from two worktrees, for example through `git rev-parse --git-common-dir`.
- [x] `AGENTS.md` states the regen rules in six lines or fewer: the script, the thread cap, never hand-edit, when to bump the rules epoch.
- [x] `cargo test -p bench --test skill` passes.

## Notes

- Skills: `writing-for-agents`, `verify-homebrew-bench`, `homebrew-bench`, `domain-modeling` (check `CONTEXT.md` against ADR 0033).
- Sources: section 5 of both audits, Q16 (final wording). The shared lock is added by the merge agent.
- Files: `.agents/skills/verify-homebrew-bench/SKILL.md` (sections 6 and 7), `features/baselines.md`, `scripts/vb` (`LOCK` is `$REPO/target/.heavy-job.lock`, which is per checkout), the references in `.agents/skills/homebrew-bench/` that mention a stale baseline, `AGENTS.md`.
- After this ticket, update the CPU note in the map: the lock is shared.
- Baseline: none.

## Resolution

Done. The verify skill (sections 6 and 7, features/baselines.md, doctor) and `AGENTS.md` now describe per-row staleness, incremental regen, `RULES_EPOCH`, the canary and `scripts/regen.sh`. The doctor prints stale rows per table. The heavy-job lock is `<git-common-dir>/heavy-job.lock` in `vb` and `clean-target.sh`. The baselines journey ran green in a scratch run: status, `--dry-run`, a one-spell run (only bane moved), a stop and resume, and `verify --sample`. A selector needs a copy of the committed table in `--out`, or every other row runs. The spell journal saves finished spells only. Council single-mode claude, round 1, APPROVE 8. Report: `assets/026-skills-and-docs-for-the-new-regen-workflow-report.md`.

Timing: wall 8m, active 8m, user 0s, wait 0s, blocked 0s | implement 7m, audit 54s (1 round) | tools 45 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 107k | cost $1.31 sonnet-5-5 + $0.01 haiku-5-5
