# 201 report: upcast rows for summon entries that scale only through `cast_level` formulas

The user turned auto mode on when asked the first question, so a grilling subagent (`opus`) answered in the user's place.

## Decisions

| Question | Options | Choice | Who |
|---|---|---|---|
| Do these entries get upcast rows? | Homebrew and SRD; homebrew only; no, keep the stated limit | Homebrew and SRD | auto mode |
| How is the growth found? | A `calc` formula names `cast_level`; compare the template at two slot levels; a field the author sets | The formula names it | auto mode |
| The same test sits in `engine/pre_cast.rs` | Share one helper; leave it | Share one helper. The subagent found this one. | auto mode |
| Formulas plus an `upcast_clause` | Keep today's rule; measure and ignore the clause | Keep today's rule | auto mode |
| How is the work split? | One build ticket with the regen; a code ticket and a regen ticket | One ticket | auto mode |

## Facts read from the code and data

Read, not run: no build and no fights in this ticket.

- `has_upcast_rule` is called only by `plan_rows`. `plan_rows` also lists the rows the table must hold (`row_fingerprint.rs`, `bench-core/tests/calibration.rs`).
- Giant Insect and Summon Dragon name `cast_level` in four formulas each. Animate Objects names it in none and has an `upcast_clause`, so it does not change.
- Headline win lifts today: Giant Insect +0.031, Summon Dragon +0.005.
- Measured SRD peers at each upcast level today: 8 for level 4 spells, 6 for level 5. The new rows can add one to each, which can shift later homebrew placements a little.
- The loader refuses a summon inside a `delayed` effect or a `zone` (ADR 0026).

## Audit

Council: APPROVE, round 1. Claude (`claude-opus-5-6`) 9, no problems, none declined. Skipped for quota: Gemini (5-hour window 1% left) and GPT (17 Copilot credits left).
