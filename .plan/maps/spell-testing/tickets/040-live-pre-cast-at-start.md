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

Branch `t3/live-pre-cast-start-auto-mode`, code in 8970a9d. Audit rounds used: 0 (no council yet, no open problems).

**Done.** `bench start --pre-cast caster:spell[@slot][:t1,t2]`, repeatable. Logic in `bench-core/src/pre_cast.rs` (`Declaration`, `at_start`, `declared`), run inside the `RollInitiative` step so `--pc-dice ask` prompts and replay work. All 11 `pre_cast` lib tests pass; `bench` builds.

**Decisions (for the report).** (1) Monster declaration = the same flag as PCs, no stat block field: time to prepare is an encounter fact, and batch and stat block fingerprints stay put. (2) PC targets are named by the user, as for `bench action`; no policy ranking. Self-only entries take none. Targets must be on the caster's side, no repeats, within the cap. (3) Only `long` spells. (4) `@slot` above a homebrew level needs `scaling` or `upcast_clause`. (5) A second concentration pre-cast by one caster is refused. (6) Nothing-lasting pre-cast warns, not refused. (7) A stat block action casting a homebrew `long` spell is still refused; message points to `--pre-cast`.

**Left, in order.**
1. Full `nice -n 19 cargo test`.
2. Amend ADR 0022 (lines 19 and 25), note live in ADR 0024, `CONTEXT.md` Pre-cast term, CHANGELOG, bump engine 0.1.57 to 0.1.58 (see how baselines carry `engine_version`). Skill docs belong to ticket 041.
3. Try the CLI once.
4. Council audit (rounds 1 to 5), report at `../assets/040-live-pre-cast-at-start-report.md`, resolution, timing close, commit, push, DONE.

**Read first.** `pre_cast.rs` lines 1-170; `git show --stat 8970a9d`.
