---
id: 060
title: Encounter settings replace the start flags
type: task
mode: AFK
status: open
blocked_by: [051, 053, 054]
claimed: false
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

