# Decision report: Persistent zone and aura spells

Grilling ticket, auto mode. The main thread wrote the questions and recommendations. One grilling subagent (sonnet) answered them over two rounds and accepted every recommendation, some with conditions that are folded into the choices below. The council audited the resolution in auto mode, two-seat (claude haiku and gemini-4-neon; gpt skipped because Copilot had 18 credits, at or below the 20 floor). The work ran across two threads: the first drafted the resolution and ran audit round 1, and a handoff thread ran the rest. Decisions only, with no engine code.

## Grilling decisions (main thread recommendation, grilling subagent choice)

| # | Question | Options | Choice | Reason |
|---|---|---|---|---|
| Q1 | How is a zone expressed? | A: a new `zone` effect variant; B: a duration key on Area; C: per-spell agent clauses | A | An Area always resolves at cast, and Spirit Guardians and Stinking Cloud do not. A closed variant keeps ADR 0005's vocabulary rule. |
| Q2 | What sets the zone's kind? | A: its origin (`self_` is an aura, `target_point` is a placed zone); B: a separate `kind` key | A | The origin already says whether it moves. The loader refuses any other origin. |
| Q3 | Which moments can trigger? | A: `appear`, `enter`, `start_turn`, `end_turn`, no `exit`; B: add `exit`; C: per-turn only | A | Covers every listed spell. No listed spell triggers on leaving. |
| Q4 | How often can one zone affect a creature? | A: once per initiative turn of any creature, keyed on creature, spell and turn, shared by two copies of one spell; B: once per round; C: no limit | A | The 2024 combining rule and Spirit Guardians' wording. Homebrew that allows more gets an intake flag and reads as once per turn. |
| Q5 | Who is in an aura? | A: engaged opponents, plus a size-class fill for 10 ft or more; B: engaged only; C: ADR 0017's "anywhere"; D: a fixed cast roster | A | B reads a 15-ft aura as 5 ft, C hits the whole encounter, D loses "moves with you". |
| Q6 | When does an aura's `enter` fire? | A: on a new engagement with the bearer, whoever moved; fill members never fire `enter`; B: on any change in the reading | A | The 2024 text triggers when the Emanation enters a space too. Keeping fill members out of `enter` stops a creature at the cap edge being hit twice. |
| Q7 | Who is in a placed zone? | A: a roster set at cast (DM in live, the area pick in batch), left on move, forced move, teleport or death; B: recomputed from bands | A | The engine has no positions to recompute from. Leaving does not end an "until the spell ends" condition. |
| Q8 | How does a zone end? | A: with its spell (concentration, duration, or an aura bearer's death); B: also when the caster is downed | A | A placed zone without concentration outlives a downed caster, as the text allows. Conditions it applied end with it, including on creatures that left. |
| Q9 | How does Black Tentacles treat repeat moments? | A: every member saves at every listed moment; a failure deals 3d6 and Restrains anyone not already Restrained; B: Restrained members skip the save | A | The text puts no exception on Restrained creatures. The log tells "already Restrained" apart from a new one. |
| Q10 | How does a creature escape Black Tentacles and Entangle? | A: an `escape` key with an action check (Athletics, Acrobatics or best, against the spell DC, using `skills` or the raw modifier); B: an end-of-turn Strength save; C: no escape | A | B is a free escape and reads the spell weaker. C reads it stronger. No skill system is added. |
| Q11 | How does Stinking Cloud remove actions? | A: a timed modifier `actions: none`; B: Incapacitated | A | Incapacitated also removes Reactions and breaks concentration, which the text does not. |
| Q12 | What happens to unmodeled parts (halved Speed, Difficult Terrain, obscurement, drift, Moonbeam's shape-shift clause)? | A: agent clauses, with intake flags for homebrew; B: refuse the spell | A | The rest of the entry runs, which meets the never-a-default rule. Drift is dropped. |
| Q13 | How does the batch planner value a zone cast? | A: the `appear` value plus expected trigger value per round over the buff horizon, times expected members, weighted by concentration holding; no moving the bearer; no recast or stacking; B: simulate future rounds | A | It reuses the existing area plan and buff horizon. The policy version bumps. |

The grilling also placed the other eleven spells (see the Resolution's "The other spells" bullet): seven fit as zones, Entangle or Stinking Cloud forms; Conjure Minor Elementals waits on the damage-rider ticket; Call Lightning goes to a new grilling on spell-granted actions; Guardian of Faith and Sleet Storm stay out. It set the live `zone` command and its revert rule, matching ADR 0003's live and batch split.

## Audit decisions

### Round 1 (claude seat, made in the first thread)

| # | Problem | Severity | Outcome | Who decided |
|---|---|---|---|---|
| R1 | No staging for Spirit Guardians and Black Tentacles | blocking | Fixed: a "smallest vocabulary" bullet gives both entries and the minimum set (zone variant, three moments, `spares`, `escape`). | Main thread |
| R2 | Spirit Guardians `end_turn` doubted | blocking | Rebutted: `data/srd/2024/5e-SRD-Spells.json:11640` says "ends its turn there". | Main thread |
| R3 | Conjure Woodland Beings and Conjure Minor Elementals as auras unproven | minor | Fixed: cites `:2398` and `:2354` ("flit around you" in an Emanation, nothing summoned). | Main thread |
| R4 | Black Tentacles escape check and size limit | minor | Rebutted: `:1111` gives a Strength (Athletics) check with no size limit. | Main thread |
| R5 | Planner valuation unverified | minor | Declined: a design ticket. Build tickets 3a and 3c hand-check it. | Main thread |

### Round 1 (gemini seat, triaged in the handoff thread)

| # | Problem | Severity | Outcome |
|---|---|---|---|
| G1 | Aura fill ignores the bearer's band, so a caster at `far` covers the front line | blocking | Fixed: the fill runs only while the bearer's band to that side is `engaged` or `near`. |
| G2 | Plan-time valuation gives an aura 0 members before melee | blocking | Fixed: before melee, at `near`, the planner uses a projected reading (size-class count capped by living opponents) for the horizon less one round of closing. Zero at `far`. |
| G3 | Stinking Cloud's action loss applies only "while Poisoned in this way" | blocking | Fixed: ConditionEffect gains a `while` key of timed modifiers that apply only when the condition lands and end with it. Poisoned-immune or saving creatures lose nothing. |
| G4 | Ally reading ill-defined; fill cap not shared | minor | Fixed: allies are read only as allies engaged with an opponent member, and one cap covers the reading in a fixed order. Engaged opponents are never dropped. |
| G5 | Repeat triggers ignore caught allies; `actions: none` has no planner value | minor | Fixed: the net per round subtracts ally members, and `actions: none` takes a new 0.75 policy constant. |
| G6 | An escaped Black Tentacles member re-saves at `end_turn`; the 0.25 threshold has no horizon | minor | Partly rebutted (the re-save is what the text says, now stated) and partly fixed (one-round horizon times the escape's and the due save's chances). Escapees not walking out is a known limit. |
| G7 | The placed-zone hand check sat in 3a; Guardian of Faith has a `start_turn` trigger; ticket 4 needs ticket 2 | minor | Fixed: hand checks split (3a aura, 3c placed), Guardian of Faith's out reason restated, ticket 4 blocked by 1 and 2. |

All G1 to G7 fixes were made by the main thread in the handoff thread.

### Round 2 (both seats, on the round 1 fixes)

Claude APPROVE 8, gemini APPROVE 8. Each raised minor problems:

| # | Seat | Problem | Outcome |
|---|---|---|---|
| C2-1 | claude | Conjure Woodland Beings has `spares: chosen` with no designation clause | Rebutted, with the reason added to the ticket: `:2398` says "you can force that creature" to save, so the caster picks who is affected. Claude dropped it in round 3. |
| C2-2 | claude | Black Tentacles written as a "20-ft cube", but the SRD says "20-foot square on ground" | Fixed: the square reads as a 20-ft Cube, the nearest Area shape (`bench-core/src/effect.rs:149-154` has no square). |
| G2-1 | gemini | Unclear whether a `while` modifier's factor adds to the condition's | Fixed: a condition and its `while` modifiers take the largest factor, so Stinking Cloud reads 0.75. |

### Round 3 (confirming, both seats)

Claude APPROVE 8, gemini APPROVE 9. Gemini raised nothing.

## Audit verdict

APPROVE at round 3 of 5, auto mode two-seat: claude 8, gemini 9, gpt skipped (Copilot credits 18, at or below 20).

## Declined minor problems

- R5 (claude, round 1): the planner valuation is not verified in this ticket. Declined because this is a design ticket. Build tickets 3a and 3c hand-check it.
- C3-1 (claude, round 3): the `## Handoff` section's stale "All are open" line for G1 to G7. Declined as moot: the record commit deletes the section.
