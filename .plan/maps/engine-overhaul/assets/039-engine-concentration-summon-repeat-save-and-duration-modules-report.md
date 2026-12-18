# 039 engine.rs concentration, summon, repeat-save and duration modules: decision report

A pure move of four function clusters out of `bench-core/src/engine.rs` into child modules. Audit: APPROVE in round 1 (Claude seat, 9/10); no minor problems declined.

## Decisions

1. **Cluster membership.** The ticket's line numbers are at commit 1177f6e and had drifted, so each cluster was matched by function name against that commit's ranges. Choice (implementer):
   - `engine/concentration.rs`: `is_concentrating`, `break_concentration`, `end_held`, `holds_by_concentration`, `zone_engagement_changed`, `end_concentration_on_leaving`, `is_incapacitated_by_condition`, `cannot_concentrate`, `end_concentration`.
   - `engine/summoned.rs`: `summon_action`, `resolve_summon`, `tag_summon`, `vanish_summons`, `vanish`.
   - `engine/repeat_save.rs`: `record_repeat_damage`, `bind_repeat_dc`, `bind_escape_dc`, `roll_repeat_save`, `process_repeat_saves`, `RepeatGroup`, `grouped_repeat_saves`, `deal_repeat_damage`.
   - `engine/duration.rs`: `end_triggering_attack`, `take_modifiers`, `fire_on_end`, `fire_ended`, `end_of_turn`, `end_source_turn`, `start_of_turn`, `decrement_durations`, `round_length`, `expire_long_durations`, `tick_source_rounds`.
   - `ActionSection` and `repeat_ability` stay in `engine.rs`: the ticket's summon ranges do not cover them.
2. **Summon module name.** Options: `summon.rs` (the ticket's name), `summons.rs`, `summoned.rs`. Chosen by the implementer: `summoned.rs`, so `crate::summon` and the child module cannot be confused in `use` lines or greps.
3. **Visibility and wiring.** Private functions became `pub(super)`; `pub` and `pub(crate)` items kept theirs. `engine.rs` declares the modules and glob-imports them (`pub use concentration::*` because three of its functions are public API; `use duration::*`, `use repeat_save::*`, `use summoned::*` are private). Each child starts with `use super::*;`, as the existing children do. The sibling cycle `apply_damage` to `break_concentration` to `end_held` to `fire_on_end` to `resolve_effect` resolves through the parent's globs.
4. **Verification.** `git diff --color-moved=zebra`: only moved blocks, `mod`/`use` lines and visibility words. `cargo test -p bench-core --lib`: 1,059 passed, 2 ignored; `tests.rs` is untouched so names are unchanged. `--test calibration`: 7 passed; `-p bench --test cli`: 50 passed. `bench baseline check --spells`: 0 stale. `bench baseline verify --sample 12` over curve, panel and spells: 36 rows, none moved. No regen.
5. **Council.** Single-mode, Claude seat (sonnet): APPROVE, 9/10, round 1. It compared every removed line with every added line (visibility normalized): identical. Its one remark, block order not diffed, does not matter in Rust.
