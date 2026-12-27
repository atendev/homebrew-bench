# Decision report: SRD spell entries with repeat saves

Ticket: [056](../tickets/056-srd-spell-entries-with-repeat-saves.md). Grilling ticket, resolved in auto mode. The main thread wrote two rounds of questions with options and a recommendation each; a grilling subagent (sonnet) decided them. Gate used: the wayfinder-runner council audit (the repo's AGENTS.md defines no ticket loop).

| # | Question | Options | Choice | Made by |
| --- | --- | --- | --- | --- |
| 1 | Which entries convert | (a) hold-person, hold-monster, slow, sunburst; (b) (a) plus power-word-stun; (c) the three concentration spells only | (a): the four have the exact SRD rule "end of each of its turns, ends on a success" and a modeled effect. fear (line of sight), dominate-person and dominate-monster (on damage), befuddlement (30 days, unmodeled effect) and power-word-stun (no modeled effect, HP threshold) stay agent clauses | main thread, subagent accepted |
| 2 | Duration shape | three tied spells `until_save {wis, concentration: true}`, sunburst `until_save {con}` replacing `minutes: 1`, no written `dc`; alternative: keep sunburst on `minutes: 1` | as recommended; one roll clears all four Slow modifiers (shared group key) | main thread, subagent accepted |
| 3 | The "up to 1 minute" cap | (a) drop it, say so in resolution and CHANGELOG; (b) new "save or N rounds" duration | (a): the tied spells already ignore it under `concentration`; for Sunburst it binds only after ten failed saves in a row (about 1.3%) | main thread, subagent accepted |
| 4 | Agent clauses on converted entries | delete each repeat-save clause, keep the rest | as recommended; Slow's manual-removal clause would double-remove modifiers. Hold Monster and Sunburst lose the `agent_clauses` key | main thread, subagent accepted |
| 5 | Converted entries with `repeat_saves` off (left open by ticket 055) | (a) allow, no gate; (b) refuse the cast; (c) read the old duration when the flag is off | (a): only encounters saved before the flag existed run with it off (`bench start` and batch always set it), and every cast in them, new casts of converted spells included, takes the legacy path; they load by tamper hash, `bench replay` already warns on a version change; matches the Sleep and area-shape precedents. Legacy path: DC 10, conditions only, at the turn hook `end_of_turn_repeat_saves` picks | main thread, subagent accepted; timing wording fixed after the gpt seat |
| 6 | Polymorph's clause, which the SRD text does not support | (a) delete in the same build; (b) separate ticket; (c) leave | (a): one line in a file the build edits; batch results unchanged (`effects: []`) | main thread, subagent accepted; subagent added a test assertion |
| 7 | Guard test | SRD-text scan with named exceptions, plus clause and flag assertions | accepted with tightenings: the exception list names fear, the two dominates, befuddlement and power-word-stun with reasons; one save clears all four Slow modifiers | main thread, subagent tightened |
| 8 | Build slice | one build ticket blocked by "Build concentration-tied repeat saves"; regenerate curve, panel, spell baseline; bump ENGINE_VERSION | as recommended; record Hold Monster as `never_cast` rather than a lift number | main thread, subagent accepted |
| 9 | First repeat save timing (added by the subagent) | (a) keep engine behaviour; (b) skip the turn the effect landed; (c) add a data-level timing test | (a): the end-of-turn roll already matches the SRD and "Build repeat save timing" owns it | subagent raised, main thread wrote options, subagent chose (a) |

Facts checked by the main thread: the ten repeat-save clauses in `data/spells/effects.json`, the SRD 5.2.1 text for each (Polymorph has no repeat save), DC binding (`engine.rs:1640`, `engine.rs:2501`), the load walk through an Area (`effect.rs:733`), the legacy repeat path (`engine.rs:2546`), `agent_clauses` defaulting empty (`spell.rs:132`), and which standard party casters cast which spells.

Surfaced: "Build SRD repeat-save entries" (task, blocked by "Build concentration-tied repeat saves").

## Audit

Council audit in full mode (claude on haiku, gemini on gemini-4-neon, gpt on Copilot default). Verdict: APPROVE in round 3 of 5, with claude 9, gemini 9 and gpt 9.

| Round | claude | gemini | gpt |
| --- | --- | --- | --- |
| 1 | APPROVE 8 | APPROVE 8 | DISAPPROVE 7 |
| 2 | APPROVE 9 | APPROVE 9 | DISAPPROVE 7 |
| 3 | APPROVE 9 | APPROVE 9 | APPROVE 9 |

Ledger:

1. gpt, blocking, round 1: decision 5 put the legacy roll at turn start, but `end_of_turn_repeat_saves` is independent of `repeat_saves`. Fixed: decision 5 names both hooks and cites `engine.rs:2546`.
2. claude, minor, round 1: decision 5's legacy claims had no evidence. Fixed with the same citation.
3. claude, minor, round 1: "about 1%" should be 0.65^10, about 1.3%. Fixed.
4. gemini, minor, round 1: bump `ENGINE_VERSION` before regenerating. Fixed in the build notes.
5. gpt, blocking, round 2: "Only live saves made before that setting reach this mode" read as if new casts of converted spells skip the legacy path. Partly rebutted, partly fixed: only encounters saved before the flag existed run with it off (`bench/src/main.rs:658`, `batch.rs:816`, `encounter.rs:276-281`), and every cast in them takes the legacy path. Decision 5 now says so. gpt dropped the problem in round 3.

Declined minor problems: none.
