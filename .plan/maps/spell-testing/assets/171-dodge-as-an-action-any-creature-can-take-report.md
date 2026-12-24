# Decision report: Dodge as an action any creature can take

Auto mode. The main thread asked, a `sonnet` grilling subagent answered in three rounds. "Amended" means the subagent changed the recommendation.

| # | Question | Options | Choice | Maker |
| --- | --- | --- | --- | --- |
| 1 | An uncommanded summon's Dodge | the forced Dodge's benefit; nothing | the benefit | recommended, accepted |
| 2 | Who may Dodge in live | any creature; summons only | any creature | recommended, accepted |
| 3 | Batch policy | never; fallback with no plan; scored plan | never, a known bias | recommended, accepted |
| 4 | Live command | widen `action <actor> dodge`; new `bench dodge` | widen | recommended, accepted; skill text covers discovery |
| 5 | Haste's `only` list | add a `dodge` use; leave | leave, as SRD Haste doesn't allow it | recommended, accepted |
| 6 | Dodge as a Bonus Action | ability effect; not now | not now, no user of it | recommended, accepted |
| 7 | Value of `command` | charge the Dodge's soak; keep 0 | keep 0, worded "unvalued" | recommended, accepted |
| 8 | Versioning | vintage step and `summons` epoch; `RULES_EPOCH` | vintage step `Dodge`, `summons` 0 to 1 | recommended, amended: old `dodge --extra` also kept below the step |
| 9 | Commanded summons, Speed 0 | allow; refuse | allow both | recommended, amended: log says no effect at Speed 0 |
| 10 | Nobody commands or Dodges in live | engine Dodges; agent types it | agent types it | recommended, accepted |
| 11 | A stat block's own `dodge` id | stat block wins; built-in wins | stat block, except for an uncommanded summon | recommended, accepted with a test for each |
| 12 | Wording for the two kinds | tell apart with a new field; one wording | one wording | recommended, accepted |
| 13 | Records | new ADR; amend | glossary term now, amend 0026, 0012 and 0035 in the build | recommended, accepted |
| 14 | Build order | before or after "SRD summon entries" | before | recommended, accepted |
| 15 | Batch moves Paralyzed and Unconscious creatures | fix here; own ticket | own ticket, after the build | recommended, accepted |
| 16 | `dodge --extra` for an uncommanded summon | refuse always; same path as `disengage --extra` | same path | subagent proposed refusing; main thread countered that Haste can target a summon; accepted |

**Facts that differ from the ticket.** It expected moved summon rows and a `RULES_EPOCH` bump. No committed spell has a `summon` effect, and ADR 0036 has since given summons their own epoch, so nothing goes stale.

**Measurement.** `171-count-no-plan-turns.py` at engine 0.1.100, seed 7: 163 fixtures, 489 fights, 2,844 Action decisions, 31 with no plan. 20 creatures couldn't act; the other 11 turns were `vampire-mist`, which may take no actions. 178 fixtures need an `--assume` and were not measured.

## Audit

Council in single mode (`claude` haiku seat only: Gemini's weekly quota was used up and Copilot had 17 credits). Round 1: DISAPPROVE, 7. Round 2: APPROVE, 8.

- Fixed in round 1: the measurement covered half the fixtures without saying so. The full run found the mist form turns. The report was missing, and the Stunned claim had no source.
- Declined, minor: the batch claim rests on 163 of 341 fixtures (the Resolution says so); the "no-action effect" refusal doesn't cover the mist form (it means the engine's no-action modifier of ADR 0034, and Known limit covers the trait); the `walk_speed` claim had no evidence in the diff (read at `bench-core/src/engine/rolls.rs:405`).

## Skipped gates

The commit question and CI: the wayfinder master commits by default, merges and runs CI. The user was not interviewed (auto mode). No engine code changed, so no tests were run.
