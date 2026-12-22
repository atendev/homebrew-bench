# Decision report: Retire the legacy rule branches (ticket 061)

Applies the decision of ticket 056 (option 1, rules vintage). Branch `t3/retire-legacy-rule-branches-1`, base `wayfinder/engine-overhaul-master`.

## Decisions

1. **One ordered enum.** Question: how to hold nine booleans. Options: enum with `>=` comparisons, or keep booleans. Choice: `RulesVintage` (`Original` to `DelayedEffects`, `CURRENT`, `before()`, `gate(bool)`), all production sites read `settings.rules_vintage >= RulesVintage::X`. Made by: ticket 056 decision, implementer. Audit: approved.
2. **Wire form unchanged.** `SettingsWire` keeps the nine bool keys, true up to the vintage and left out above it, so saves serialize byte for byte (hashes stay valid). A non-prefix key set is refused as `state_tampered`. Made by: ticket 056, implementer.
3. **Version rule.** `store::loadable(recorded, running)` replaces `compatible`: a save loads unless its engine is newer (semver); under two version parts it needs an exact match. A newer-engine save gets `engine_version_mismatch` naming both versions. Made by: ticket 056.
4. **ADR number 0035, not 0034.** Ticket 056 named 0034, which is taken by no-action-modifier. Implementer chose 0035. Also edited ADRs 0002, 0005, 0007, 0012, 0018, 0019, 0025, 0032, `CONTEXT.md` (Rules vintage term) and `AGENTS.md`.
5. **Test sites.** "Off" in a test now means `.before()`, the step before the rule, which also switches off later steps; variable sites use `.gate(b)`. The repeat-saves-off test collects lines from two end-turns because of that. The impossible-chain test `end_of_turn_repeat_saves_without_repeat_saves_roll_at_dc_10` was removed (no engine wrote that key set; the loader refuses it). Ticket 106 covers the remaining repeat/summon touches.
6. **Committed saves.** All eight committed saves load, re-serialize identically and replay; four diverge at a pinned command (0.1.5 at 2, 0.1.6 at 4, 0.1.45 at 1, pre-srd-clauses at 5). Those divergences come from rule changes that never got a vintage step (Haste cast, Sleep expiry, SRD clause text), not from the vintage. Implementer pinned them and the master already knows the follow-up ticket.
7. **Pretend 0.2.0.** `loadable` unit tests include 0.1.4 on 0.2.0, and a test checks that every committed save is loadable on "0.2.0" (added in round 1).

## Equality
No fight outcome moved: `cargo test --workspace` green (1146 lib tests), `baseline check --spells` ok, `baseline verify --sample 6` verified 18 rows, no data edits, live journey with undo and replay matched. No RULES_EPOCH change, no regen.

## Audit
Two seats (claude, gemini; gpt skipped: Copilot credits 17 <= 20).
- Round 1: claude seat first run failed (haiku could not read the patch), retried on sonnet with the patch split: APPROVE 8, four minors. gemini: DISAPPROVE 7. Blocking: stale boolean wording in ADRs 0005/0018/0019/0025/0032 (fixed); `state_tampered` untested through `store::load` (fixed with a new test).
- Minors fixed: ADR 0005 wording, a 0.2.0 test over all committed saves, one-part versions in `loadable` tests.
- Minor declined: "equality pass is only a sample". Reason: a mechanical flag-to-comparison swap, full test suite green, a full regen is out of scope and forbidden.
- Round 2: claude APPROVE 9 (no problems); gemini APPROVE 8, two minors: one fixed (a `loadable` test case that did not exercise the one-part guard), one declined (the tamper test does not check the message; the serde refusal is covered in `settings.rs`).
