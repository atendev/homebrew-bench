# Decision report: SRD agent clauses on cast (ticket 026)

Grilling ticket, auto mode. The main thread wrote the questions with recommendations. One sonnet grilling subagent answered them. A three-seat council audited (claude haiku, gemini-4-neon, Copilot default). Decisions only, no engine code. Gates skipped as a wayfinder-master child: commit gate (commit always), CI.

## Code check before grilling (main thread)

Ticket 008 said SRD clause events would change every replay fingerprint. The code shows they do not. `EncounterState::game_hash` (`encounter.rs:466`) strips `log`, `command_history`, `initial_snapshot` and `tamper_hash`. Replay (`live.rs:493`) compares only those hashes. There is one log entry per command (`live.rs:621`). The digest holds no events. Batch reads events only for cast, damage and heal tallies (`batch.rs:1119`). SRD entries load `agent_clauses` into the same `SpellEffect` struct as homebrew (`spell.rs:78`, `:101`, `:151`), and 78 of 94 SRD spells carry 114 clauses.

## Decisions

1. **Does SRD emission change replay fingerprints?** Options: no, so ship it ungated; version gate; settings flag. Choice: no. Rollout is a version bump and a changelog line. Recommended by the main thread, accepted by the grilling subagent.
2. **Emit, and where?** Options: every SRD cast in live and batch, at the homebrew point; live only; no. Choice: every SRD cast, after the spell-cast window and concentration, before `upcast_clause`. A countered cast emits none. Main thread, accepted.
3. **Event kind.** Options: the existing `agent_clause` kind and text; a new `srd_clause` kind. Choice: the existing kind, since ADR 0022 allows no new cast event kinds and ticket 008's public-view rule already hides a monster's clause events. Main thread, accepted.
4. **Agent source.** Options: the log after a cast plus the cast card before a PC cast; the log for homebrew and `effects.json` for SRD; both. Choice: the log and the card. The skill drops the instruction to open `effects.json`. An `unmodeled_cast` stays agent judgment. Main thread, accepted.
5. **Fallback for encounters started on an older engine.** Options: none; a skill line. Choice: none. A clause from a cast made before the upgrade, including one still running under concentration, stays with the agent from the old source. Main thread, accepted, and wording sharpened after the gemini seat's note.
6. **Batch logs.** Options: leave the lines; suppress them in batch; annotate them. Choice: leave them. Homebrew lines already appear in batch logs, and batch numbers ignore them. Main thread, accepted.
7. **Ticketing.** Options: one build ticket covering engine, tests, changelog, skill line and ADR Log bullet; separate engine and skill tickets. Choice: one, so the skill never describes the old engine. ADR 0022's Left open bullet is amended in this ticket. Main thread, accepted.
8. **Grilling subagent extras.** It asked to correct the fingerprint claim in ADR 0022 (done) and to test the private view as well as the public one (added to the build ticket's tests).

## Audit

- Round 1: claude DISAPPROVE 6. Its blocking problem: SRD clauses might not be loaded into the engine struct. Rebutted with `spell.rs` and `cast_card.rs:209`, and the evidence was added to the resolution. gemini APPROVE 8, with two minor problems: the 008 replay test is single-version evidence, and ongoing concentration clauses across an upgrade. Both fixed. gpt APPROVE 9, no problems.
- Round 2: claude APPROVE 9.
- Round 3, the confirming round on the changed hunks: gemini APPROVE 9, gpt APPROVE 9.
- Verdict: COUNCIL APPROVE, round 3, claude 9, gemini 9, gpt 9.
- Declined minor problems: none.

## Surfaced

- *Build SRD agent clauses on cast* (task, blocked by nothing): remove the `is_homebrew()` gate in `cast_spell`; add tests for order, a countered cast, the public and private views, and replay of a state written before the change; bump the engine version and add a changelog line; rewrite `live-mode.md` line 34; update ADR 0022's Log bullet. Skills: `tdd`, `code-review`.
