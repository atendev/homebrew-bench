# 174 One damage event per source: decision report

Auto mode. The main thread wrote one round of 12 questions with recommendations; a sonnet grilling subagent accepted all of them, with the notes below. Design only: no engine code, no regen. Gate: wayfinder-runner council audit (AGENTS.md defines no ticket loop). Skipped gates: user interview, commit gate, CI (master's brief).

## Decisions

| # | Question | Options | Choice |
|---|---|---|---|
| 1 | One event or one per type? | A one, summed; B per type | A. Matches the attack path and the planner |
| 2 | Where does an event end? | A one damage list per resolution and target; B all damage from one ability | A. Subagent: record Magic Missile's darts as a known ambiguity |
| 3 | A `damage` effect with several types (Slaying Bow)? | A known gap; B merge siblings of different types; C a `plus` key | C, as its own small build that does not block the first |
| 4 | Order of the arithmetic? | A adjust and halve per entry, then sum; B sum, then halve | A. Resistance is per type. B changes a total by at most 1 point for two entries and is a separate rule from the event count |
| 5 | Nothing applies? | as written | No call when every entry is filtered; 0 does nothing |
| 6 | Dropping and down? | as written | No failure from the dropping event; massive damage reads the total; one failure when down |
| 7 | Log? | A one event; B breakdown by type | A |
| 8 | DC cap of 30? | A same build; B own ticket; C ignore | A, engine and planner. Subagent: one shared cap, and the vintage step's description names it |
| 9 | Epoch? | A `RULES_EPOCH`; B new feature epoch | A. Main thread added `POLICY_VERSION`, since the planner's cap is a policy change (ADR 0036) |
| 10 | Vintage? | as written | One step `DamageEvents`, after `DamageRepeatSaves` |
| 11 | Regen? | as written | Full, needs the user's say-so, shared with the Dominate switch |
| 12 | Records? | A glossary term and ADR 0005 bullet by the build; B new ADR | A |

Questions the subagent added, answered by the main thread from the code: the DC still reads damage after temporary Hit Points; the damage-triggered save's hook sits in `apply_damage`, so it fires once per event; area saves call `resolve_save` per target; repeat-save damage goes through `deal_damage_list` too; no existing test found that names the affected data and asserts two events.

Subagent claims not used: that Sage Advice settles the question (no source given), and that the damage-triggered save build bumps `RULES_EPOCH` (its ticket says no bump).

## Evidence

- `bench-core/src/engine/damage.rs`: `deal_damage_list` calls `apply_damage` inside its loop; `damage_while_down` adds a failure per call; `fall_at_zero` checks massive damage per call.
- `bench-core/src/engine/attack.rs`, `resolve_attack`: sums entries and riders, one `apply_damage`.
- `bench-core/src/engine/concentration.rs`, `concentration_check`: `(remaining / 2).max(10)`, no cap. `bench-core/src/tactics/threat.rs`, `concentration_keep`: one save per foe action at half the action's summed save damage, every type together, no cap.
- Callers of `deal_damage_list`: `resolve_save` (twice) and `deal_repeat_damage`.
- Data scan of `data/fixtures` and `data/spells/effects.json`: eight saves with two entries (listed in the ticket), no `repeat_damage` with two, sibling `damage` effects only in Magic Missile and the Slaying Bow.
- Ice Storm is in `standard-caster-07` to `standard-caster-20`; Meteor Swarm in 17 to 20.
- Concentration rule, fetched verbatim from the free rules glossary (https://www.dndbeyond.com/sources/dnd/free-rules/rules-glossary): "The DC equals 10 or half the damage taken (round down), whichever number is higher, up to a maximum DC of 30."
- Not verified: the page's verbatim text on damage at 0 Hit Points. Only a summary was fetched; it agrees with what the engine does today. No rule text was found that states the case of several types.

## Audit

Single mode (Claude seat on haiku; the Gemini and GPT seats have no quota). Round 1: DISAPPROVE, 7. Round 2: APPROVE, 8.

| Problem | Severity | Outcome |
|---|---|---|
| Halving per entry keeps per-type rounding | blocking | Rebutted: it is today's rule and a separate question; the reason is now in the ticket. The seat dropped it |
| The planner saves once per foe action, not per save effect | minor | Fixed in ticket and report |
| Glossary quote looked unverified | minor | Rebutted: fetched verbatim; the ticket now says the several-type reading is ours |
| The 1-point bound holds for two entries only | minor | Declined: the ticket says two entries, and all eight saves in the data have two |
| `concentration_check` citation not read by the seat | minor | Declined: the main thread read it |
| The decision rests on consistency, not a rule text | minor | Declined: already stated in the ticket |
