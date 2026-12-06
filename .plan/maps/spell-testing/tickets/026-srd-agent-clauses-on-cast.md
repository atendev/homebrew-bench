---
id: 026
title: SRD agent clauses on cast
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

Live mode logs a homebrew entry's agent clauses on cast but not an SRD spell's, which the agent reads from `effects.json`. Should live mode emit SRD clauses too, given that it changes every replay fingerprint?

Decide:

- Whether SRD clauses are emitted, and in which events
- How the replay fingerprint change is handled: version gate, setting, or accepted break
- Whether the agent still reads `effects.json` directly, or only the log

## Notes

- Grill with `grilling` and `domain-modeling`. Read `CONTEXT.md` and the ADRs named below first.
- Source: [Live spell casting prompts](003-live-spell-casting-prompts.md) and [Live cast log for homebrew clauses](008-live-cast-log-for-homebrew-clauses.md) (engine 0.1.39).
- [ADR 0022](../../../../docs/adr/0022-live-spell-casts-reuse-bench-action.md), [ADR 0005](../../../../docs/adr/0005-closed-effect-vocabulary-with-agent-clauses.md).
- The map names this and counter pricing as the likeliest next tickets.
- This ticket decides only. If the answer needs engine or skill changes, surface build tickets for them; write no engine code here.

## Resolution

SRD casts emit their agent clauses as homebrew casts do. Nothing gates it, because the change touches no replay hash. Resolved in auto mode: the main thread asked the questions and a grilling subagent answered them. Decisions are in [the decision report](../assets/026-srd-agent-clauses-on-cast-report.md). Council: APPROVE in round 3 (claude 9, gemini 9, gpt 9), no minor problems declined.

- **The fingerprint premise is false.** Ticket 008 assumed SRD clause events would change every replay fingerprint. They don't. Replay (ADR 0007) compares each command's `state_hash` and the final `game_hash`. `EncounterState::game_hash` (`bench-core/src/encounter.rs:466`) drops `log`, `command_history`, `initial_snapshot` and `tamper_hash` before it hashes, and `digest.rs` holds no events. The log has one entry per command (`live.rs:621`), so extra lines in an entry shift no index. Ticket 008's test shows replay still matches with homebrew clause events in the log. That test runs on a single engine version, so the code above is the evidence across versions, and the build ticket's test replays a state written before the change. Batch reads events only to count casts, damage and healing (`batch.rs:1119`), so no batch number moves. Rollout is an engine version bump and a changelog line. There is no version gate, no setting and no break. Replay already warns when the recorded and running engine versions differ, and any release marks the baselines stale, with or without this change.
- **Emission.** Each cast of an SRD spell logs one `agent_clause` event per clause in `data/spells/effects.json`, at the point homebrew clauses go: after the spell-cast window and concentration, before `upcast_clause` and the effects. A countered cast logs none. The kind and text stay the same (`<actor> <spell>, agent clause: <text>`), since ADR 0022 allows no new cast event kinds. Live and batch both emit, because they share `cast_spell`. Batch `--fight` logs show the lines, as they already do for homebrew, and batch still leaves them out of its numbers. The public view hides a monster's clause events and shows a PC's. That is ticket 008's rule, and it already covers every `agent_clause` event. The private log shows them all, and for a monster cast that log is the agent's only source.
- **Agent source.** After any cast, the agent reads clauses from the log. Before a PC's cast, it reads them from the cast card. The live-mode skill stops telling the agent to open `effects.json` for SRD clauses. An `unmodeled_cast` stays agent judgment from the spell's text. The skill gets no fallback for encounters started on an older engine: casts made after the upgrade emit clauses. A clause from a cast made before it, including one that runs on across turns under concentration, stays with the agent, which took it from `effects.json` or the cast card at the time, as the skill said then.
- **ADR 0022.** Its Left open bullet now records this decision and drops the fingerprint claim. The build ticket rewrites its Log bullet once the engine ships.

Surfaced one build ticket, *Build SRD agent clauses on cast* (task, blocked by nothing). It removes the `is_homebrew()` gate in `cast_spell`. Loading needs no change: the embedded `effects.json` parses into the same `SpellEffect` struct as a homebrew file (`bench-core/src/spell.rs:78`, `:101`, `:151`), and the cast card already prints SRD clauses from that field (`cast_card.rs:209`). The ticket adds these tests: an SRD cast emits its clauses in order before `upcast_clause`, a countered SRD cast emits none, the public view hides a monster's SRD clauses and shows a PC's while the private log shows both, and replay of a state written before the change still matches. It also bumps the engine version, adds a changelog line, rewrites `live-mode.md` line 34 to one rule in the same commit, and updates ADR 0022's Log bullet. Skills: `tdd`, `code-review`.

Timing: wall 6m, active 5m, user 0s, wait 1m, blocked 0s | grill 2m, audit 3m (3 rounds) | tools 60 (10 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 132k | cost $2.27 opus-5-5 + $0.01 haiku-5-5 + $0.06 sonnet-5-5
