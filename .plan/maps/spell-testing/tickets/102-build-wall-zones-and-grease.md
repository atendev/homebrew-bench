---
id: 102
title: Build wall zones and Grease
type: task
mode: AFK
status: open
blocked_by: [086]
claimed: true
---

## Question

Build the `wall: true` key on placed zones from 082 (batch members step out at the start of their own turn unless `walk_speed` is 0 or `can_act` is false; wall planner value is `appear` plus `end_turn` value only on members that cannot move; policy bump) and the entries Blade Barrier, Wall of Fire, Wall of Ice, Wall of Thorns and Grease (placed zone: Dex save, Prone on `appear`, `enter` and `end_turn`). Cover, Difficult Terrain and passage blocking stay agent clauses.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [082 Barrier, cage and terrain spells](082-barrier-cage-and-terrain-spells.md) (decision and build list in its Resolution).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.
- This ticket moves the existing wall-of-fire and wall-of-ice rows: include a diff of them.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/wall-zones-grease-auto-mode`, worktree `/home/aten/.t3/worktrees/homebrew-bench/t3-5f606a24-8ad2feffc18e5ee7` (panel regen writes there).

Done: code, five entries, tests, ADR 0025/0028, CONTEXT, CHANGELOG, engine 0.1.113, policy v21. Deslop done (no changes). Council round 1 APPROVE (two-seat: claude 8, gemini 8, gpt skipped, Copilot credits 17). Declined minors: (claude) wall test reuses a combatant index across arenas; (gemini) `zone_plan` reason string overcounts wall firings, numbers unaffected. Curve regen done and committed.

Left, in order:
1. Panel regen was started with `scripts/regen.sh panel` (see `target/.regen.job`, log in `target/regen/`). Wait for it; rerun the same command if it died.
2. `scripts/regen.sh generate --spells`, then `bench baseline status` and `--spells` must be current.
3. `flock "$(git rev-parse --git-common-dir)/heavy-job.lock" env nice -n 19 cargo test --no-fail-fast` (before regen, only 5 stale-table tests failed: 2 in `bench/tests/cli.rs`, 1 lib, 1 calibration, 1 spell_row_fingerprints). `bench baseline verify --sample 40 --threads 4`. `scripts/slow-tests.sh`; name new entries.
4. Diff the wall-of-fire and wall-of-ice spell rows (ticket Notes), report new rows for blade-barrier, wall-of-thorns, grease; check curve cells moved versus `wayfinder/spell-testing-master`.
5. Report to `assets/102-build-wall-zones-and-grease-report.md`, timing close, resolution, commit, push, PR against `wayfinder/spell-testing-master`, link it. No CI. Do not edit map.md.

Shell guard note: it held a Python script rewriting `data/spells/effects.json`; the user chose Skip, so entries were added with the Edit tool.
