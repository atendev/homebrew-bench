---
id: 221
title: Tidy how magic is carried
type: task
mode: AFK
blocked_by: []
claimed_by: wfm-spell-testing-master-1798449536
claimed_at: 2026-12-28T10:47:52Z
---

## Question

Clean up how Magic Resistance (216) carries "this effect is magical", with no change in behaviour. From the thermo-nuclear review of batch 18:

1. Store `Magic` itself on a condition or modifier, skipped when none, instead of `Option<bool>` plus `source_spell`. This removes `stored_magic` and the guess in `engine/repeat_save.rs`. Older saves must still load.
2. Pass one "who and what is being scored" value through the planner instead of a separate `magic` parameter (`Footing`, `BuffOutlook`, `tactics/value.rs`).
3. Share one "magic of this zone" function between `tactics/zone.rs` and `engine/zone.rs`.
4. Have the code that builds the repeat ability state its magic, replacing the `"repeat"` id special case in `effect.rs` and the override in `engine/action.rs`.
5. Set magic only where it changes, so `in_resolution` no longer takes `state.magic` back.
6. Move the `stat_block.rs` tests to `stat_block/tests.rs`.

## Notes

- Skills: `codebase-design`, `code-review`.
- No vintage step or epoch bump is expected. Run `bench baseline verify --sample 40 --threads 4`.

## Resolution

<Filled in at close: the decision and the reason for it.>
