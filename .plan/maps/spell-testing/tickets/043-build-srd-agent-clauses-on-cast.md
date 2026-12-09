---
id: 043
title: Build SRD agent clauses on cast
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build the SRD clause events decided in [SRD agent clauses on cast](026-srd-agent-clauses-on-cast.md): each cast of an SRD spell logs its agent clauses as a homebrew cast does.

## Notes

- Skills: `tdd`, `code-review`.
- **Change.** Remove the `is_homebrew()` gate in `cast_spell`. Each SRD cast logs one `agent_clause` event per clause in `data/spells/effects.json`, after the spell-cast window and concentration and before `upcast_clause` and the effects. A countered cast logs none. Kind and text stay the same (`<actor> <spell>, agent clause: <text>`). Loading needs no change.
- **No gate.** Replay compares each command's `state_hash` and the final `game_hash`, which drops the log, so no replay hash changes. No setting and no version gate. Batch reads events only to count casts, damage and healing, so no batch number moves.
- **Tests.** An SRD cast emits its clauses in order before `upcast_clause`; a countered SRD cast emits none; the public view hides a monster's SRD clauses and shows a PC's while the private log shows both; replay of a state written before the change still matches.
- **Docs.** Rewrite `live-mode.md` line 34 to one rule in the same commit: after any cast the agent reads clauses from the log, before a PC's cast from the cast card, and no longer opens `effects.json`. Update ADR 0022's Log bullet. Add a CHANGELOG line and bump the engine version.
- Decision report: [../assets/026-srd-agent-clauses-on-cast-report.md](../assets/026-srd-agent-clauses-on-cast-report.md).

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/srd-agent-clauses-cast-auto`, the `wip:` commit just before this one.

**Done:** gate removed in `commit_cast`; engine and live tests (red first); fixture `bench-core/tests/data/pre-srd-clauses.json` (saved by 0.1.60 before the edit); Shield and pre-delayed tests updated; `live-mode.md`, ADR 0022, CHANGELOG, version 0.1.61. All tests passed before the bump; after it only two CLI stale-baseline tests failed. Curve and spell panel regenerated: only `engine_version` changed.

**Left, in order:**
1. `nice -n 19 cargo build --release -p bench`, then `nice -n 19 ./target/release/bench baseline generate --spells --threads 4` (run in background; slow). Confirm only the version moved.
2. `nice -n 19 cargo test` (whole workspace).
3. Council round 2 (all three seats).
4. Report at `.plan/maps/spell-testing/assets/043-build-srd-agent-clauses-on-cast-report.md`, Resolution, close, timing close, commit, push. Delete this section.

**Council, last round 1:** claude APPROVE 8, gemini APPROVE 8, gpt DISAPPROVE 7.
- Blocking (gpt; minor from claude, gemini): fixture untracked. Fixed, committed.
- Minor (gemini): CLI tests and baseline diff unverified. Open until steps 1 and 2.
- Minor (claude): pre-delayed refold test now filters `, agent clause: ` lines. Decline: those fixtures hold only SRD spells.

**Noted:** `pre_cast::lasts` stays homebrew-only for clauses (ADR 0024).

**Read first:** this ticket, `git show` of the wip commit.
