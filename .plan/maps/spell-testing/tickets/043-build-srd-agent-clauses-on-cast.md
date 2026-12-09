---
id: 043
title: Build SRD agent clauses on cast
type: task
mode: AFK
status: open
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

<Filled in at close: the decision and the reason for it.>

Last child thread: thread:delegated-task:command%3Amcp%3Aab711181-9dce-49e4-8172-2ca3c75cf330%3Adelegate-task%3A585cebff-790c-48d2-97d9-7735febf1e1a | branch t3/srd-agent-clauses-cast-auto @381827b
