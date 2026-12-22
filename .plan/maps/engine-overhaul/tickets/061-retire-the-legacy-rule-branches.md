---
id: 061
title: Retire the legacy rule branches
type: task
mode: AFK
status: closed
blocked_by: [042, 056, 060]
claimed: true
---

## Question

Apply the decision from [Old live saves and the legacy rule flags](056-old-live-saves-and-the-legacy-rule-flags.md) to the nine legacy booleans and their roughly 42 branch sites, and make the twelve save tests survive a version bump.

## Done when

- [x] The nine booleans are replaced as ticket 056 decided: one ordered level, or a cut-off with the old branches deleted.
- [x] Equality pass on all three tables. Batch always ran the newest rules, so nothing may move.
- [x] Committed saves behave as ticket 056 decided: they replay to their recorded hashes, or they are refused with the agreed message. Tests cover both a current and an old save.
- [x] A test with a pretend 0.2.0 version shows the twelve save tests no longer break on a version bump.
- [x] `CONTEXT.md` and the ADRs named in ticket 056 match the code.

## Notes

- Skills: `tdd`, `deslop`, `domain-modeling`, `verify-homebrew-bench`.
- Sources: Q7 (third fix), the "latent" tests item of the quality audit, the fragile list of the architecture audit.
- Branch sites at 1177f6e: engine.rs 27, encounter.rs 6, engine/zone.rs 5, tactics.rs 2, live.rs 1, engine/delayed.rs 1. Find them with `grep -n "settings\\."`.
- The twelve tests: `live.rs:3019, 3042, 3056, 3073, 3173, 3179, 3188, 3517, 3707, 3755, 3781` and `engine.rs:8156`. They load saves from `bench-core/tests/data` with `VersionCheck::Require`.
- Run the verification skill's live journey, including a replay.
- Baseline: moves no numbers. No regen.

## Resolution

**Done. The nine booleans are one ordered `RulesVintage`; no fight outcome moved.** Wire form unchanged (bool keys, byte-identical), non-prefix key sets refused as `state_tampered`. `store::loadable(recorded, running)` replaces `compatible`: a version bump refuses nothing, a newer-engine save gets `engine_version_mismatch` naming both versions. All eight committed saves load, re-serialize identically and replay; a test shows every one stays loadable on a pretend 0.2.0. ADR 0035 (ticket 056 said 0034, which is taken) plus edits to ADRs 0002, 0005, 0007, 0012, 0018, 0019, 0025, 0032, `CONTEXT.md` and `AGENTS.md`. Four committed saves replay-diverge at a pinned command because of rule changes that never got a vintage step (Haste, Sleep expiry, SRD clauses). Audit: claude 9, gemini 8 at round 2 (gpt skipped, low credits). Details in [the report](../assets/061-retire-the-legacy-rule-branches-report.md).

Timing: wall 21m, active 20m, user 0s, wait 20s, blocked 0s | implement 10m, audit 7m (2 rounds), record 2m | tools 113 (14 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 147k | cost $3.72 sonnet-5-5 + $0.01 haiku-5-5
