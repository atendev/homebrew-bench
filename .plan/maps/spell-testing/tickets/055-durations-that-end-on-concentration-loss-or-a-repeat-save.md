---
id: 055
title: Durations that end on concentration loss or a repeat save
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: true
---

## Question

How should one effect end both when concentration is lost and when a repeat save succeeds?

## Notes

- Skills: `domain-modeling`, `grilling`.
- Surfaced by [Repeat save DC and modifier repeat saves](038-repeat-save-dc-and-modifier-repeat-saves.md). Hold Person needs both before it can drop its agent clause.
- Decision report of the source ticket: [../assets/038-repeat-save-dc-and-modifier-repeat-saves-report.md](../assets/038-repeat-save-dc-and-modifier-repeat-saves-report.md).

## Resolution

Resolved in auto mode: the main thread wrote the questions and a grilling subagent decided them in one round. `until_save` gains a `concentration` flag. An instance with it ends on a successful repeat save or when its source's concentration ends, whichever comes first. No new settings flag. Decision report: [../assets/055-durations-end-on-concentration-or-repeat-save-report.md](../assets/055-durations-end-on-concentration-or-repeat-save-report.md).

**Facts the decisions rest on.** `Duration` (`effect.rs:283`) gives each condition and timed modifier one duration, plus an orthogonal `ends_on_damage`. A concentration cast sets `combatant.concentration` (`engine.rs:1004`). `break_concentration` (`engine.rs:3129`) calls `end_held`, which removes every condition and modifier whose duration is `concentration` and whose `source` is the caster, then fires the modifiers' `on_end`. `holds_by_concentration` and `end_concentration_on_leaving` use the same predicate. Instances carry `source` but no cast id. A stat block's non-cast action may use `duration: concentration` today. Such a monster never sets `concentration`, so the instance ends only when its source leaves. In tactics, `breaks_own_concentration` (`tactics.rs:698`) counts a held modifier only when its duration is `Duration::Concentration` (`tactics.rs:708`), but counts any condition on an opponent whose `source` is the caster, whatever its duration (`tactics.rs:711`). The lethargic check (`tactics.rs:957`) matches `Duration::Concentration`. `horizon()` gives `until_save` and `concentration` the same `BUFF_HORIZON`. "Repeat save DC and modifier repeat saves" and "Repeat save timing" built the repeat-save machinery on `UntilSave`: DC binding, the load refusal, grouping and the end-of-turn hook. No file under `data/` uses `until_save`. Three modeled SRD entries are concentration spells whose text ends the spell on a successful end-of-turn repeat save: `hold-person`, `hold-monster` and `slow` (three modifiers that share `source_ability: slow`). Fear (repeat only out of line of sight) and Dominate Person and Dominate Monster (repeat on damage) use other triggers. Sunburst and Power Word Stun are not concentration spells.

**Decisions.**

1. **Representation.** `until_save` gains `concentration: bool`, with a serde default of false and skipped when false: `{"until_save": {"ability": "wis", "concentration": true}}`. Such an instance ends on a successful repeat save or when its source's concentration ends. Reason: the DC binding, the load refusal, grouping and timing all key on `UntilSave` and work unchanged. Only the "held by concentration" predicate widens. A new `Duration` variant would duplicate every `UntilSave` match. A separate `repeat_save` field beside `duration: concentration` would give two ways to write a repeat save and need a second path through each piece.
2. **One held predicate.** One helper, `Duration::held_by_concentration()`, is true for `concentration` and for `until_save` with `concentration: true`. Every site that asks whether concentration holds an instance calls it: `end_held`, `holds_by_concentration`, `end_concentration_on_leaving`, the modifier test in tactics' `breaks_own_concentration` (`tactics.rs:708`) and the lethargic check. No site keeps a bare `Duration::Concentration` match for that question. The opponent-condition test in `breaks_own_concentration` (`tactics.rs:711`) stays as it is: it already counts Hold Person's tied condition, and narrowing it would move existing plans without a gate. Concentration loss fires the ended modifiers' `on_end` as it does today. `horizon()` needs no change. Reason: if the modifier test kept matching only `Concentration`, the batch planner would see a caster holding Slow by save as holding nothing and would recast a concentration spell over it at no cost.
3. **Caster's concentration after the saves.** When repeat saves end every instance a caster holds, the caster keeps concentrating. Concentration ends only by the existing paths: a failed concentration save, incapacitation, a new concentration cast or leaving. A successful group save ends its modifiers and fires their `on_end`, as "Repeat save DC and modifier repeat saves" decided. Reason: this matches Sleep and Hypnotic Pattern when their effects end on damage. A rule that ends concentration once it holds nothing would change recorded histories for existing spells, so it is its own question. The cost is small. An empty concentration still rolls pointless concentration saves. Once no tied modifier is left and no condition from the caster remains on an opponent, tactics sees nothing held, so the caster may recast a concentration spell without giving anything up, which is what it should do. Any other condition the caster placed on an opponent, tied or not, still makes tactics treat the recast as a cost, as it does today.
4. **Load rules.** A spell entry with `concentration: false` that holds an `until_save` with `concentration: true` anywhere in its effects is refused at load. The error names the fix: set the entry's `concentration` to true, or drop the flag. A stat block's non-cast action may use the form under the same rule as `duration: concentration`: it ends on a successful save or when its source leaves. The `dc` rule from "Repeat save DC and modifier repeat saves" applies unchanged. Reason: a spell that never takes concentration can never lose it, so the flag there is an authoring error. Matching `duration: concentration` in stat blocks avoids a new asymmetry.
5. **No gate.** No new settings flag. No data uses the field, it defaults off, and a state without it behaves exactly as before, so old histories, refolds and hashes hold. The repeat roll follows `repeat_saves` and `end_of_turn_repeat_saves` like any `until_save`. With `repeat_saves` off, a `concentration: true` instance still ends on concentration loss and rolls the old DC 10 save, which covers conditions only. "SRD spell entries with repeat saves" decides whether converted SRD entries may run in that mode. Reason: a flag guards only behavior that old data can reach, and old data cannot reach this.
6. **Grouping.** The flag stays out of the group key (`source`, `source_ability`, ability, DC). Reason: by the rules a success ends the spell on that target, whatever duration form each part is written in. One spell's instances share one form, so a mixed group arises only from hand-written homebrew.
7. **Build slice and scope.** A new build ticket, "Build concentration-tied repeat saves", is blocked by "Build repeat saves" only. It edits the `UntilSave` shape and the held predicate, not the turn hooks that "Build repeat save timing" moves. It builds on the `UntilSave` shape as "Build repeat saves" merges it. Out of scope: converting SRD entries ("SRD spell entries with repeat saves"), the "up to 1 minute" cap, and the rule from decision 3. `concentration` ignores the cap today, so Hold Person, Hold Monster and Slow end only by a save or by concentration breaking, with no 10-round cutoff. The SRD conversion ticket should say so. Forecast: no baseline cell moves, because no data uses the field. The build regenerates only what the engine version bump requires, with `--threads 4` or lower, and diffs every cell. If a cell moves, the build names it.

**Build notes for "Build concentration-tied repeat saves".**

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Add `concentration: bool` to `Duration::UntilSave` with `#[serde(default, skip_serializing_if = "std::ops::Not::not")]`, so existing JSON and states round-trip unchanged.
- Add `Duration::held_by_concentration()` and use it in `end_held`, `holds_by_concentration`, `end_concentration_on_leaving`, the modifier test in `breaks_own_concentration` (`tactics.rs:708`) and the lethargic check. Leave its opponent-condition test (`tactics.rs:711`) unchanged. Grep for every other `Duration::Concentration` match and decide each one.
- Add the load refusal beside the `until_save` `dc` check. It walks every nested effect list of a spell entry with `concentration: false`, `on_end` included.
- Tests:
  - A Hold Person-style condition (`until_save`, `concentration: true`) ends when the caster fails a concentration save.
  - The same condition ends on a successful repeat save while the caster keeps concentrating.
  - Slow-style modifiers end together on a successful save and fire `on_end`.
  - Concentration loss ends tied modifiers and fires their `on_end`.
  - A caster that leaves ends its tied instances.
  - Tactics' `breaks_own_concentration` sees a tied modifier and a tied condition as held, and a plan that counted an untied condition on an opponent before still counts it.
  - A non-concentration spell entry with the flag is refused at load.
  - A stat block action with the flag loads.
  - A state without the field keeps its hash on refold.
  - With `repeat_saves` off, a tied condition rolls DC 10 and still ends on concentration loss.
- Docs: describe `until_save.concentration` in the schema doc comment. Add a line to the "Repeat save" term in `CONTEXT.md` and record the change in ADR 0005. In the spell-intake reference, say that a concentration spell whose text ends the spell on a successful repeat save uses `until_save` with `concentration: true`, that the repeat save rolls whenever `until_save` rolls (`settings.end_of_turn_repeat_saves` sets the turn hook, so this line names no timing of its own), and that other repeat triggers (Fear's line of sight, Dominate's damage) stay agent clauses. Add a CHANGELOG entry and bump the engine version.

## Handoff

- Branch `t3/spell-durations-concentration-auto`, SHA in the `wip:` commit that adds this section.
- Done: grilling (one round, all seven decisions), Resolution and build notes written, decision report written with its audit section. Council APPROVE in round 2 (last round 2): claude 8, gemini 9, gpt 9. No open problems. One minor declined (in the report).
- Left, in order: (1) step 5 gate: commit only, no question (the master's brief says commit every time); (2) skip CI (steps 6 and 7); (3) step 8: run the Timing close with `--slug spell-testing --ticket 055 --name 'Durations that end on concentration loss or a repeat save' --ticket-file <this file>`, set this ticket's `status: closed`, delete this Handoff section, commit `plan: resolve durations that end on concentration loss or a repeat save`, push without force; (4) return DONE to the master with Decision line and Surfaced `Build concentration-tied repeat saves | task | blocked by Build repeat saves`.
- Read first: this ticket's Resolution, then the report in `../assets/055-durations-end-on-concentration-or-repeat-save-report.md`. Do not edit map.md.
