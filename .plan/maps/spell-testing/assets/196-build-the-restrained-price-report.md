# 196 Build the Restrained price: decision report

Built as ticket 189 decided (engine 0.1.107). The decisions below are the ones 189 left open, plus the results.

## Decisions

| Question | Options | Choice | Who | Reason |
|---|---|---|---|---|
| How to keep the Advantage term from re-entering itself | read attacks under the `threat` nesting guard; a separate flag | flag (`reading_rolls`) set in `foe_rolls` | implementer | The nesting guard also changes how other effects are valued, which could move fights with no Restrained. The flag also keeps the term out of every read of a foe's damage. |
| Discount the Advantage by the hold chance | no, as the ticket words it; yes | yes | implementer | A condition that damage can end already counts by its hold chance (policy v19). No committed spell has one, so no number moves. This departs from the ticket's literal wording. |
| Two Restrained conditions in one roll | sum; take the highest | highest | implementer | Matches how one roll's conditions are already counted. |
| Version | keep 0.1.106; bump | 0.1.107 | implementer | Planner behaviour changed. |

## Moved rows

Regenerated 3 of 581 spell rows. No curve cell or control run moved. No new win-lift interval is wholly below its old one.

| Row | Casts | Win lift | Change in losing a party member |
|---|---|---|---|
| Entangle (party level 1) | 2 to 609 | 0.000 to +0.075 [+0.037, +0.113] | 0.000 to -0.045 [-0.085, -0.005] |
| Web (party level 3) | 95 to 663 | +0.012 [-0.004, +0.027] to +0.065 [+0.021, +0.109] | -0.015 to -0.090 [-0.133, -0.048] |
| Black Tentacles (party level 7) | 174 to 337 | +0.022 [+0.006, +0.037] to +0.018 [-0.009, +0.045] | -0.033 to -0.030 [-0.059, -0.001] |

Black Tentacles' interval now includes 0. Web's single-target lift rose to +0.157 and its group lift is -0.027 [-0.083, +0.029].

Canary: `bench baseline verify --sample 40 --threads 4` passed, 120 rows (40 per table), no `POLICY_VERSION` bump needed.

## Monsters that restrain

No fixture or party file has an effect that lands Restrained, so no curve cell can move. 31 fixtures mention Restrained only in prose (kraken, giant spider, giant octopus and others), where the ability is unmodeled or the condition has no effect entry.

## Known faults in the rule as built

- The Advantage counts as damage, so a plan whose damage reaches the target's Hit Points gets the kill bonus even if part of that damage is later attacks. Follow-up below.
- A zone counts the term once for each firing it counts, as it does control.

## Audit

Council in single mode (Claude seat on haiku; Gemini's weekly quota was used up and Copilot had 17 credits). Rounds 1 to 4 DISAPPROVE (7, 6, 7, 7), all on missing evidence, not code. Round 5 APPROVE 8.

Declined minor problems from round 5:

- The hold chance on the Advantage term: kept and recorded above.
- No follow-up for the prose-only restraining monsters: modeling them is fixture work outside this pricing ticket.
- A header in a scratch evidence file (not committed) described the canary sample as curve and spell rows only.
