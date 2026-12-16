---
id: 061
title: Retire the legacy rule branches
type: task
mode: AFK
status: open
blocked_by: [042, 056, 060]
claimed: false
---

## Question

Apply the decision from [Old live saves and the legacy rule flags](056-old-live-saves-and-the-legacy-rule-flags.md) to the nine legacy booleans and their roughly 42 branch sites, and make the twelve save tests survive a version bump.

## Done when

- [ ] The nine booleans are replaced as ticket 056 decided: one ordered level, or a cut-off with the old branches deleted.
- [ ] Equality pass on all three tables. Batch always ran the newest rules, so nothing may move.
- [ ] Committed saves behave as ticket 056 decided: they replay to their recorded hashes, or they are refused with the agreed message. Tests cover both a current and an old save.
- [ ] A test with a pretend 0.2.0 version shows the twelve save tests no longer break on a version bump.
- [ ] `CONTEXT.md` and the ADRs named in ticket 056 match the code.

## Notes

- Skills: `tdd`, `deslop`, `domain-modeling`, `verify-homebrew-bench`.
- Sources: Q7 (third fix), the "latent" tests item of the quality audit, the fragile list of the architecture audit.
- Branch sites at 1177f6e: engine.rs 27, encounter.rs 6, engine/zone.rs 5, tactics.rs 2, live.rs 1, engine/delayed.rs 1. Find them with `grep -n "settings\\."`.
- The twelve tests: `live.rs:3019, 3042, 3056, 3073, 3173, 3179, 3188, 3517, 3707, 3755, 3781` and `engine.rs:8156`. They load saves from `bench-core/tests/data` with `VersionCheck::Require`.
- Run the verification skill's live journey, including a replay.
- Baseline: moves no numbers. No regen.

## Resolution

