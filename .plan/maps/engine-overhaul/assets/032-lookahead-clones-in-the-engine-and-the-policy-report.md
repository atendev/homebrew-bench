# 032 Lookahead clones: decision report

Audit: council single-mode (Claude seat), round 1 DISAPPROVE 7, round 2 APPROVE 8.

| Decision | Choice | By |
| --- | --- | --- |
| Opportunity-attack usage check cloned the state to test `spend_usage` | Added pure `can_spend`; `spend_usage` calls it, then mutates. Same errors and messages. | implementer |
| `end_turn_events` clone (`work`) | Kept. Taken only when legendary uses are passed; it is the rollback copy if a legendary use errors. | implementer |
| `legendary_window` clone (`scratch`) | Kept. Taken only with non-empty uses; spends accumulate against the legendary budget, so the dry run needs a mutable copy. | implementer |
| `choose_escape` clone per condition | One lazily made scratch state; remove the condition, call `choose`, reinsert at the same index. | implementer |
| `summon_round_damage` reparse and clone | Per-`Ctx` result cache keyed by summoner, spell, command, count and stat block. A miss still parses and clones once per distinct key, since `choose` takes `&EncounterState` and the preview adds a combatant. | implementer |
| `commanded_damage_of` uncached | Per-`Ctx` cache keyed by summon id. A miss still clones once (it resets `commanded` and the action economy). | implementer |

Evidence: `panel`, `curve` and `--spells` generated at `--fights 1 --threads 4` before and after are byte-identical (`cmp`). 1049 bench-core lib tests pass, with a new `can_spend` test. Timings are in `assets/timings.md`, inside noise.

Declined minor problems: cache key lacks `side_id` (fixed per id within a `Ctx`); the 5-fight pack-call run was timed but not byte-compared (the three-table pass covers the rows).
