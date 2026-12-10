---
id: 050
title: Build batch target fill
type: task
mode: AFK
status: open
blocked_by: [034]
claimed: true
---

## Question

Build the batch target fill decided in [Batch targets up to a spell's cap](032-batch-targets-up-to-a-spells-cap.md): every batch plan fills a capped spell's targets up to its cap at the cast level.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- The Resolution of ticket 032 is the spec: the three planner fills (`plan_for`, `modifier_plan`, `heal_plan`), the cap read through the engine helper, the reason wording, the mean-ids diagnostic, the tests, the ADR 0023 "Batch fill" section, the `spell-batch.md` note and the per-spell fill report.
- **Policy version.** Ticket 032 says 6, but [Build counter pricing](034-build-counter-pricing.md) took 6. This build takes the next free number (7, or 8 if delayed spell effects lands first).
- Regenerate the curve, spell panel and spell baseline with `--threads 4` or lower.
- Decision report: [../assets/032-batch-targets-up-to-a-spells-cap-report.md](../assets/032-batch-targets-up-to-a-spells-cap-report.md).

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/build-batch-target-fill-auto-mode`. Audit round: 0 (no council run yet). Base: engine 0.1.74, policy v10; this build is policy v11, engine 0.1.75.

**Done (uncommitted tests compile, nothing run yet):**
- `bench-core/src/tactics.rs`: `fill_cap` (cap via `TargetCount::of` over `engine::cast_effects`, only when `target_cap` is Some) and `fill_note`; fills in `plan_for` (extra ranked opponents with value > 0), `modifier_plan` (rank by own score, extras with score > 1e-9, own+cost once), `heal_plan` (revive downed first, spill into active allies missing HP; heal branch fills with others). Reason prefix `"<ability> on a, b (n of cap)"` only when cap > 1. `POLICY_VERSION` = 11 and its test renamed.
- `batch.rs`: `CastTally.ids`, `Log.plan_ids`. `spell_lift.rs`: `FightRecord.ids`, `Row.ids_per_cast` (capped spells only). `spell_report.rs`: prints target ids per cast.
- Cargo.toml and Cargo.lock 0.1.75; CHANGELOG, ADR 0023 "Batch fill" (replaces the unchanged bullet), `spell-batch.md` and `batch-mode.md` notes.
- New tests at the end of the tactics test module (`filler`, `cast_plan`, nine tests). Some use guessed field names (`condition_immunities`, `creature_type`) in `a_target_the_spell_cannot_affect_is_not_padded_in`; it compiles but may fail.

**Left, in order:**
1. `nice -n 19 cargo test -p bench-core` and fix failures. Expect old tests that assumed one id (tactics, batch, spell_lift fixtures, hash-pinned replay tests). Tighten the engine-refusal test to assert `Ok`, if feasible.
2. Check whether reason strings reach any fingerprint or replay hash.
3. Regenerate `data/baseline/curve.json`, `spell-panel.json`, `spell-lift.json` (see the homebrew-bench skill; `--threads 4` or lower, `nice -n 19`). Diff every moved cell; report up/down win changes with real counts. Write the per-spell fill report (mean ids per cast vs cap, why below cap) from `ids_per_cast` in `spell-lift.json`.
4. Write `.plan/maps/spell-testing/assets/050-build-batch-target-fill-report.md` and commit.
5. Council audit (Claude seat only is acceptable if Gemini and GPT are out of quota; say so), up to 5 rounds.
6. Push, open a PR against `wayfinder/spell-testing-master` if the repo uses PRs, run the Timing close, write the ticket Resolution, delete this section, commit, return DONE.

**Files to read first:** `tactics.rs` (grep `fill_cap`), `spell_lift.rs` (grep `ids_per_cast`), ticket 032's Resolution.
