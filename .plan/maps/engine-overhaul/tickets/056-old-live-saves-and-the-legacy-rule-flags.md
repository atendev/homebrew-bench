---
id: 056
title: Old live saves and the legacy rule flags
type: grilling
mode: HITL
status: closed
blocked_by: [018]
---

## Question

Every rule change so far added a boolean to `EncounterSettings` and an `if new { } else { old }` branch, so that an old live save replays under the rules it was played with. There are nine such booleans and about 42 branch sites. Batch sets every one to `true`, so the old branches exist only for old saves. What should happen to old saves?

1. **Keep all of them replayable.** Collapse the nine booleans into one ordered level, so a new rule costs one comparison. No behavior changes.
2. **A cut-off.** The engine refuses a save older than a chosen version with a clear message, and the old branches are deleted.
3. **Upgrade on load.** An old save is migrated to current rules. It then no longer replays to its recorded hashes.

Also decide the version rule for saves. Twelve tests load committed 0.1.x saves with `VersionCheck::Require` (`store.rs:151`), and all twelve go red at the first 0.2.0 release.

Recommended: option 1 now, because it is safe and cuts the cost of every later rule. Revisit a cut-off when a 0.2.0 is planned.

## Done when

- [ ] The choice among 1, 2 and 3 is recorded, with the cut-off version if there is one.
- [ ] The version rule for loading a save is recorded (what a minor bump does).
- [ ] The save-side level has a name that is not "rules epoch". ADR 0033 uses that name for reference data.
- [ ] The Resolution says which ADRs change (0002, 0005, 0007) and confirms the scope of [Retire the legacy rule branches](061-retire-the-legacy-rule-branches.md).

## Notes

- Skills: `grilling`, `domain-modeling`.
- Sources: Q7 (third fix), quality audit section 6 question 3, the "latent" tests item. Conflict C12 in [merge notes](../assets/merge-notes.md).
- The nine flags (`encounter.rs:276-330`): `reaction_windows`, `spell_cast_windows`, `teleport_near`, `long_durations`, `round_durations`, `flat_save_bonuses`, `repeat_saves`, `end_of_turn_repeat_saves`, `delayed_effects`.
- Branch sites: engine.rs 27, encounter.rs 6, engine/zone.rs 5, tactics.rs 2, live.rs 1, engine/delayed.rs 1.
- `CONTEXT.md` describes several terms as "with `settings.x` on". Its wording follows this decision.

## Resolution

**Choice: option 1. All saves stay replayable, and the nine booleans collapse into one ordered value, the rules vintage. No cut-off is planned.** A later cut-off would be its own decision. It would be named by a vintage ("refuse saves below `RoundDurations`"), never by a crate version. Option 3 is rejected because `game_hash` serializes the settings, so every recorded hash would break. Option 2 is rejected because it saves about 29 small branches and refuses saves that users may still be finishing.

Evidence, measured at 8b8a614 (details in [the report](../assets/056-old-live-saves-and-the-legacy-rule-flags-report.md)):

- **The flags form a strict chain.** Each one reached `main` in its own release, and `bench start` set it true from its first `main` commit: `reaction_windows` 0.1.5, `spell_cast_windows` 0.1.28, `teleport_near` 0.1.34, `long_durations` 0.1.35, `round_durations` 0.1.47, `flat_save_bonuses` 0.1.55, `repeat_saves` 0.1.57, `end_of_turn_repeat_saves` 0.1.59, `delayed_effects` 0.1.60. So every save a released engine wrote holds a prefix of the chain, and the collapse loses nothing. All nine committed saves in `bench-core/tests/data` are prefixes.
- **Hashes.** `game_hash` (`encounter.rs:665`) and the tamper check (`store.rs:175`) hash the settings in their serialized form. The wire form therefore cannot change.

### Decisions

1. **Name: rules vintage.** It is the save-side marker of which live rules an encounter is played under. The type is `RulesVintage` and the field is `settings.rules_vintage`. Each variant is named after the rule its step adds: `Original`, `ReactionWindows`, `SpellCastWindows`, `TeleportNear`, `LongDurations`, `RoundDurations`, `FlatSaveBonuses`, `RepeatSaves`, `EndOfTurnRepeatSaves`, `DelayedEffects`. `RulesVintage::CURRENT` is the last variant. Rejected names: "rules epoch" (ADR 0033), "rules level" ("level" is the D&D word for party, spell and cast levels), "rules revision" (it sits next to "rules version", which CONTEXT.md avoids under Ruleset), and "rules generation" (the word clashes with baseline `generate`).
2. **Wire form unchanged.** In memory, the setting is one enum. On disk, a save keeps the existing bool keys, written true for every step up to its vintage and left out above it, so every existing save serializes byte for byte as before. A custom serde impl reads the vintage from the keys. At load, a set of keys that is not a prefix of the chain is refused as `state_tampered`, because no engine ever wrote one. Missing keys read as `Original`, which is also `Default`.
3. **Version rule for loading a save.** A save loads when its engine version is not newer than the running engine's version, compared as semver. A version bump, minor or major, refuses nothing by itself. A save from a newer engine is refused with `engine_version_mismatch` naming both versions. If either version has fewer than two parts, the save loads only on an exact match, as today. `replay` keeps `VersionCheck::Ignore`. The rule is a pure function, `loadable(recorded, running) -> bool`, that `store::load` calls with `ENGINE_VERSION`. It replaces `compatible`, whose doc comment ("same minor and patch") is wrong today.
4. **Rule for future rule changes.** A change that can alter a live encounter's outcomes adds one vintage step in the same commit: a variant, its key and its comparisons. `bench start` and batch run `RulesVintage::CURRENT`. When batch outcomes move, the same commit also bumps `RULES_EPOCH`. The two are independent: the vintage protects replays of saves, and the epoch protects reference rows.
5. **Tests.** A test that toggled one flag now sets a vintage. "Off" is the step just before the rule and "on" is the rule's own step, so the earlier rules come on with it. Any expected value that moves is re-derived, and the build report explains it. Batch always ran every rule, so no table moves. No test-only per-flag override is added.

### Documents

- **New ADR 0034, "Live saves keep their rules vintage".** It records the chain, the wire form, the version rule, the future-rule rule, and the rejected cut-off and upgrade options.
- **ADR 0002.** Replace the consequence "Encounter files record the engine version, because users update binaries between sessions." with: "Encounter files record the engine version and the rules vintage, because users update binaries between sessions. A save loads on any engine at least as new as the one that wrote it, and runs under its own rules vintage (ADR 0034)."
- **ADR 0007.** Replace the "Version caveat" paragraph with: "Version caveat. A seed fixes the dice stream, and a save's rules vintage fixes which rules run on it, so a save replays to its recorded hashes on any later engine (ADR 0034). `bench replay` still warns when the recorded engine version differs from the running one and proceeds. A divergence then means a rule change skipped its vintage step, or the encounter came from a newer engine." Change the consequence "cannot vouch for outcomes across engine versions" to "vouches for outcomes across engine versions only as far as every rule change added its vintage step".
- **ADRs 0005, 0018 and 0019, gate wording only.** "With `settings.x` true" becomes "From the `X` rules vintage on". The considered-option text in 0019 ("Reusing `settings.reaction_windows`") stays as history. ADR 0018 line 10 and ADR 0019 line 20 are the gate bullets. ADR 0005 lines 24, 25, 29, 30, 31 and 33 each name a flag. The ticket listed only 0002, 0005 and 0007, and missed 0018 and 0019.
- **ADR 0033 is unchanged.**
- **AGENTS.md.** Next to the `RULES_EPOCH` bullet, add: "A change that can alter a live encounter's outcomes also adds a rules vintage step in the same commit (ADR 0034). It bumps `RULES_EPOCH` as well when batch outcomes move." This goes beyond the documents the ticket listed, so the build report says so.

### CONTEXT.md wording

Add, after **Rules epoch**:

> **Rules vintage**:
> The step in the engine's chain of live-rule changes that a live encounter runs under. `bench start` records the newest; batch always runs the newest. A save replays under its own vintage on any later engine. Each step is named after the rule it adds.
> _Avoid_: Rules epoch (that is reference data), rules level, rules version, legacy flags

Reword these terms (the build ticket applies them):

- **Round duration**: "With `settings.round_durations` on, it ends…" becomes "From the `RoundDurations` rules vintage on, it ends…". "Saves from before the setting keep the per-turn decrement." becomes "Older vintages keep the per-turn decrement."
- **Delayed effect**: "With `settings.delayed_effects` on, the engine queues…" becomes "From the `DelayedEffects` rules vintage on, the engine queues…".
- **Repeat save**: "With `settings.end_of_turn_repeat_saves` on" becomes "From the `EndOfTurnRepeatSaves` rules vintage on". "saves from before that setting" becomes "older vintages". "With `settings.repeat_saves` on" becomes "From the `RepeatSaves` rules vintage on". "Saves from before the setting roll DC 10" becomes "Older vintages roll DC 10".
- **Repeat-save damage**: "is read with `settings.repeat_saves`" becomes "is read from the `RepeatSaves` rules vintage on".

### Scope of [Retire the legacy rule branches](061-retire-the-legacy-rule-branches.md): confirmed, with corrections

- Its first Done-when reads: "The nine booleans become one `RulesVintage` in `settings.rules_vintage`, as ticket 056 decided, and every save serializes byte for byte as before."
- Read sites at 8b8a614: 29 in production code, namely `engine.rs` 20, `engine/zone.rs` 4, `tactics.rs` 2, `encounter.rs` 1, `store.rs` 1 and `cast_card.rs` 1. `live.rs` and `engine/delayed.rs` have none (only doc comments and tests). Construction sites: `bench/src/main.rs:729`, `pre_cast.rs:440`, `batch.rs:856`, and the spec copy at `encounter.rs:859`, whose start spec also carries the nine fields. About 45 test sites assign a single flag.
- The save-loading tests have moved since 1177f6e. Today there are 11 `VersionCheck::Require` calls on committed saves (`live.rs` 10, `engine.rs:8173`).
- Add these tests: every committed save loads, re-hashes and replays to its recorded hashes. A key set that is not a prefix is refused as `state_tampered`. `loadable` is unit-tested, with each pair given as (recorded, running). These are true: ("0.1.4", "0.2.0"), ("0.1.85", "0.1.86"), ("0.1.86", "0.1.86"), ("1.0.0", "1.2.0") and ("garbage", "garbage"). These are false: ("0.2.0", "0.1.86"), ("0.1.87", "0.1.86"), ("1.0.0", "0.9.0") and ("garbage", "0.1.86"). One integration test loads a committed 0.1.x save through `load`, so the wiring to `ENGINE_VERSION` is covered. Both a current and an old save go through a step command.
- Also fix two stale doc comments: the `reaction_windows` comment (`encounter.rs:288`), which says batch leaves it off, and the `store::compatible` comment.
- Documents: ADR 0034 (new), ADRs 0002, 0005, 0007, 0018 and 0019, CONTEXT.md, and AGENTS.md, all with the wording above.
- No `RULES_EPOCH` bump and no regen. The equality pass on all three tables must be byte-identical.
- No new ticket is needed.

Timing: wall 5m, active 5m, user 0s, wait 0s, blocked 0s | grill 4m, audit 34s (1 round) | tools 43 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 134k | cost $2.32 opus-5-5 + $0.12 sonnet-5-5 + $0.01 haiku-5-5
