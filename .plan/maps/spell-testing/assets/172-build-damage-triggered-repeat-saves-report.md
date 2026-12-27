# 172 Build damage-triggered repeat saves: decision report

Built 122's design as written. Gates used: wayfinder-runner council audit. Skipped: commit question and CI (master's brief).

## Build decisions (implementer)

| Question | Options | Choice |
|---|---|---|
| "A save's own damage" | the save's `damage` list; also damage elements inside `on_failure` | The `damage` list, as 122 worded it. No entry puts a damage element beside an `on_damage` condition |
| Which `on_failure` elements do the group refusals and damage-first ordering read? | direct only; nested too | Direct only, the rule `repeat_damage` and `save_count` already use. A nested `until_save` loads only with a written `dc` |
| Mixed-group key | `source_ability` and ability; also `dc` | `source_ability` and ability, as the ticket says |
| Where does the turn-end skip apply? | current vintage only; every vintage | Every vintage, so an older save never rolls a damage-only instance |
| Hook order | before or after the summon hook | After concentration, before summons |
| Version | keep; bump | 0.1.92, as earlier engine builds did. No epoch bump, no policy bump |

## Evidence

- `cargo test -p bench-core -p bench`: passed (1209 lib tests before the last test edit; the 12 new tests passed after it).
- Before regen, `bench baseline status --spells` named 9 of 539 spell rows stale, all `hideous-laughter`. Curve and panel were current. After `scripts/regen.sh generate --spells`, 0 stale.
- Hideous Laughter win lift by party level 1, 3, 5, 7: 0.095, 0.088, 0.108, 0.000 before; 0.013, 0.067, 0.020, -0.012 after. The other five levels move by 0.007 or less.

## Audit

Single mode, Claude seat (haiku). Gemini and GPT have no quota (master's brief). COUNCIL APPROVE, round 2, claude 8.

- Round 1, APPROVE 8: the round-trip test did not set the new keys (fixed).
- Declined: an `on_damage` element nested in `choose_one` inside `on_failure` gets no save-level refusal or damage-first ordering. Such an element needs a written `dc`, sits outside the save's group as for `repeat_damage`, and no entry does it.
