# 131 Credit zone damage and healing to the casting spell in batch stats: decision report

Engine 0.1.86, batch policy v17 (unchanged), no ADR (ADR 0020's per-cast note edited). Gate used: wayfinder-runner's (the repo defines no ticket loop); the master's overrides apply (commit without asking, no CI).

| Decision | Options | Choice | By | Verdict |
|---|---|---|---|---|
| How `tally_casts` finds the zone's spell | add a spell field to `EngineEvent`; parse the `zone` event message; look the zone up in `state.zones` | parse `ZONE <spell> (` from the `zone` event message. A new event field touches about 10 literal sites and the schema, and the zone may have ended by tally time. The engine test `a_zone_event_names_its_spell_first...` pins the prefix | implementer | pending audit |
| Where a credit span ends | until the next cast; until any non-party actor; whitelist of effect kinds; blacklist of action kinds | whitelist (`ZONE_EFFECT_KINDS`) of the kinds a zone's effect resolution emits, same actor as the zone source. An unlisted kind undercounts and shows; a blacklist miss would credit the caster's own attacks to the zone silently | implementer | pending audit |
| Zone span versus summon and current cast | span first; summon first | span first, and `current` is kept, so damage after the span falls back to the caster's cast | implementer | pending audit |
| Monster-borne zone | credit; ignore | ignore: the party-side filter already drops it | implementer | pending audit |
| Cast count | count a zone firing as a cast | no: `casts` stays the cast count, so `damage_per_cast` divides all zone firings by real casts | ticket text | pending audit |
| Version and baselines | policy bump; engine bump only | engine 0.1.86 only: reporting change, wins unchanged. Curve, panel and spell lift regenerate once, after the audit | master brief | - |
