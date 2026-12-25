# Decision report: Save immunity after a success on monster actions

Ticket: [161](../tickets/161-save-immunity-after-a-success-on-monster-actions.md). Auto mode, design only, no engine code. One grilling subagent (sonnet) answered two rounds.

| # | Question | Options | Choice | Decided by |
| --- | --- | --- | --- | --- |
| 1 | How the text is written | Reuse `immunity_after_success`; a new key or a 24 hour modifier | Reuse. Same words and meaning as on an aura, and no clock is needed | Main thread, accepted by grilling |
| 2 | Where it is allowed | One save per ability, direct, in an `area` or in `on_hit`; direct and area only; anywhere | The first. Grilling first wanted `on_hit` left for later unless one hook covers all three; the code shows `on_hit` resolves inside the same four entry points, so it accepted | Main thread and grilling |
| 3 | Record key | Creature, monster and the id of the ability holding the save; the outer action's id | The first, so a Multiattack step and the ability used alone share a record | Main thread, accepted |
| 4 | What the immunity covers | That save; the whole ability | That save. An attack's own damage still lands | Main thread, accepted |
| 5 | What counts as a success | Any success, Legendary Resistance included; skips with no roll do not count | As written | Main thread, accepted |
| 6 | Storage | One list shared with auras, serialized names kept; a second list | One list | Main thread, accepted |
| 7 | Planner | `save_skips` reads the record; per-step Multiattack targets as well | The first. A wasted Multiattack step is a known limit | Main thread, accepted |
| 8 | Live mode | Refuse before spending when nothing can be affected; never refuse | Refuse, as `target_has` does. No override for the record | Main thread, accepted |
| 9 | Versions | A `SaveImmunity` vintage step; none | A step, gating only the write outside auras. No epoch or policy bump | Main thread, accepted |
| 10 | Other lengths of immunity | Agent clause; a duration on the key | Agent clause | Main thread, accepted |
| 11 | Fixtures | Switch four entries in a second ticket; switch all | Four: Dreadful Glare, Moan, Horrific Visage, Horror Nimbus. The rest have effects or triggers the engine does not model | Main thread, accepted |
| 12 | Glossary | Rename Aura immunity to Save immunity; keep both terms | Rename. Saver bar stays apart | Main thread, accepted |
| 13 | Loader check for duplicate ability ids | Add; decline | Declined. No fixture has a duplicate, and a refusal could stop a homebrew block or saved fight from loading | Raised by grilling, which then accepted declining it |
| 14 | A save inside a modifier's `on_end` or `on_turn_start` | Refuse the key; allow it | Refuse. It resolves later, outside the ability | Main thread, accepted |
| 15 | A cast inside an ability | Clear the ability id for good; set it aside and restore it | Restore, and store the acting creature with the id | Gemini seat, round 1 (blocking) |
| 16 | A later repeat-save success | Records immunity; does not | Does not. The creature failed the save the text names | Gemini seat, round 1 |
| 17 | A reaction at an immune creature | Refuse; skip; withhold the window | Refuse when declared, skip when offered in a window, and the planner declines it | Gemini seat raised it, main thread decided |
| 18 | The ability id across a live prompt | Store it in the save; leave it transient | Transient. ADR 0018 runs the held request again from the start, so it is set afresh | Gemini seat, round 2 (blocking), rebutted by the main thread |

Grilling also asked for a note that an older engine ignores the new records. Left out: opening a newer save in an older engine is the same question for every vintage step, and this ticket does not change it.

## Gates skipped

The commit gate and CI, as the master's brief says. The user was not interviewed. `deslop` had no code to read.

## Audit

APPROVE in round 3 of a two-seat council: claude 8, gemini 9, gpt skipped (Copilot credits at 17, limit 20). Gemini scored 7 in rounds 1 and 2; its blocking problems are rows 15 and 18.

Minor problems declined, both from the claude seat:

- SRD entry names and keys are not shown in the diff. The main thread read each one in `data/fixtures` while designing.
- The claim that no save changes its form or hash is not shown. The build ticket proves it, since the committed old saves are tests.
