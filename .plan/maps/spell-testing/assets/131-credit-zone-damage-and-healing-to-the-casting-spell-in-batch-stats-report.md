# 131 Credit zone damage and healing to the casting spell in batch stats: decision report

Engine 0.1.86, batch policy v17 (unchanged), no ADR (ADR 0020's per-cast note edited). Gate used: wayfinder-runner's (the repo defines no ticket loop); the master's overrides apply (commit without asking, no CI).

| Decision | Options | Choice | By | Verdict |
|---|---|---|---|---|
| How `tally_casts` finds the zone's spell | add a spell field to `EngineEvent`; parse the `zone` event message; look the zone up in `state.zones` | parse `ZONE <spell> (` from the `zone` event message. A new event field touches about 10 literal sites and the schema, and the zone may have ended by tally time. The engine test `a_zone_event_names_its_spell_first...` pins the prefix | implementer | approved round 3 |
| Where a credit span ends | until the next cast; until any non-party actor; whitelist of effect kinds; blacklist of action kinds | whitelist (`ZONE_EFFECT_KINDS`) of the kinds a zone's effect resolution emits, same actor as the zone source. An unlisted kind undercounts and shows; a blacklist miss would credit the caster's own attacks to the zone silently | implementer | approved round 3 |
| Zone span versus summon and current cast | span first; summon first | span first, and `current` is kept, so damage after the span falls back to the caster's cast | implementer | approved round 3 |
| Monster-borne zone | credit; ignore | ignore: the party-side filter already drops it | implementer | approved round 3 |
| Cast count | count a zone firing as a cast | no: `casts` stays the cast count, so `damage_per_cast` divides all zone firings by real casts | ticket text | approved round 3 |
| Version and baselines | policy bump; engine bump only | engine 0.1.86 only: reporting change, wins unchanged. Curve, panel and spell lift regenerated once | master brief | approved round 3 |
| Second `save` ends a zone span | keep the span to the next non-effect event; end at a second `save`; carry the zone id on events | end at a second `save`: a firing resolves against one creature, so a later save is another spell (a forced-move `enter` push) | round 2 council (gemini) | fixed, approved round 3 |

## Baseline result

Regenerated once. `curve.json` and `spell-panel.json` moved only `engine_version` (0.1.84 to 0.1.86). `spell-lift.json` moved `engine_version` and exactly 7 values, the spirit-guardians `damage_per_cast`, all 0.0 before: 27.72, 32.36, 109.58, 35.98, 38.33, 112.64, 97.55. No other spell-lift row moved. Full `cargo test --no-fail-fast`: 1069 pass, 0 fail, including the e2e test `a_real_zone_cast_is_credited_with_its_damage_per_cast`.

## Council

Round 1: claude APPROVE, minor (CHANGELOG wording), declined: true once baselines commit. Round 2: claude APPROVE 8, gemini DISAPPROVE 7 (e2e test unrun; forced-move `enter` span). Both fixed. Round 3: claude APPROVE 8, gemini APPROVE 9, no blocking problem. GPT seat skipped all rounds (Copilot credits 18).

Declined minor problems: the e2e test asserts `any` measured row above zero, not all rows (claude, round 3): a 6-fight panel can leave a row unmeasured or zero by chance, and the regenerated baseline shows all 7 above zero.
