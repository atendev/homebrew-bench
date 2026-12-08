---
id: 040
title: Live pre-cast at start
type: task
mode: AFK
status: open
blocked_by: [039]
claimed: true
---

## Question

Build the live pre-cast decided in [Casts before an encounter](024-casts-before-an-encounter.md): a pre-cast at `bench start` for `long` spells. Blocked by Batch pre-cast for long spells. Until this ships, the `bench start` refusal of `long` casts stays.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Matches the batch pre-cast in [Batch pre-cast for long spells](039-batch-pre-cast-for-long-spells.md): the spell finishes just before initiative and its lasting effects start at round 1.
- Settle two things the source ticket deferred: the monster declaration format, and how PC targets are picked.
- The live build amends ADR 0022.
- Decision report of the source ticket: [../assets/024-casts-before-an-encounter-report.md](../assets/024-casts-before-an-encounter-report.md).

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/live-pre-cast-start-auto-mode-1`, code in f27e7cc (base 2e2b262). Audit rounds used: 1.

**Done.** Build, ADR 0022/0024, CONTEXT, CHANGELOG, engine 0.1.58. Full `cargo test` passes (646 lib). Curve and spell table regenerate identical apart from the version. CLI tried, incl. ask dice, replay, undo, enemy-target refusal. Added (8): a PC with no spell slots can't pre-cast a leveled spell.

**Round 1.** gpt APPROVE 9, no problems. gemini: no reply in 25+ min, cancelled. claude (haiku) DISAPPROVE 7:
- C1 blocking, "no evidence effects are up at round 1". Rebut: test `a_declared_pre_cast_is_up_at_round_one_on_the_named_allies_and_replays` (`pre_cast.rs:303-315`) asserts bearers, concentration, round 1, slot, replay.
- C2 minor, "batch parity asserted". Rebut: live and batch share `carried`, `engine::pre_cast_spell` and `open_first_turn` (`pre_cast.rs:91`, `batch.rs:837-846`).
- C3 minor, "monster without slots casts free". Decline: `spend_slot` charges no slotless monster in a fight either.

**Decisions (for the report).** (1) Monster declaration = the same flag as PCs, no stat block field: time to prepare is an encounter fact, and batch and stat block fingerprints stay put. (2) PC targets are named by the user, as for `bench action`; no policy ranking. Self-only entries take none. Targets must be on the caster's side, no repeats, within the cap. (3) Only `long` spells. (4) `@slot` above a homebrew level needs `scaling` or `upcast_clause`. (5) A second concentration pre-cast by one caster is refused. (6) Nothing-lasting pre-cast warns, not refused. (7) A stat block action casting a homebrew `long` spell is still refused; message points to `--pre-cast`.

**Left, in order.**
1. Council round 2 (new council): claude re-checks with the rebuttals; gemini sees the full diff `git diff 2e2b262 f27e7cc` (exclude data, Cargo.lock, .plan).
2. Report at `../assets/040-live-pre-cast-at-start-report.md`, resolution, timing close, commit, push, DONE. Note in the report: no-cap non-area entries take any number of named allies live, one in batch. Skill docs are ticket 041.

**Read first.** `pre_cast.rs` lines 83-140; ADR 0022 "Cast before an encounter".
