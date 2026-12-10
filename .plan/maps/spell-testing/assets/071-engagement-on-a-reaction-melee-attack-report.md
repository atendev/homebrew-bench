# Decision report: 071 Engagement on a reaction melee attack

Grilling ticket, auto mode. The main thread wrote the questions and recommendations; one grilling subagent (sonnet) answered in two rounds and accepted every recommendation. Council audit (claude, gemini, gpt seats) per the runner skill; the repo's AGENTS.md defines no ticket loop.

## Decisions

| # | Question | Options | Choice | Made by |
|---|---|---|---|---|
| 1 | Refuse an unengaged reaction melee attack on the caster? | (a) refuse per ADR 0017; (b) keep resolving as a recorded limit; (c) agent clause | (a): the reactor can't close the distance during the reaction; matches Opportunity Attacks (ADR 0015) | main thread recommended, grilling subagent accepted |
| 2 | Where does the check live? | (a) `spell_cast_windows` listing beside `within_feet`, read once when the cast is held; (b) `reaction_refusal`; (c) both | (a): one check with the distance filter's place and timing; policy never sees the option; live mode never offers what it would refuse (an unlisted answer is already Invalid, engine.rs:1138) | main thread / subagent |
| 3 | What counts as a reaction melee attack? | (a) `attack` with no range at top level or in a `cast`'s bound spell's top level; thrown and `move_then_attack` kept; riders not read; (b) top level only; (c) recursive | (a); round 1 audit changed "reach and no range" to `range.is_none()` to match `is_melee_attack` and `AttackFilter::Melee` | main thread / subagent; gemini seat (wording fix) |
| 4 | Mixed option (melee attack plus other effects), unengaged | (a) drop whole; (b) skip only the attack; (c) refuse at intake | (a): one rule, no partial-resolution path; recorded as a known limit | main thread / subagent |
| 5 | Batch policy | (a) no change, no version move; (b) bump anyway | (a): the option never reaches a window; ADR 0019's known limit lifts at build | main thread / subagent |
| 6 | Versions and delivery | (a) engine version moves, policy and fingerprints stay, one AFK regen build ticket; (b) split engine and records | (a); subagent added the "no melee attack unchanged" test | main thread / subagent |
| 7 | Turn melee attacks on an unengaged target | (a) out of scope, note asymmetry; (b) surface a ticket; (c) fold in | (a): on a turn the actor can move; no reported defect | main thread / subagent |
| 8 | Reach 10 or more | (a) reach is abstract, engagement needed; (b) past 5 feet reads anywhere; (c) refuse at intake | (a): the "past 5 feet is anywhere" rule is for trigger distances; subagent added a reach-10 test | main thread / subagent |
| 9 | Known limits | (a) record in resolution and ADR 0019 at build; (b) surface tickets | (a); subagent added the reach line; round 1 audit added the read-once limit (an earlier reactor's forced move doesn't drop a later melee option) | main thread / subagent; gemini seat |

## Audit

- Round 1: claude APPROVE 8, gemini APPROVE 8, gpt APPROVE 10. Six minor problems, all fixed in df2d06f:
  - claude: cite the Invalid refusal (now engine.rs:1138); cite the ADR basis for the engagement reading (ADR 0017 thrown line, ADR 0015:28); verify the fixture claim (scan of `data/` found only the three `protective-magic-counterspell` entries, each a single `cast` of Counterspell).
  - gemini: use the `range.is_none()` melee predicate; note forced movement while the cast is held (now a read-once known limit; windows are listed once, engine.rs:1129); `failed_save` renamed to `on_failure`.
- Round 2 (confirming, all three seats on df2d06f): claude APPROVE 8, gemini APPROVE 8, gpt APPROVE 10. COUNCIL APPROVE.
  - claude (minor): the `on_failure` rename was uncited. Rebutted: `SavingThrow` defines `pub on_failure` at bench-core/src/effect.rs:247.
  - gemini (minor): the linked decision report did not exist yet. Fixed: this file, committed with the resolution.
- Declined minor problems: none.

## Surfaced

- Build engagement on a reaction melee attack | task (AFK build) | blocked by nothing | baseline regen ticket, not to be batched with other regen tickets.
