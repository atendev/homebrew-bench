---
id: 107
title: "Give the replay-divergent committed saves their own vintage step, or accept and document them"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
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

<Filled in at close: the decision and the reason for it.>
