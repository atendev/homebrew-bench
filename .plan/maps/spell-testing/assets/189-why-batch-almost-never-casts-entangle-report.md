# 189 Why batch almost never casts Entangle: decision report

Auto mode. The main thread probed the engine and wrote the questions; a sonnet grilling subagent (GS) answered them. Rows: [189-restrained-pricing-probe.md](189-restrained-pricing-probe.md).

| # | Question | Options | Choice | Reason |
|---|---|---|---|---|
| Q1 | Fault or honest verdict? | honest; planner fault | fault | lift rises to +0.070 ±0.023 when the planner is pushed to cast |
| Q2 | Should it change? | leave; fix the price; force a cast | fix the price | a forced cast stops measuring the planner |
| Q3 | Price of its Disadvantage | 0.25; 0.5; fitted 0.75 | 0.5 | the price a modifier already gets, from two existing constants |
| Q4 | Price our Advantage against it? | no; every caught target; top-ranked target only | top-ranked only, as damage | see below |
| Q5 | Which conditions? | Restrained; plus Blinded; plus Poisoned and Frightened | Restrained | wider sets were neutral or harmful (Fear, Color Spray) |
| Q6 | Two-round horizon now? | same build; separate ticket | separate | it reprices every condition and moves the control party |
| Q7 | Escapes read the same factor? | one table; keep 0.25 | one table | measured, barely differs |
| Q8 | Speed 0 and Dexterity saves | known bias; price them | known bias | not measured |
| Q9 | Advantage inside a nested threat read | no; yes | no | keeps threat reads cheap and unrecursive |
| Q10 | Build here? | new regen ticket; here | new ticket | this is a grilling ticket |
| Q11 | Black Tentacles may drop about 0.01 | accept with a stop rule; blocker | accept | intervals overlap |
| Q12 | Faerie Fire never casts | separate ticket; fold in; ignore | separate ticket | needs a new modifier arm |

GS accepted every recommendation. On Q4 it first misread `casualty_change` (negative is good), so the main thread corrected the sign and asked again. GS kept the choice. This one rests on the modelling argument, not on the data: pricing the Advantage on every caught target measured slightly higher for Entangle and Web and slightly lower for Black Tentacles (-0.003 against +0.005), with overlapping intervals.

GS also asked for three things: split Restrained out of the shared 0.25 match arm, report Web's casualty change, and check the control rate. All are in the resolution.

Main thread, after the grilling: GS proposed a `RULES_EPOCH` bump and a vintage step. ADR 0036 puts a policy change confined to one feature on that feature's epoch, and policy v19 took no vintage step, so the build ticket adds a `restrained` feature instead.

Not measured: monsters that restrain, in the monster curve. The build ticket checks them.

No engine code changed. The probe patches were reverted.

## Audit

Council in single mode (Claude seat only: Gemini's weekly quota was used up and Copilot had 17 credits). Round 1 DISAPPROVE 7, five problems, all fixed. Round 2 APPROVE 8.

Declined minor problems from round 2:

- The Fire Bolt figures have no source in the diff. They come from the planner's own log: `bench batch --test-spell entangle --fights 100 --fight 0 --row 1 --member pseudodragon:group` prints threat 4.8 and Fire Bolt at score 3.57. The 0.7 is Strength 6 (-2) against save DC 13.
- Web's control rate is 0.549 in the wider rows and 0.557 above. The first uses 200 fights per member and the second 400.
- Pricing the Advantage only on the top-ranked target rests on the modelling argument, not the data. The report says so, and the intervals overlap.
