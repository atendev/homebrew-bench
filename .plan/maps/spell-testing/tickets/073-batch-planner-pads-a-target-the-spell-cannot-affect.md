---
id: 073
title: Batch planner pads a target the spell cannot affect
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Make the batch target fill skip a target a spell's creature-type limit rules out. Hold Person affects only humanoids, but the planner does not read that limit, so after [Build batch target fill](050-build-batch-target-fill.md) it can pad an undead foe into the target list.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Found by the build of 050. Read the "known limits" and the test-coverage row in its decision report first: [../assets/050-build-batch-target-fill-report.md](../assets/050-build-batch-target-fill-report.md). Condition immunity is already read; the creature-type limit is not.
- Reproduce it with a test first: a Hold Person plan against a party-vs-undead cell must not list the undead target.
- Regenerate baselines only if a cell moves. The engine version moves; check whether the policy version must too (a change in which targets a plan lists can move numbers). Diff every moved cell and report win changes with real up and down counts.
- Regen ticket: do not batch it with another regen ticket. Use `nice -n 19` and `--threads 4` or lower.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/batch-planner-target-fill-auto`, tag `wfm-spell-testing-073-1797205214`. Last audit round: 0 (no council dispatched yet). WIP commit: `1634104` (wip: skip targets a spell's creature-type limit rules out). Pushed? No: push without force at DONE.

Done:
- `SavingThrow::reaches(creature_type)` (effect.rs) reads the existing, previously unread `creature_type_gate` (case ignored). Engine `resolve_save` skips the save with a `no_effect` event. Planner `effect_value` returns zero for it; `plan_for` drops a target via `type_barred` (every effect, a cast's own counted, is a save that leaves the type out).
- `hold-person` carries `creature_type_gate: ["humanoid"]`, prose clause removed; standard caster party blocks regenerated (`generate-party.py`; Hold Person now `modeled`).
- Two red-then-green tests in tactics.rs (`a_target_outside_the_spells_creature_type_limit...`, `a_party_facing_only_undead...`). `cargo test --workspace` passes.
- Engine 0.1.76, `POLICY_VERSION` 12 (tests in batch.rs and tactics.rs updated), ADR 0023 bullet, batch-mode.md, CHANGELOG. Curve, panel and spell-lift regenerated with `--threads 4`.

Regen results (old copies in the scratchpad `old/`, or `git show cb406e5:data/baseline/...`):
- Curve: 620 cells, 77 moved, wins up in 11, down in 57, equal in 9; 0 band changes; largest CR 7 level 4 0.3017 to 0.2317. Cause: the party's Hold Person no longer paralyzes non-humanoid foes.
- Panel: membership changed at level 5 (young-black-dragon out, remorhaz and young-bronze-dragon in) and level 7 (djinni out, fire-giant in); 51 kept members, 1 up, 1 down, 49 equal.
- Spell lift: 355 rows, 106 moved. Measured 230 to 229, never_cast 78 to 79. Of 225 rows measured both times: lift up 15, down 33, same 177. Hold Person rows 0, 1, 3, 6, 7 go measured to never_cast; hold-monster row 0 goes never_cast to measured.

Left, in order:
1. Write the diff (excluding `data/baseline/*.json`) to a file; run `council-audit` (round 1) on it.
2. Fix or rebut problems; up to five rounds.
3. Write `.plan/maps/spell-testing/assets/073-batch-planner-pads-a-target-the-spell-cannot-affect-report.md` (decisions: reuse `creature_type_gate` over a new field; engine enforces too; v12 bump; remove clause; gating only in `plan_for`, not Area, modifier or heal plans; party regen). Commit it.
4. `wf-time.py close`, fill Resolution, status closed, remove this section, commit, push, open PR against `wayfinder/spell-testing-master`.

Surfaced candidates: Hold Monster has no Undead exclusion in data; cast card does not warn on a gated target.

Files to read first: bench-core/src/tactics.rs (`type_barred`, tests near `a_target_the_spell_cannot_affect`), bench-core/src/effect.rs, bench-core/src/engine.rs (`resolve_save`).
