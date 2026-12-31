# Live saves keep their rules vintage

Every live-rule change used to add a boolean to `EncounterSettings` and an `if new { } else { old }` branch, so that an old save replays under the rules it was played with. Nine booleans and about 30 read sites had piled up. Ticket 056 of the engine-overhaul map decided what to do with them; ticket 061 built it.

## Decisions

- **Keep every save replayable.** The nine booleans collapse into one ordered value, `RulesVintage`, in `settings.rules_vintage`: `Original`, `ReactionWindows`, `SpellCastWindows`, `TeleportNear`, `LongDurations`, `RoundDurations`, `FlatSaveBonuses`, `RepeatSaves`, `EndOfTurnRepeatSaves`, `DelayedEffects`, then `DeathSaveTurns` (ticket 112) and `NestedBinding` (ticket 103). Later steps are `DamageRepeatSaves`, `DamageEvents`, `Departures`, `Dodge` (ticket 193), `SaveImmunity`, `FearApproach` (ticket 219), `TypedUpcast` (ticket 134), `AddOverrideWindows` (ticket 224), `RemoveWindows` (ticket 227), `HeldSpeedZero` (ticket 194) and `PreCastSummons` (spell-testing ticket 251), `SightTargeting` (spell-testing ticket 266) and `UnawareTargets` (spell-testing ticket 276). Each step is named after the rule it adds and includes every step before it. `RulesVintage::CURRENT` is the last. The flags were a strict chain: each reached `main` in its own release and `bench start` set it from its first commit, so every save a released engine wrote holds a prefix of the chain and the collapse loses nothing.
- **The wire form is unchanged.** `game_hash` and the tamper check hash the settings as serialized, so a save keeps its bool keys: true for every step up to its vintage, left out above it. A custom serde form (`try_from`/`into` a wire struct) reads the vintage from the keys. Missing keys read as `Original`, also the `Default`. A key set that is not a prefix of the chain is refused as `state_tampered`, because no engine ever wrote one.
- **The version rule for loading.** A save loads when its engine version is not newer than the running engine's, compared as semver. A minor or major bump refuses nothing by itself. A save from a newer engine is refused with `engine_version_mismatch` naming both versions. A version with fewer than two numeric parts loads only on an exact match. `replay` keeps `VersionCheck::Ignore`. The rule is the pure function `store::loadable(recorded, running)`.
- **Future rule changes.** A change that can alter a live encounter's outcomes adds one vintage step in the same commit: a variant, its key in the wire form and its comparisons. `bench start` and batch run `RulesVintage::CURRENT`. When batch outcomes move, the same commit also bumps `RULES_EPOCH` (ADR 0033). The two are independent: the vintage protects replays of saves, the epoch protects reference rows.
- **Tests.** A test that toggled one flag sets a vintage. "Off" is the step just before the rule and "on" is the rule's own step, so the earlier rules come on with it. No per-flag test override exists.

## Considered and rejected

- **A cut-off.** Refuse saves older than a chosen version and delete the old branches. It saves about 29 small branches and refuses saves that users may still be finishing. A later cut-off would be named by a vintage ("refuse saves below `RoundDurations`"), never by a crate version.
- **Upgrade on load.** Migrate an old save to current rules. `game_hash` serializes the settings, so every recorded hash would break.
- **Names.** "Rules epoch" is ADR 0033's reference-data counter. "Rules level" clashes with the D&D level. "Rules revision" sits next to "rules version", which CONTEXT.md avoids. "Rules generation" clashes with baseline `generate`.

## Accepted divergences

Four committed saves replay to a divergence at a pinned command, and no vintage step covers them: `engine-0.1.5-state.json` at command 2 and `engine-0.1.6-state.json` at command 4 (the Haste cast grants an extra action), `engine-0.1.45-sleep-state.json` at command 1 (the Sleep expiry event) and `pre-srd-clauses.json` at command 5 (SRD clause text on cast). Ticket 107 decided to accept them. The rules changed before the chain existed or without a step, so every save written since, at `RulesVintage::CURRENT`, already holds the new rule. These rules never had a flag, so a step would need new legacy branches to keep the old behaviour, and it would make current-vintage saves replay under that old behaviour, which changes what they compute. The four saves still load, pass the tamper check, re-serialize to the same JSON and refuse nothing; only `replay` reports the divergence, and `saved_states.rs` pins each command.

Ticket 221 of the spell-testing map added one of form, not of rules. Engines 0.1.115 to 0.1.120 saved `magical: true` for every magical instance; a stat block ability marked `magical_effect` now saves `"other"`, and a spell still saves `true`. A save from those engines that used such an ability loads and passes the tamper check, but `replay` reports a divergence where the instance is made, and its old `true` reads as a spell's.

## Consequences

- A rule change that skips its vintage step shows as a replay divergence on an old save. The committed saves in `bench-core/tests/data` are the canary. Some of them already diverge on rule changes that never had a step (the Haste cast, the Sleep expiry event, SRD clause text); their expected first divergence is pinned in the tests.
- Wording in ADRs 0002, 0005, 0007, 0012, 0018, 0019, 0025 and 0032 names the vintage in place of the old `settings.x` flags. The considered-option text in ADR 0019 stays as history.
