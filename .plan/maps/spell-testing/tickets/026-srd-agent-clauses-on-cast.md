---
id: 026
title: SRD agent clauses on cast
type: grilling
mode: HITL
status: open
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

<Filled in at close: the decision and the reason for it.>
