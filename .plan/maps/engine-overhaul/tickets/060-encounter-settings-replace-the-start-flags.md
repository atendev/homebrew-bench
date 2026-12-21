---
id: 060
title: Encounter settings replace the start flags
type: task
mode: AFK
status: closed
blocked_by: [051, 053, 054]
---

## Question

`StartSpec` carries eleven separate flags, batch writes nine `true`s by hand, and the CLI builds the same list again. Pass one `EncounterSettings` value instead, with one constructor for "the current rules".

## Done when

- [ ] `StartSpec` has `settings: EncounterSettings`. `EncounterSettings::current()` exists, and batch and the CLI use it.
- [ ] Adding a rule flag now touches one constructor. The diff shows the three hand-written lists are gone.
- [ ] Equality pass on all three tables.
- [ ] The committed-save replay tests pass: an old save still gets the settings it was saved with.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: Q7 (second fix).
- Files at 1177f6e: `live.rs:236-270` (`StartSpec`'s 11 flags), `batch.rs:850-858` (nine hand-written `true`s), `encounter.rs:276-330` (`EncounterSettings`), `bench/src/main.rs:677-685`.
- No behavior change. The branches themselves are ticket 061.
- Baseline: moves no numbers. No regen.

## Resolution

`StartSpec` now carries `settings: EncounterSettings`. `EncounterSettings::current()` is the one list of the current rules (every flag on); `default()` stays the legacy set that old saves refold under. Batch (`batch/fight.rs`), the CLI (`encounter_cmd.rs`) and the tests override only what differs, with `..EncounterSettings::current()`. The three hand-written lists are gone (16 files, +68 -161). Equality pass: curve, spell-panel and spell-lift byte-identical before and after at `--fights 1 --threads 4`. Full `cargo test` green, replay tests included. No engine file touched, no regen. Report: `assets/060-encounter-settings-replace-the-start-flags-report.md`.

Timing: wall 17m, active 17m, user 0s, wait 0s, blocked 0s | setup 16m, audit 31s (1 round) | tools 30 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 95k | cost $0.97 sonnet-5-5
