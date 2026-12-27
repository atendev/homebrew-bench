# Decision report: Durations that end on concentration loss or a repeat save

Ticket: [055](../tickets/055-durations-that-end-on-concentration-loss-or-a-repeat-save.md). Grilling ticket, resolved in auto mode. The main thread wrote one round of seven questions with options and a recommendation each; a grilling subagent (sonnet) decided them. Council audit (auto mode, full council): see the end.

| # | Question | Options | Choice | Made by |
| --- | --- | --- | --- | --- |
| 1 | How to write a duration that ends on concentration loss or a successful repeat save | (a) `until_save` gains `concentration: bool`; (b) new `Duration` variant; (c) `duration: concentration` plus an orthogonal `repeat_save` field; (d) no change, keep the agent clause | (a): DC binding, load refusal, grouping and timing already key on `UntilSave`; only the held predicate widens | main thread recommended, grilling subagent accepted |
| 2 | Which sites treat the new form as held by concentration | (a) one `Duration::held_by_concentration()` helper used by `end_held`, `holds_by_concentration`, `end_concentration_on_leaving`, tactics' `breaks_own_concentration` and the lethargic check; (b) engine only | (a): otherwise the batch planner recasts over a held Hold Person for free. Subagent added: grep every other `Duration::Concentration` match; `horizon()` needs no change | main thread, subagent accepted |
| 3 | Does the caster's concentration end when repeat saves end everything it held | (a) no, as with Sleep and Hypnotic Pattern on damage; (b) yes, logged | (a): matches every existing end path; a general "ends when it holds nothing" rule would move recorded histories and is its own question | main thread, subagent accepted |
| 4 | Load rules | (a) refuse the flag in a spell entry with `concentration: false`; allow it in stat block non-cast actions like `duration: concentration`; (b) also refuse in stat blocks; (c) none | (a): a spell that never concentrates can't lose concentration; stat block parity avoids a new asymmetry | main thread, subagent accepted |
| 5 | Settings gate | (a) none; (b) new flag; (c) fold under `repeat_saves` | (a): old data can't reach the field. With `repeat_saves` off a tied instance rolls DC 10 and still ends on concentration loss; the SRD conversion ticket decides whether converted entries run in that mode | main thread, subagent accepted with the added note |
| 6 | Does the flag join the repeat-save group key | (a) no; (b) yes | (a): a success ends the spell on that target whatever the form | main thread, subagent accepted |
| 7 | Build slice and scope | (a) new build ticket blocked by "Build repeat saves" only; (b) fold into "Build repeat saves" | (a): that build is in progress; the new build follows its merged `UntilSave` shape. Out of scope: SRD conversion, the "up to 1 minute" cap, the rule from Q3. Forecast: no baseline cell moves | main thread, subagent accepted with the added notes |

Subagent concerns carried into the resolution: the SRD conversion ticket should state that Hold Person, Hold Monster and Slow end only by a save or by concentration breaking, with no 10-round cutoff; a successful group save fires `on_end` for Slow's modifiers, as decided in "Repeat save DC and modifier repeat saves".

Surfaced: "Build concentration-tied repeat saves" (task, blocked by "Build repeat saves"). "SRD spell entries with repeat saves" already lists this ticket as a blocker.

## Audit

Council audit, auto mode (full council), APPROVE in round 2: claude 8, gemini 9, gpt 9.

- Round 1: claude APPROVE 8, gpt APPROVE 9, gemini DISAPPROVE 7. Gemini's blocking problem: `breaks_own_concentration` matches `Duration::Concentration` only for modifiers (`tactics.rs:708`) and counts any opponent condition by source (`tactics.rs:711`), so decision 2's Hold Person reason was wrong. Fixed: the Facts paragraph states both tests, the helper applies only to the modifier test, line 711 stays unchanged, the reason uses Slow, decision 3 is qualified, and the build notes match. Gemini's minor problem (the intake doc line named end-of-turn timing before the timing build): fixed, the line now defers to `settings.end_of_turn_repeat_saves`. Claude's two minor problems (unchecked Slow and Sleep claims; the gate rule not explicit): rebutted with `effects.json` and `engine.rs:3152-3175`, and with decision 5's existing reason; claude dropped both in round 2.
- Round 2: all three approved.

Declined minor problems:
- Claude, round 2: decision 5 does not say whether a tied modifier ends on a save with `repeat_saves` off. Declined: "Repeat save DC and modifier repeat saves" already decided that the old body covers conditions only, so a tied modifier then ends only on concentration loss; the build's own tests follow that ticket.
