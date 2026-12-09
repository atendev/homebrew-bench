---
id: 043
title: Build SRD agent clauses on cast
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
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

SRD casts now log their agent clauses as homebrew casts do. The `is_homebrew()` gate in `commit_cast` (`bench-core/src/engine.rs`) is gone, so each SRD cast logs one `agent_clause` event per clause in `data/spells/effects.json`, after concentration and before `upcast_clause` and the effects. A countered cast logs none. Engine 0.1.62 (after master's 0.1.61 and policy v8). Decisions are in [the decision report](../assets/043-build-srd-agent-clauses-on-cast-report.md). Council: APPROVE in round 3 (claude 9, gemini 10, gpt 9), one minor problem declined.

- **Tests.** Clause order before `upcast_clause`; a countered cast emits none; the public view hides a monster's SRD clauses and shows a PC's while the private log shows both; a state saved by engine 0.1.60 (`bench-core/tests/data/pre-srd-clauses.json`) replays and only gains clause lines. Shield and the unmodeled-cast tests were flipped to the new behaviour. 770 workspace tests pass.
- **Docs.** `live-mode.md` line 34 is one rule: the agent reads clauses from the log after a cast and from the cast card before a PC's cast. ADR 0022's Log bullet covers SRD and homebrew casts; the "not yet built" bullet is gone. CHANGELOG line added.
- **Baselines.** Curve, spell panel and spell lift regenerated at 0.1.62; only `engine_version` moved against master.
- **Not changed.** `pre_cast::lasts` stays homebrew-only for clauses (ADR 0024).

Timing: wall 3h53m, active 1h12m, user 0s, wait 37s, blocked 0s | setup 38s, implement 54m, audit 17m (2 rounds) | tools 141 (6 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 155k | cost $3.61 sonnet-5-5 + $0.02 haiku-5-5
