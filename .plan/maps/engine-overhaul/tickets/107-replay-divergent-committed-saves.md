---
id: 107
title: "Give the replay-divergent committed saves their own vintage step, or accept and document them"
type: task
mode: AFK
status: closed
blocked_by: []
claimed: true
---

## Question

Ticket 061 found four committed saves that diverge on replay because rule changes never got a vintage step: 0.1.5 at command 2 and 0.1.6 at command 4 (Haste), 0.1.45 at command 1 (Sleep expiry), and `pre-srd-clauses` at command 5 (SRD clause text). 061 pinned the divergence in tests. Decide per save: add a `RulesVintage` step for the rule change (the wire form must stay byte-identical for current saves), or accept the divergence and document it in the ADR and the tests.

## Done when

- [ ] Each of the four saves either replays to its recorded hash or has a documented, tested refusal or divergence.
- [ ] ADR 0035 and `CONTEXT.md` match.
- [ ] Equality pass on all three tables and a canary sample pass.
- [ ] Tests pass.

## Notes

Skills: tdd, deslop, domain-modeling, verify-homebrew-bench. Source: [061 report](../assets/061-retire-the-legacy-rule-branches-report.md). Baseline moves no numbers, no regen. If a vintage step would change what current-version saves compute, stop and make the report say it needs a decision.

## Resolution

Accepted all four divergences, no vintage step. A step would become `CURRENT`, and saves written at the current vintage already hold the new Haste, Sleep expiry and SRD clause rules, so it would make them replay under old behaviour and need new legacy branches (these rules never had a flag). That changes what current saves compute, which the Notes forbid. Documented in ADR 0035 ("Accepted divergences"), `CONTEXT.md` and the `saved_states.rs` comment; the tests already pin each command. Equality pass (status current, `check --spells` ok) and `verify --sample 15` (45 rows) clean. Report: [107 report](../assets/107-replay-divergent-committed-saves-report.md).

Timing: wall 10m, active 8m, user 0s, wait 1m, blocked 0s | implement 6m, audit 3m (2 rounds) | tools 26 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 89k | cost $0.69 sonnet-5-5 + $0.01 haiku-5-5
