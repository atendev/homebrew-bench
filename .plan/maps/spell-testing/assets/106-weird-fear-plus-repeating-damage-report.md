# 106 Weird fear plus repeating damage: decision report

Auto mode. Grilling ran two rounds: the main thread wrote the questions and options, and a sonnet grilling subagent decided them. The council ran in auto mode with two seats (claude haiku and gemini-4-neon). gpt was skipped because Copilot had 18 credits, at or below the 20 needed. The gates follow wayfinder-runner, since the repo's AGENTS.md defines no ticket loop. The step 5 commit gate was skipped on the master's instruction (commit every time). The master merges.

## Decisions

1. **Worth adding?** Options: add vocabulary; agent clause only; fold expected dice into the landing damage. Chosen: add vocabulary. Made by the main thread (recommendation), accepted by the grilling subagent. Reason: Weird, Phantasmal Killer and Conjure Elemental need it, and the other two options misprice spells in a tool that exists to price them.
2. **Where the key sits.** Options: on SavingThrow; on `Duration::UntilSave`; on ConditionEffect or TimedModifier; a new Effect variant. Chosen: `repeat_damage` on SavingThrow. Made by the main thread, accepted. Reason: it is written once for grouped instances, there is no double damage, and it works in Area and Zone.
3. **Contents.** Options: a Damage list; a general Effect list. Chosen: a Damage list. Accepted. Reason: ADR 0005 stays closed, and no SRD case needs more.
4. **Name.** Options: `repeat_damage`, `repeat_failure_damage`, `on_repeat_failure`. Chosen: `repeat_damage`, with the glossary term "Repeat-save damage". Accepted.
5. **Once per group; loader rules.** Chosen: the damage applies once per failed roll group. The loader refuses an empty list, a save with no direct un-dc'd `until_save`, and mixed save abilities or a missing or mixed `source_ability`. Made by the main thread, accepted. In round 1 the grilling subagent added a refusal for empty landing damage. In round 2 the main thread argued against it (a homebrew "save or Frightened, 2d6 per failed repeat" is valid), and the subagent withdrew it.
6. **Dead `SavingThrow.repeat_save` field.** Raised by the grilling subagent. Options: delete it; keep it with a doc comment and have the spell loader refuse a non-null value; leave it untouched. Chosen: keep it with a doc comment, plus the spell-loader refusal. Made by the main thread in round 2, accepted. Reason: deleting it churns 124 fixture nulls for no behavior change.
7. **Timing and order.** Chosen: the existing repeat-save moment, with no per-instance timing (Conjure Elemental's start-of-turn save is approximated, per 054). All groups roll, the saved instances end, then each failed group's damage goes through the ordinary damage path in group order. A down bearer takes nothing, and a bearer downed by one group takes nothing from later groups (the subagent's addition). No settings flag. Accepted.
8. **Live mode.** Chosen: the repeat dice get the landing damage's player-dice treatment, decided by the source's side (the subagent's caveat). A `repeat_damage` event is logged per failed group, with no pending prompt. Accepted.
9. **Upcast.** Options: `extra_dice` reaches matching repeat dice; a per-stage target key; no scaling. Chosen: it reaches the repeat damage when the die size matches, and otherwise only the landing damage (the subagent's addition). Accepted.
10. **Planner value.** Chosen: average repeat damage × Σ_{k=1..H} p^k × the chance concentration holds. Policy and `engine_version` both bump. Accepted.
11. **Hideous Laughter (122).** Chosen: repeat damage is ordinary damage. There is no cross-blocking, and a test is required if 122 lands first. Accepted.
12. **Entries and build split.** Options: one build with entries and a regen; a vocabulary build, then an entries regen. Chosen: the split. Weird and Phantasmal Killer entries are as specified, with an ally-catch check on Weird's area. Ticket 115 is closed as covered. Conjure Elemental's build is re-blocked on the vocabulary build. Accepted.

## Audit

- Round 1: claude DISAPPROVE 7. Its blocking problem: the build tickets had no blocking links. Fixed in b3ee6ec, which lists each ticket with type, mode and Blocked-by, by name (the master owns numbering). Its minor problem: the `repeat_save` claim cited no evidence. Fixed with the grep evidence. gemini failed to start (`full-access` is above the parent's `auto` mode), so it was not counted as a reply and was retried in round 2 with `auto-accept-edits`.
- Round 2: claude APPROVE 8, with two minor problems, both declined:
  - The grep text says it leaves out event-kind hits, but the regex itself does not. The seat re-ran it and confirmed the field-level result.
  - The regex misses destructuring. Rebutted: a grep for `repeat_save` followed by `,` or `}` or inside braces found no reads.
- Round 2: gemini APPROVE 8, with one minor problem: a mixed written and inherited `dc` passed the loader but split the roll group, which would deal the damage twice. Fixed in 4be2f34: the loader refuses any written `dc` on the direct `until_save` elements.
- Round 3, a confirming round: claude APPROVE 9 with no problems. gemini confirmed (see the commit that closes the ticket).
- Result: APPROVE in round 3. Declined minor problems: 2, both from claude in round 2.
