---
id: 141
title: Build repeat-save damage
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build 106's `repeat_damage: [Damage]` key on the saving throw: loader rules, engine resolution at the repeat-save moment, live dice treatment, upcast `extra_dice`, and planner valuation (average repeat damage times the sum of p^k over the buff horizon). `engine_version` and the policy version both bump. It adds no entries and moves no baseline, so it is not a regen ticket.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [106 Weird fear plus repeating damage](106-weird-fear-plus-repeating-damage.md) (report: ../assets/106-weird-fear-plus-repeating-damage-report.md) (Build 1).

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/repeat-save-damage-auto-mode-2` (from `ba6a171`; the older branch is held by another worktree). Tag `wfm-spell-testing-141-1797386584` (child of master: no CI, no merge, commit every time, no unslop on the report, report to `.plan/maps/spell-testing/assets/141-build-repeat-save-damage-report.md`; engine 0.1.85, ADR 0032, policy v18). Council rounds so far: 0 (no audit run).

Done and committed (all code, tests, docs):
- Loader, `RepeatDamage` state record, engine resolution (`record_repeat_damage` in `resolve_save`, `deal_repeat_damage` called from `grouped_repeat_saves`), upcast in `add_dice`, planner `repeat_damage_value` in `tactics.rs`, `POLICY_VERSION` 18, `batch.rs` and `batch-mode.md` say v18.
- Tests: `bench-core/src/engine/tests/repeat_damage.rs` (12, all pass) and one planner test in `tactics.rs`.
- Cargo.toml/lock 0.1.85, `docs/adr/0032-repeat-save-damage.md`, ADR 0012 line, CHANGELOG, CONTEXT.md term.

Left, in order:
1. Council audit round 1 on the diff `git diff da3f5a7..HEAD` (judge against ticket Question and the 106 report decisions 1 to 12). Fix problems, up to five rounds.
2. After APPROVE, regenerate baselines once (~55 min; stale version stamps fail 10 tests: `cli.rs` curve and spell-table tests, `spell_baseline` unit tests, `committed_*` tests). The numbers should not move, only stamps. Order: panel first if stale (see `bench baseline generate --help`), then `nice -n 19 cargo run -q -p bench -- baseline generate --threads 4`, then the same with `--spells`. Never hand-merge baselines. Check `git diff --stat data/baseline` shows only stamp changes plus any real moves; report any real move.
3. `nice -n 19 cargo test --no-fail-fast` all green.
4. Write the decision report (no unslop), `wf-time.py close`, record the resolution in the ticket (delete this section, leave map.md alone), commit, push without force, open a PR against `wayfinder/spell-testing-master` and link it, return DONE with Decisions line.

Known nits to mention in the report: clippy has only old warnings. Known bias: a record left by a condition that ended another way waits for the next repeat save to drop (ADR 0032).

Read first: this section, `docs/adr/0032-repeat-save-damage.md`, `git diff da3f5a7..HEAD --stat`.
