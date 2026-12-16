---
id: 056
title: Old live saves and the legacy rule flags
type: grilling
mode: HITL
status: open
blocked_by: [018]
claimed: false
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

