---
id: 208
title: Build Death Ward
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build the `death_ward` modifier and the Death Ward entry as decided in [157 Death Ward](157-death-ward.md): the engine check, load rules, batch price and pricing against a warded creature.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: the Resolution of 157 (report: ../assets/157-death-ward-report.md).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/death-ward-auto-mode`, code at 775c608a. Base `wayfinder/spell-testing-master`.

Done: engine, load rules, planner pricing, `death-ward` entry, intake line, ADR 0005/0012 bullets (CONTEXT.md already had the term), 22 tests, deslop. Full `cargo test` had one failure, `bench/tests/cli.rs:564` (stale-row count), expected until regen.

Audit: round 1 done, next is round 2 (count from there). Seats claude (haiku) and gemini; gpt has no quota (auto two-seat). Gemini round 1 took over an hour (`t3_thread_wait`).
- claude DISAPPROVE 7: (1) CONTEXT.md unchanged: rebutted, added in 4ac833e6. (2) temp HP: rebutted, `hit_points` in tactics/read.rs:12 adds it. (3) `harmful`: rebutted, as gemini 1. (4) loose concentration assert: fixed.
- gemini DISAPPROVE 6: (1) pre_cast.rs `harmful` untouched: rebutted, its `None` arm (engine/pre_cast.rs:172-180) lists only Reactions/Actions/BonusActions/BehaviorTable/source rider, so DeathWard is helpful. (2) area plans keep a kill bonus: rebutted, tactics/area.rs has none (no `threat` call; survival is `-harm_damage`). (3) vanish use lost the bonus: fixed in 775c608a, no own test. (4) concentration assert: fixed (`concentration_save`).

Left, in order:
1. Round 2: both seats, changed hunks plus their rows.
2. After APPROVE, regen with `scripts/regen.sh` (`baseline status --spells` before: curve 4774/6820 rows stale, spell baseline 443/595, panel stale), then `bench baseline verify --sample 40 --threads 4`, full tests, `scripts/slow-tests.sh`.
3. Decision report to `assets/208-build-death-ward-report.md`, Timing close, resolution, push, PR against `wayfinder/spell-testing-master`, delete this section.

Judgment calls for the report: per-foe damage is max(attack, save); save fallback is summed save damage; events counted as in `ward_holds`; a `while` death_ward on an `ends_on_damage` condition is refused too.

Read first: ticket 157, `bench-core/src/tactics/plan.rs`, `engine/damage.rs`.
