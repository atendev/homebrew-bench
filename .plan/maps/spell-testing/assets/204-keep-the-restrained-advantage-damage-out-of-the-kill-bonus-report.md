# 204 Keep the Restrained Advantage damage out of the kill bonus: decision report

Resolved in auto mode. Nothing is built. A sonnet grilling subagent answered for the user; the main thread wrote the questions and ran the probes.

## What the code does today

- The kill bonus lives only in `strike_plan`, for the first target and for each extra target: when the plan's expected damage reaches the target's Hit Points, survival gains one round of the target's threat. Area and zone plans never give it.
- Opportunity Attacks have their own kill test (`opportunity_value`). They run one read deep, where the Advantage term is 0, but rider value, delayed damage and repeat damage still count there.
- A scan of the 341 fixtures and the party files found no effect that lands Restrained or Blinded, and no delayed, repeat or on-hit modifier effect.
- Entangle, Web and Black Tentacles are area or zone plans, so the fault cannot touch them. No committed spell is a single-target Restrained; a homebrew spell can be.
- Ticket 205 gives Blinded the same Advantage term, and Blindness/Deafness is a strike plan, so 205 would bring the fault into a committed row.
- The grilling subagent found that the Advantage term is not alone. A strike's `damage` also holds rider modifier value (AC, saves, marks), delayed damage and repeat damage, all dealt after the action.

## Decisions

| Question | Options | Choice | Who | Reason |
|---|---|---|---|---|
| Keep the Advantage out of the kill test? | yes; no; partial credit | yes | subagent, as recommended | The bonus is one round of threat for a target that will not act. The target still acts before later attacks finish it. |
| Does it still count as damage? | yes, under the Hit Point cap; cut it when it overshoots | yes, under the cap | subagent, as recommended | The cap already limits the total. |
| Which damage counts as later? | Advantage only, with a ticket for the rest; every later part | every later part | main thread, after the subagent's round 1 objection; accepted by the subagent in round 2 | One rule, no measured harm, one regen. |
| How is it carried? | a `later` part of `Value`; a score component; plan twice | `later`, kept apart from `damage` | subagent chose `later`; a council seat's rounding objection made it separate | With `later` 0 nothing changes to the bit, and nothing is subtracted, so an exact kill cannot round away. |
| Order of test and cap | after the cap; before it | before, in one helper | subagent's objection | The cap applies to the sum, the test to `damage` alone. |
| Opportunity Attacks | leave their test; same helper | same helper | council seat (gemini) | Once `later` covers riders, their test has the same fault. |
| Where is it built? | here; first commit of 205 | first commit of 205 | subagent, as recommended | 205 bumps `POLICY_VERSION` and regenerates every row anyway. |
| Should the wake cost of 176 use the same test? | yes; no | yes | subagent, as recommended | 176 already says it uses `strike_plan`'s kill test. |
| Basis | correctness; measured gain | correctness | subagent raised it | The lifts are a no-harm check. Outside Blindness/Deafness no lift moves by more than 0.002. That spell rises in all eight rows, by 0.001 to 0.011, with overlapping intervals. |
| Documents | amend ADR 0012; new ADR; glossary term | amend ADR 0012 in the build | subagent, as recommended | It changes one line of an existing rule. |

## Probe

Throwaway builds of the current engine, never committed. `bench batch --test-spell <id> --fights 500 --threads 4`, six panel members, 3,000 fights a row. "Today" and "kept out" differ only in the kill test. The control party's win rate is the same in each pair checked.

| Spell (party level) | What is kept out | Casts | Win lift |
|---|---|---|---|
| Homebrew save or Restrained, no damage (1) | Advantage | 3588 to 3433 | -0.013 to -0.015 |
| Same with 3d6 (1) | Advantage | 4879 to 4879 | +0.091 to +0.091 |
| Same with 6d6, level 3 (5) | Advantage | 4249 to 4232 | -0.001 to -0.002 |
| Blindness/Deafness (3) | Advantage | 2834 to 2710 | +0.031 to +0.032 |
| Blindness/Deafness (5) | Advantage | 3604 to 3010 | +0.008 [-0.008, +0.024] to +0.019 [+0.005, +0.034] |
| Blindness/Deafness (7) | Advantage | 1487 to 1267 | -0.010 to -0.008 |
| Blindness/Deafness (9) | Advantage | 1459 to 1162 | +0.021 to +0.022 |
| Blindness/Deafness (11) | Advantage | 855 to 651 | -0.008 to -0.006 |
| Blindness/Deafness (13) | Advantage | 640 to 400 | -0.007 to -0.002 |
| Blindness/Deafness (15) | Advantage | 903 to 675 | -0.006 to -0.006 |
| Blindness/Deafness (17) | Advantage | 717 to 431 | -0.003 to -0.001 |
| Acid Arrow (3) | delayed damage | 1632 to 1628 | +0.020 to +0.020 |
| Acid Arrow (5) | delayed damage | 2373 to 2326 | +0.005 to +0.006 |
| Acid Arrow (7) | delayed damage | 743 to 672 | +0.005 to +0.004 |
| Bane (1) | rider value | 2680 to 2680 | +0.003 to +0.003 |
| Bane (3) | rider value | 1801 to 1786 | -0.002 to -0.003 |
| Bane (5) | rider value | 2093 to 2087 | -0.033 to -0.033 |
| Bestow Curse (5) | rider value | 146 to 146 | +0.001 to +0.001 |
| Irresistible Dance (11) | rider value | 81 to 79 | +0.002 to +0.002 |

Acid Arrow at party levels 9 to 17 (casts 190 to 97, 107 to 4, 512 to 469, 66 to 34, 452 to 395) and Bane at 7 to 17 (at most 99 casts) also move by 0.001 or less.

The Blindness/Deafness rows price Blinded as 205 will (0.5 of threat plus the Advantage), but for one round, in both columns. The two-round horizon was not probed.

Not probed: `repeat_damage`, which no committed spell has; all the parts kept out together; and the `instant` exemption. The probe build treated every delay as later, which is the chosen rule for Acid Arrow (its delay is not `instant`) but not for Ice Knife, which was not run. The build's own probe covers these.

## Known biases left in

- The kill test still compares averages: a strike whose average reaches the target's Hit Points counts as a certain kill.
- Any delay other than `instant` counts as later, including one that would land before the target's next turn.
- A target that a teammate's next attack would finish gets no credit for the setup beyond the damage itself.
- A `turn_start` modifier's damage lands before the target acts, so it could fairly earn the bonus. It counts as later with the other modifiers. No committed strike spell deals damage that way.

## Audit

Council, two seats (Claude on haiku, Gemini; Copilot had 17 credits, under its limit). Round 1 DISAPPROVE (6, 7). Round 2 APPROVE (8, 8).

Fixed after round 1: monster fixtures scanned, Opportunity Attacks brought under the rule, `later` kept apart from `damage`, the unprobed parts listed, a probe ordered for the build. Rebutted: a subagent answering a grilling ticket is what auto mode asks for.

Declined minor problems from round 2:

- Rule 2 does not say that `dies`, `vanishes` and `drop_to_zero` keep the bonus: "count now" says it, and a test covers `drop_to_zero`.
- The win lift cells show two lifts, not a change: each cell reads "today to kept out".
- Ice Knife was not run: already listed under "Not probed".
