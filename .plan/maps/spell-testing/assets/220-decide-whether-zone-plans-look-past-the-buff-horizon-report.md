# 220 decision report: zone plans and the buff horizon

Evidence: [220-zone-horizon-research.md](220-zone-horizon-research.md). Documents only. No code, data or baseline changed.

## Decisions

The main thread wrote each question with options and a recommendation. The grilling subagent (sonnet) chose.

| Question | Options | Choice | Who |
|---|---|---|---|
| Count zone turns past 2? | keep 2; 3 for all zones; only zones with named turns | Keep 2 | grilling subagent, as recommended |
| The estimate that counts breath as zero | fix the read; rewrite 63 fixture actions; leave it | Fix the read, in a build ticket | grilling subagent, as recommended |
| Cover `events_from` in `hold.rs` too? | yes, one helper; no | Yes, with its own test | grilling subagent, as recommended |
| Foes that switch to the caster | known bias; grilling ticket; fold in | Known bias in ADR 0012, and report its size after the fix | grilling subagent, with the count added |
| Gate for the fix | the rule is right; win rates improve | The rule is right. A win rate drop whose interval excludes 0 gets one explanation attempt, then a stop | grilling subagent, tightened |
| Storm of Vengeance row and note | leave both; edit note; force a cast | Leave both, put the numbers in ADR 0028 | grilling subagent, as recommended |
| When to look again | with all plan kinds together; ticket now | With all plan kinds together | grilling subagent, as recommended |
| Staleness of the fix | separate regen ticket; same ticket | Separate, with the full regen named for the user | grilling subagent, as recommended |
| A spent breath that may recharge | known bias; weight by the chance | Known bias, pinned by a test | grilling subagent, as recommended |
| Trust stored control rows in the lift tool? | yes; force live controls | Force live controls. The first fixed-estimate run compared against stored controls and was thrown away | main thread |

## Audit

council-audit, auto (two-seat; gpt skipped: Copilot credits 17 <= 20).

- Round 1: claude DISAPPROVE 6, gemini APPROVE 8. All six problems fixed.
- Round 2: claude DISAPPROVE 6, gemini APPROVE 8. The claude problem was rebutted: it said the breath-counted means were missing from the research file, and they are in its table.
- Round 3: claude APPROVE 8. Nothing had changed since gemini's round 2. Result: APPROVE.

Declined, both minor and from one seat:

- gemini round 2: the research file's answer 4 does not label its means as the shipped estimate. The table labels all four.
- claude round 3: the 27-row mean gain has no interval of its own, so "close to neutral" is a judgement. The rows share party members and panels, so a pooled interval would need the per-fight pairs, which were not kept.

## Temporary changes, all reverted

A horizon override and trace in `tactics/zone.rs`, `tactics.rs`, `engine/zone.rs` and `tactics/threat.rs`, a breath switch in `concentration_keep`, and a raised `RULES_EPOCH`. All numbers come from builds with these in place. One unmodified run wrote its report to `~/.bench/reports/storm-of-vengeance-lift/`, outside the repo, before the runs were pointed at a scratch home.

## Skipped gates

Requirement and implementation confirmations, the commit question (child of wayfinder-master), deslop and unslop (documents only), CI, map edits and ticket creation (the master's).
