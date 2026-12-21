---
id: 059
title: Structured engine events and plan kinds
type: task
mode: AFK
status: open
blocked_by: [042, 048, 053]
claimed: true
---

## Question

Batch credits damage and healing to spells by parsing the engine's log text, and the policy sorts plans by the first word of their reason. So rewording a log line silently moves committed spell-lift numbers. Carry the facts as fields instead.

## Done when

- [ ] `EngineEvent` carries structured `amount`, `source_spell` and `cast_id`. `Plan` carries a `kind` enum.
- [ ] `tally_casts` folds over fields. No batch accounting matches on message text: a grep for `" casts "`, `" repeats "`, `"ZONE "` and `"regains"` in batch production code finds nothing.
- [ ] A test rewords a log line and the credit stays the same.
- [ ] `bench batch --test-spell` output is identical before and after for spirit-guardians, one summon spell and one repeat spell (5 fights each). The spells equality pass is identical. Log text is unchanged.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: Q8.
- Sites at 1177f6e (find them by name; the files were split):
  - `batch.rs:1119-1121`: `heal_amount` parses "regains N HP" out of the message built at `engine.rs:967`.
  - `batch.rs:1176-1178`: a hand-kept `ZONE_EFFECT_KINDS` list.
  - `batch.rs:1247-1310`: `tally_casts` matches " casts ", " repeats " and "ZONE ", and repeats its credit match at 1256, 1281 and 1304.
  - `tactics.rs:401-403`: `pick_best` matches the reason prefixes "heals" and "revives".
  - `tactics.rs:1218`: `ability.id == "repeat"`.
- The damage and healing credit is a committed number (ADR 0020 reports it beside the lift). It must not move.
- ADR 0006 (log format) holds: the text stays, the fields are added.
- Baseline: moves no numbers. No regen.

## Resolution


## Handoff

Branch `t3/structured-engine-events-plan-kinds`, wip commit 41e84fac. Council audit round 0 (none run yet). Deslop not run yet.

Done:
- `EngineEvent` has `amount`, `source_spell`, `cast_id` (+ `Default`). Set on heal (`resolve.rs`), cast (`resolve.rs`, `cast.rs`), repeat (`action.rs`), zone events and a zone firing's effect events (`zone.rs` `credit_firing`).
- `tally_casts` in `batch/log.rs` folds over fields; `heal_amount` and `ZONE_EFFECT_KINDS` gone. Grep for the four strings in batch production code is empty.
- `Plan.kind: PlanKind`; `pick_best` uses it; `REPEAT_ABILITY_ID` const replaces the `"repeat"` literals in `cast.rs`, `plan.rs`, `summon.rs` (the literal in `action.rs:65` is left to ticket 062).
- Tests: `batch/tests/zones.rs` (reword test), `engine/tests/zones.rs`, `tactics/tests/policy.rs`. `cargo test -p bench-core --lib`: 1141 pass.

Left, in order:
1. Equality pass was NOT identical: curve and panel moved (spells.json identical). Cause found: old `pick_best` matched `reason.starts_with("heals")`, which a multi-target plan (`fill_note` prefix, cap > 1) never matched. Fix just made: those plans get `PlanKind::Fill` (heal.rs lines 50, 95). Rebuilt `target/fast/bench` but NOT re-proved.
2. Re-run the after pass: `/tmp/claude-1000/-home-aten--t3-worktrees-homebrew-bench-t3-fdcdf3aa-1a810aa3710c7f08/6f16a27b-5d08-4970-8928-c6583ee6c982/scratchpad/proof.sh <binary> after` (script and before outputs in `/tmp/claude-1000/-home-aten--t3-worktrees-homebrew-bench-t3-fdcdf3aa-1a810aa3710c7f08/6f16a27b-5d08-4970-8928-c6583ee6c982/scratchpad`, `/tmp/claude-1000/-home-aten--t3-worktrees-homebrew-bench-t3-fdcdf3aa-1a810aa3710c7f08/6f16a27b-5d08-4970-8928-c6583ee6c982/scratchpad/out-before`, `/tmp/claude-1000/-home-aten--t3-worktrees-homebrew-bench-t3-fdcdf3aa-1a810aa3710c7f08/6f16a27b-5d08-4970-8928-c6583ee6c982/scratchpad/bench-before`; `/tmp/claude-1000/-home-aten--t3-worktrees-homebrew-bench-t3-fdcdf3aa-1a810aa3710c7f08/6f16a27b-5d08-4970-8928-c6583ee6c982/scratchpad=/tmp/claude-1000/-home-aten--t3-worktrees-homebrew-bench-t3-fdcdf3aa-1a810aa3710c7f08/6f16a27b-5d08-4970-8928-c6583ee6c982/scratchpad`). Copy `target/fast/bench` to `$S/bench-after` first. Compare curve.json, panel.json, spells.json with cmp. test-spell stdouts differ only in progress-line order; compare `ts-*/lift.json` (and the damage/healing credit fields) instead.
3. If still moved, bisect: the kind rewrite in pick_best or the tally. Spells table is already identical.
4. Surface a ticket: multi-target heal and revive plans escape `pick_best`'s heal rules (a rule change, needs RULES_EPOCH bump and regen).
5. deslop (base `wayfinder/engine-overhaul-master`), council audit (claude + gemini seats), report `assets/059-...-report.md`, `baseline status` 0 stale, full `cargo test --workspace`, timings close, resolution + Decisions line, commit, push (no force).
