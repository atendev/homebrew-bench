# Decision report: Flat save bonuses on concentration and repeat saves

Grilling ticket, auto mode. The main thread wrote the questions and recommendations. One grilling subagent (sonnet) answered them in a single round. The council audited the resolution (claude haiku, gemini-4-neon, Copilot default) in full mode for two rounds. Decisions only, with no engine code.

## Grilling decisions (grilling subagent)

| # | Question | Options | Choice | Reason |
|---|---|---|---|---|
| Q1 | Which flat bonuses do concentration and repeat saves read? | A: the same as a spell save (stat block total plus every timed `add` reaching the ability); B: only `ability: None` flats; C: no change | A, amended | One rule for every ability save, and the policy already assumes it. The amendment: reuse `save_modifier` instead of a second rule that skips legacy modifiers. Legacy modifiers never meet the setting, so including them is safe. |
| Q2 | Where are flat bonuses stored? | A: no new storage (timed `add` in `active_modifiers`, permanent bonuses folded into `saving_throws`, auras left to agent judgment); B: a new stat block field | A | The existing vocabulary covers it, and ADR 0005 stays closed. |
| Q3 | How is "+1d4+1 to saves" represented when stacking collapses two modifiers from one spell? | A: stacking compares dice with dice and flat bonuses with flat bonuses; B: widen `add_dice` to `NdM+K`; C: intake refuses it or uses an agent clause | A | Two modifiers already express it. B would reshape a closed vocabulary for one edge case. |
| Q4 | How are old saves gated? | A: a new `settings.flat_save_bonuses` bool, set by `bench start` and batch; B: gate on engine version; C: no gate | A | It matches the `round_durations` precedent. Gating on version strings would couple replay to them. |
| Q5 | Do death saves join under the same gate? | A: yes, flat `add` on `ability: None`; B: a separate ticket | A | The rules apply all-saves bonuses to death saves, and one gate costs less than two. |
| Q6 | Are the hard-coded repeat save DC 10 and the missing modifier repeat saves in scope? | A: no, surface a grilling ticket; B: fold them in | A | They change mechanics and need their own gate. |
| Q7 | What shape does the build ticket take? | A: one build ticket with docs included; B: engine and docs split | A | The docs line depends on the Q3 representation. |

The grilling subagent also suggested three things for the build: diff every baseline cell, test the same seed with the setting off and on, and check that the policy and the engine agree. All three are in the surfaced build ticket.

## Audit

- Round 1: claude 7 DISAPPROVE, gemini 8 APPROVE, gpt 6 DISAPPROVE.
  - gpt blocking: the stacking claim did not match the current `modifiers_on`, and the setting-off behaviour was unstated. Fixed: point 3 states today's rule and the build's change, and the build ticket keeps the current rule with the setting off.
  - gpt minor: the policy's concentration path was not cited. Fixed: `tactics.rs:645` and `:1376` are cited.
  - claude blocking: the baseline forecast was unverified. Fixed: a scan of 457 data JSON files was added (four save-targeting modifiers, no `until_save`), and the result is now called a forecast. If a cell moves, the build names it.
  - claude minor: the death-save rule basis had no source. Fixed: a death save is tied to no ability, and the Bless die precedent is cited.
  - gemini minor: the comment citation was wrong (ticket 093, not 0.1.6). Fixed.
  - gemini minor: permanent all-saves bonuses miss death saves. Fixed: the gap is stated, and intake flags such a bonus.
  - gemini minor: the scope of the stacking split was unclear. Fixed: the split covers only `add` against dice on `attack_rolls` and `saving_throws`.
- Round 2: claude 8 APPROVE, gemini 8 APPROVE, gpt 10 APPROVE. COUNCIL APPROVE.
  - gemini minor: the linked report file did not exist yet. Fixed: this file now exists.
  - Declined, claude minor: the forecast scan was not re-run during review. The build already diffs every cell.
  - Declined, claude minor: the line citations were not re-checked during review. The main thread read every cited range.

## Surfaced

- Build flat save bonuses (task, unblocked)
- Repeat save DC and modifier repeat saves (grilling, unblocked)
