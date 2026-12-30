# 252 Why Faerie Fire is cast often and lifts nothing: decision report

The user was asked two questions in the thread and answered both with "resolve this with the runner's Auto mode". The main thread probed the engine and wrote the questions; an opus grilling subagent (GS) answered them. Rows: [252-why-faerie-fire-lifts-nothing-probe.md](252-why-faerie-fire-lifts-nothing-probe.md). Patch: [252-faerie-fire-price-probe.patch](252-faerie-fire-price-probe.patch).

| # | Question | Options | Choice | Reason |
|---|---|---|---|---|
| Q1 | True worth, planner fault or missed value? | weak spell; planner fault; measure | mostly a weak spell, partly planner fault | the Action cost takes about 0.045 off the lift and overcasting about 0.012; the free copy at +0.0575 shows the measure sees the effect |
| Q2 | Change the planner? | leave; fix | fix | the price ignores hit chance, and homebrew spells use it too |
| Q3 | Which fix? | real gain; leave the caster out; both; fitted flat price | both | both are right on principle; neither needs a fitted number |
| Q4 | Scope | Faerie Fire's modifier; also Restrained and Blinded | the modifier only | the real gain dropped Web outside its interval |
| Q5 | Leave the caster out only for Action casts? | yes; always | yes | a Bonus Action caster still attacks |
| Q6 | Nothing on a target that already grants Advantage? | accept; keep the double count | accept | removes a known bias |
| Q7 | More fights per stored row? | no; yes | no | intervals are already shown; needs a full regen |
| Q8 | Epoch | new feature; `RULES_EPOCH` | new feature at epoch 1 | only Faerie Fire's row uses this modifier |
| Q9 | Build here? | new ticket; here | new ticket | this is a grilling ticket |

GS changed four of the main thread's recommendations: Q1 from "mostly weak" to "about equally" (the audit reversed this one), Q3's reason from "measured best" to principle, Q6's method (add a source before the roll resolves, unlike the probe), and Q8's detection rule and stop conditions.

No engine code changed. The probe patch was reverted.

Not measured: higher party levels, invisible opponents, Blindness/Deafness under either correction, both corrections together on Restrained and Blinded, and the Bonus Action copy under the new price.

## Audit

Council in single mode, Claude seat only (Gemini 5-hour quota at 7%, Copilot 17 credits). Round 1: APPROVE 8, no blocking problem. Its three minor problems were fixed: the "about equal" size claim, the caster exclusion for effects that land on an attack hit, and a weak acceptance check. None declined.
