---
id: 061
title: Retire the legacy rule branches
type: task
mode: AFK
status: open
blocked_by: [042, 056, 060]
claimed: true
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


## Handoff

Branch `t3/retire-legacy-rule-branches`, base `wayfinder/engine-overhaul-master`. Tag `wfm-engine-overhaul-061-1797930422` (keep using it). Audit round count so far: 0.

Done (committed as `wip:` 794207ea plus this handoff):
- `bench-core/src/rules_vintage.rs`: `RulesVintage` enum (Original..DelayedEffects, `CURRENT`, `before()`, `gate(bool)`), `SettingsWire` (bool keys, byte-identical on disk), `TryFrom` refuses non-prefix key sets (load maps it to `state_tampered`). `EncounterSettings` is now `{pc_dice, lighting, rules_vintage}` with `try_from/into` serde and `schemars(with)`.
- All production read sites use `settings.rules_vintage >= RulesVintage::X`. Test sites moved (`.before()` for off, `.gate(b)` for variables). Removed the impossible-chain test `end_of_turn_repeat_saves_without_repeat_saves_roll_at_dc_10`.
- `store::loadable(recorded, running)` replaces `compatible`; unit tests with the 9 pairs from ticket 056.
- New tests in `live/tests/saved_states.rs` (all committed saves load, re-serialize, replay to a pinned first divergence; old and current save take a step; newer-engine save refused) and `live/tests/settings.rs` (vintage wire round trip, non-prefix refused).
- Docs: new ADR **0035** (ticket 056 said 0034, but 0034 is taken by no-action-modifier), ADRs 0002, 0005, 0007, 0012, 0018, 0019, 0025, 0032, CONTEXT.md (Rules vintage term and reworded terms), AGENTS.md bullet.
- Verified: `cargo test --workspace` green (1146 lib tests); fast build; `baseline check --spells` ok; `baseline verify --sample 6` verified 18 rows, no data edits; live journey with undo and replay matched.

Left, in order:
1. Run `deslop` (base `wayfinder/engine-overhaul-master`). Do not run `cargo fmt` on whole files (unrelated drift).
2. Council audit (`council-audit`, two seats), judge against the Done-when list. Up to five rounds.
3. Decision report `.plan/maps/engine-overhaul/assets/061-retire-the-legacy-rule-branches-report.md` (no unslop). Note: ADR 0035 not 0034; replay first-divergence pins (0.1.5 at 2, 0.1.6 at 4, 0.1.45 at 1, pre-srd-clauses at 5) come from rule changes with no vintage step (Haste, Sleep expiry, SRD clause text); the "off" tests now also switch off later steps (chain), so the repeat-saves-off test collects lines from two end-turns.
4. Timing close (`wf-time.py close --slug engine-overhaul --ticket 061 ...`), append to `assets/timings.md` under own `###` heading, delete this Handoff section, write the Resolution and Decisions line (return it; leave map.md alone), commit, push without force, report DONE.
5. Surfaced candidates: replay divergences on committed saves from steps never given a vintage (Haste, Sleep, SRD clauses); ticket 106 already covers the remaining repeat/summon touches.

Read first: `bench-core/src/rules_vintage.rs`, `bench-core/src/live/tests/saved_states.rs`, `git diff wayfinder/engine-overhaul-master --stat`.
