---
id: 038
title: Repeat save DC and modifier repeat saves
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: true
---

## Question

Should a repeat save use the spell's DC instead of the hard-coded DC 10, and should a timed modifier with `until_save` get a repeat save? Surfaced by [Flat save bonuses on concentration and repeat saves](023-flat-save-bonuses-on-concentration-and-repeat-saves.md), which left both out of scope.

## Notes

- Skills: `domain-modeling`, `grilling`.
- The repeat save's hard-coded DC 10, and the missing repeat save for a timed modifier with `until_save`, both change mechanics, so they need their own gate. [Build flat save bonuses](037-build-flat-save-bonuses.md) adds flat bonuses to repeat saves but leaves the DC and the missing modifier repeat save alone.
- No file under `data/` uses `until_save` today.
- Decision report of the source ticket: [../assets/023-flat-save-bonuses-report.md](../assets/023-flat-save-bonuses-report.md).

## Resolution

Resolved in auto mode: the main thread wrote the questions and a grilling subagent decided them. Both answers are yes, behind a new `settings.repeat_saves`. A repeat save rolls against the DC of the save that landed the effect, and a timed modifier with `until_save` gets a repeat save too. Decision report: [../assets/038-repeat-save-dc-and-modifier-repeat-saves-report.md](../assets/038-repeat-save-dc-and-modifier-repeat-saves-report.md).

**Facts the decisions rest on.** `Duration::UntilSave { ability }` (`effect.rs:288`) stores no DC. `process_repeat_saves` (`engine.rs:2367`) runs at the start of the bearer's turn, reads only conditions, rolls once per instance against `let dc = 10`, and removes the condition on a success. `decrement_durations` keeps an `until_save` modifier forever. `bind_effect` fills a save's `dc: 0` with the caster's spell save DC before it resolves, so `resolve_save` (`engine.rs:838`) holds a concrete DC, but the `on_failure` effects it resolves through `resolve_effect` do not see it. No file under `data/` uses `until_save`. SRD entries such as Hold Person, Hold Monster, Slow and Sunburst put their repeat save in an agent clause.

**Decisions.**

1. **DC source.** `until_save` takes an optional `dc`. A written `dc` wins. Otherwise, when the condition or timed modifier lands as a direct element of a saving throw's `on_failure` list, the engine writes that save's resolved DC into the stored duration (the caster's spell save DC for `dc: 0`). The repeat save rolls against the stored `dc`. Reason: by the rules a repeat save uses the original DC. `bind_effect` knows `ctx.save_dc` only for a spell cast, while a monster action's save has no cast context. The resolved save is the one place where every DC, spell or monster, is concrete.
2. **Coverage rule.** Only a `condition` or `timed_modifier` that is a direct element of `on_failure` counts as under a save. The saving throw itself may sit in an area, an attack's `on_hit` or a Multiattack step. An `until_save` anywhere else, including a modifier's `on_end`, needs an explicit `dc`. Reason: the load check and the engine share one simple rule. Carrying a DC through `on_end` can be its own ticket if an entry needs it.
3. **Load refusal.** An `until_save` with no `dc` outside that rule is refused when a stat block or spell entry loads, with or without the setting, as a `triggering_attack` without a hit trigger is. The error names the fix: add a `dc`, or put the effect directly under a save's `on_failure`. A written `dc` of 0 or less is refused too. The check walks every nested effect list, `on_end` included, which `holds_triggering_attack` does not need to do. Reason: homebrew never gets a default. No data file uses `until_save`, so nothing in `data/` breaks. A user's own homebrew file with a bare `until_save` would stop loading until it adds a `dc`.
4. **Modifier repeat saves.** A timed modifier with `until_save` gets a repeat save at the same time and against the same stored DC as a condition. On a success it ends and its `on_end` effects fire, as for any other ending. Reason: today such a modifier never ends.
5. **One save per group.** With the setting on, the save-ended instances on one bearer that share `source`, `source_ability`, ability and DC roll one repeat save, and a success ends every member, conditions and modifiers alike. `ConditionInstance` gains `source_ability`, with a serde default and skipped when empty. The `Effect::Condition` arm of `resolve_effect` (`engine.rs:651`) copies it from `ConditionEffect.source_ability` (`effect.rs:277`), and only when `repeat_saves` is on, so a refold of an old save builds the same instances and keeps its hashes. `source_ability` is authored, not stamped by the engine, so an entry whose instances should share a save names its spell there. An instance with no `source_ability` rolls alone, as today. The order is fixed: groups run in order of their first member, conditions in list order and then modifiers in `active_modifiers` order. Every group rolls first. Then the members of each successful group are removed by identity, then the ended modifiers' `on_end` effects fire. Reason: by the rules a success ends the spell for that target, which is one save, not one per modifier. Two spells from one caster with the same ability and DC differ in `source_ability`, so they roll apart. A recast of the same spell by the same caster on the same target joins the earlier cast's group, and one success ends both. This is a known simplification: a concentration recast ends the first cast anyway, and the instances carry no cast id that could tell the casts apart. A ticket can add one if an entry needs it.
6. **Gate.** One new `EncounterSettings` bool, `repeat_saves`, covers the DC binding, modifier repeat saves and grouping, with the serde pattern of `round_durations`. `bench start` and batch encounters set it. Encounters saved before it leave it off and keep DC 10, condition-only and per-instance saves, so `undo`, `replay` and refolds stay unchanged. Reason: the three parts only make sense together, so one flag is enough.
7. **Missing DC with the setting on.** An instance stored with `until_save` and no `dc` (only reachable through `bench override` once decision 3 holds) rolls at DC 10, and the `repeat_save` event says "no DC recorded, DC 10". Reason: a hand edit is the DM's call, and dropping the instance would destroy state without a word.
8. **Scope.** Out of scope, each surfaced as its own ticket: repeat save timing (the engine rolls at the start of the bearer's turn, but nearly every SRD spell says "at the end of each of its turns"), a duration that ends both on concentration loss and on a successful repeat save (Hold Person needs both before it can drop its agent clause), and converting SRD entries to `until_save`. The timing ticket should get its own settings flag, not reuse `repeat_saves`, because moving the roll changes recorded histories on its own. The batch policy needs no change: it doesn't read `until_save`. The forecast is that no baseline cell moves, because no data file uses `until_save`. The build regenerates only what the engine version bump requires (with `--threads 4` or lower) and diffs every cell. If a cell moves, the build names it.
9. **Sequencing.** The build is blocked by [Build flat save bonuses](037-build-flat-save-bonuses.md), because both edit `process_repeat_saves`. The repeat save then reads the same save modifier as a spell save, flat bonuses included.

**Build notes for "Build repeat saves".**

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Add `dc: Option<i32>` to `Duration::UntilSave` with `#[serde(default, skip_serializing_if = "Option::is_none")]` so existing JSON and states round-trip unchanged. Add `source_ability` to `ConditionInstance` the same way. In the `Effect::Condition` arm (`engine.rs:651`), copy `condition.source_ability` into the instance only when `settings.repeat_saves` is on; leave it `None` otherwise.
- In `resolve_save`, when `settings.repeat_saves` is on, write `save.dc` into each direct `on_failure` condition or timed modifier whose duration is `until_save` with no `dc` before it resolves.
- Add a load check beside `holds_triggering_attack` that walks every nested effect list, `on_end` included, and refuses an uncovered `until_save` with no `dc` and any `until_save` with `dc <= 0`.
- In `process_repeat_saves`, with the setting on, collect `until_save` conditions on the bearer (list order) and then `until_save` modifiers borne by it (`active_modifiers` order). Group instances that have a `source_ability` by `source`, `source_ability`, ability and `dc`; an instance with no `source_ability` is its own group. Roll one save per group in order of first member. After all rolls, remove the members of successful groups by identity, then fire the ended modifiers' `on_end` effects. Keep the old body unchanged for the setting off.
- Tests: the same seed with the setting off reproduces DC 10, condition-only, per-instance saves; with it on, a condition under a `dc: 0` spell save rolls against the caster's spell save DC; an `until_save` modifier ends on a success and fires `on_end`; two instances from one save roll once; two spells from one caster with the same ability and DC (different `source_ability`) roll separately; a bare `until_save` is refused at load with the setting on and off; `dc: 0` and a bare `until_save` inside an `on_end` are refused; a refold of a state saved with the setting off keeps its hash; an overridden instance with no `dc` logs the DC 10 note.
- Docs: add a "Repeat save" term to `CONTEXT.md`, record the change in ADR 0005, describe `until_save.dc` in the schema doc comment and the spell-intake reference, add a CHANGELOG entry and bump the engine version.

## Handoff

Branch `t3/repeat-save-dc-auto-mode`. Resolution drafted above (grilling done, 11 decisions by grilling subagent). Draft report: `../assets/038-repeat-save-dc-and-modifier-repeat-saves-report.md` (fill AUDIT_PLACEHOLDER). Last audit round: 1. Next round: 2 of 5.

Seat verdicts round 1: gpt APPROVE 9 (no problems). claude DISAPPROVE 6. gemini DISAPPROVE 7.

Ledger:
1. claude, blocking: grouping by `source` lumps two spells from one caster. Status: rebut. The key already has `source_ability` (decision 5), which names the spell. Send rebuttal to claude seat.
2. claude, minor: test for two spells one caster. Fixed (test added to build notes).
3. gemini, blocking: setting `ConditionInstance.source_ability` must happen only with `repeat_saves` on, or refolds of old saves change hashes. Fix: say so in decision 5 and build notes.
4. gemini, blocking: no evidence `ConditionEffect` has `source_ability`. Fix: cite `effect.rs` `ConditionEffect.source_ability` (~line 277) and name the `Effect::Condition` arm, `engine.rs:656`, where it is copied.
5. gemini, minor: refuse `until_save.dc <= 0` at load. Fix.
6. gemini, minor: group order and removal unspecified. Fix: groups in order of first member (conditions in list order, then modifiers in `active_modifiers` order); roll all, then remove members by identity, then fire `on_end`.
7. gemini, minor: load check must walk `on_end`, unlike `holds_triggering_attack`. Fix.
8. gemini, minor: decision 1 rationale; `bind_effect` knows `ctx.save_dc` for spells. Reword: monster action saves have no cast context; the save is where every DC is concrete.

Read first: this ticket, the draft report. Then dispatch round 2 to claude and gemini with their rows and changed hunks; gpt confirms after fixes.
