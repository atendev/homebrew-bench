# Decision report: effects only on a creature that can see them (272)

Ticket: [272 Effects only on a creature that can see them](../tickets/272-effects-only-on-a-creature-that-can-see-them.md). Resolved in auto mode: the main thread wrote 13 questions with recommendations, and an opus grilling subagent decided them in one round and added four.

| # | Question | Options | Choice |
| --- | --- | --- | --- |
| 1 | Build it | engine key; agent clause; nothing | Engine key |
| 2 | What an unseeing target gets | skipped; automatic success | Skipped, no roll |
| 3 | Shape | boolean; `target_has` value; `must_see` value; own key | `target_sees: "user"` or `"effect"` on a saving throw |
| 4 | Trait auras | keep `needs_sight`; move it to the new key | Keep it, and refuse `"user"` on every trait aura's own save |
| 5 | Unconscious targets | see, as `sees` says; don't see, for the new key; don't see, for auras too | Don't see, for auras too, widening the recommendation |
| 6 | When it is checked | as the save resolves; again on repeats | Once, as the save resolves |
| 7 | Live mode | refuse; skip only | Refuse when every named target is skipped, mixed reasons included; never a spell |
| 8 | Planner | shared check; none | Shared check, value 0, no foresight |
| 9 | "See or hear", Blur, Mirror Image | key; clause | Clause, no ticket |
| 10 | Homebrew | loader check; guidance | Guidance only, but the shipped-data tests read the wording |
| 11 | Shipped data | own regen; join open tickets | Join 210, 268, 269 and regen 270 |
| 12 | Versions | none; vintage step | None for the key; one step for the aura change, overruling "none" |
| 13 | Records | new ADR; amendments | Amend 0005, 0017 and 0025; new term "Target sight" |
| 14 | Sight need with no save | key; clause | Clause |
| 15 | How the check gets the sight facts | flag per caller; state in `SaveSource` | State in `SaveSource` |
| 16 | Hypnotic Pattern in Darkness | affects all; needs a sense | Needs a sense, recorded as a ruling |
| 17 | Looking away on purpose | model; leave | Leave to the DM |

The main thread added one ruling after the round: a user caught in its own `"user"` save is judged as `"effect"`, following 258's rule for a user targeting itself.

## How the count was made

A search of every spell and every trait, action, bonus action, reaction and legendary action in `data/srd/2024` for wording on seeing, sight and hearing, read by hand, dropping lines about what the user sees. Magic items were left out.

- Spells, over each whole entry: `\b(sees?|seeing|seen|sight|blinded|look\w*|gaze|visible|perceiv\w*|hears?)\b`, ignoring case and skipping matches after "you" or "you can".
- Monsters, over each ability's text: `(see|sight|hear)\b`, and in a second search `(can see|can't see|cannot see|sees|able to see|see or hear|sight|gaze|looks?)`, skipping matches after the monster's own name or "it can".

## Audit

Approved in round 1 of 5. GPT was skipped: Copilot credits were at 17, under the limit of 20.

- Claude (claude-opus-5-6) APPROVE 8, Gemini (gemini-4-neon) APPROVE 8. No blocking problem.
- Three minor problems, all fixed: the count didn't say that magic items were left out, the report didn't give the search patterns, and the aura refusal didn't say whether it depends on `needs_sight`.

Minor problems declined: none.
