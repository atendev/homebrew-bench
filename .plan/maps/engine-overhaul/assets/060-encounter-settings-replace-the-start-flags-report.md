# 060 Encounter settings replace the start flags: decision report

**Decision 1: where the eleven flags live.** `StartSpec` now holds one `settings: EncounterSettings` and `encounter::setup` copies it into the state (`settings: spec.settings`). The implementer chose this over a second struct because `EncounterSettings` already is the saved shape.

**Decision 2: `current()` versus `default()`.** `EncounterSettings::current()` is the one list of the rules `bench start` and batch run under: every flag on, engine dice, unspecified lighting. `default()` stays the legacy set (all flags off), which saves from before the flags existed refold under. A new rule flag now turns on in `current()` only. Call sites override just what differs (`lighting` in batch, `pc_dice` and `lighting` in the CLI) with `..EncounterSettings::current()`.

**Decision 3: `Copy`.** `EncounterSettings` derives `Copy` (every field is `Copy`), so `setup(&StartSpec)` reads it without a clone. Implementer's choice.

**Decision 4: test specs.** Test specs that wrote the nine `true`s now use `current()`. The legendary test, which wrote all nine `false`s, uses `default()`. `live/tests/lighting.rs` imports `Lighting` itself, since `live.rs` no longer does.

**Decision 5: new test.** `current_settings_turn_every_rule_flag_on_and_default_is_the_legacy_set` fails when a flag is added to the struct but left off in `current()`. It counts serialized keys, so it also forces a deliberate update when a flag is added.

**Evidence.** Equality pass with the release binary before and after, `--fights 1 --threads 4 --full`: `curve`, `spell-panel` and `spell-lift` byte-identical (4463753, 1995541, 229664 bytes). Full `cargo test`: all green, including `saved_states` replay tests on the committed saves. No baseline regen, no engine file touched, no `RULES_EPOCH` bump (no fight outcome moved).

**Audit.** Single Claude seat (sonnet), round 1: APPROVE 9/10. Council gemini and gpt seats were not dispatched (single-mode, to keep the child cheap). Three minor problems declined: inline `crate::effect::Lighting::Unspecified` in `current()` (matches the file's `crate::effect::Lighting` style at the field), the key-counting test being a bit clever (kept on purpose, see decision 5), and the doc comment length (it records why `default()` is legacy).
