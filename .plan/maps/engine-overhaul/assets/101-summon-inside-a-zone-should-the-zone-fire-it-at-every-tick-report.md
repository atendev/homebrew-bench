# 101 Summon inside a zone: decision report

## What the engine does today
`zone::fire_picked` resolves the zone's inner effect once per member, per moment, per turn (the once-per-turn `zone_fired` record, ADR 0025). The summoner is the zone's source. A summon inside a zone therefore fires once per member's own firing: a zone with three members and `on: [end_turn]` summons `count` creatures each time a member ends its turn, so the count follows the roster, not the cast. It never fires at the cast unless `appear` is listed. Pinned in `engine/tests/zone_summon.rs`.

## Decisions
1. **Is "every tick" intended?** Question: should a summon inside a zone fire per member firing? Options: keep, refuse at load, or fire once per cast. Choice (implementer, from the code, ADR 0025 and ADR 0026): today's behavior is an accident of ticket 057 making the walkers visit zones, not a designed rule. ADR 0026 lists where a summon may sit (effects, attack hit, failed save, area, timed modifier end); a zone is not in it, and no 5e spell summons from an aura each turn. Recommended rules change: the loader refuses a summon inside a zone (ADR 0026 amendment). Not made here: it is a rules change.
2. **Epoch and regen.** The refusal moves no fight outcome of any committed row (none holds a zone summon), so `RULES_EPOCH` would not bump and the regen budget is zero. Left to the surfaced ticket to confirm with a `bench baseline status`.
3. **Defect found and fixed.** `cast.rs` sends a zone to `zone::register` before the `tag_summon` branch, so a zone's summon never got the spell id. Concentration loss and per-cast credit (ADR 0026) therefore missed it, contrary to decision 2 of the 057 report. `register` now tags the zone's inner effect. This is a bug fix, not a rules change: no committed entry holds a zone summon, so no row moves. Pinned by `a_zone_summon_carries_its_spell_and_vanishes_when_concentration_ends`, which failed before the fix.

## Surfaced
- Refuse a summon inside a zone at load (ADR 0026 amendment): task, no blockers.

## Checks
Lib and workspace tests pass. No data file or row touched; curve, panel and spells tables unaffected (tagging a non-summon effect is a no-op).

## Audit
Two-seat council (claude, gemini; gpt out of quota), round 1: APPROVE. claude 8, gemini 10 (first Gemini run hung and was retried once, not a round). Declined, minor: the `while` loop in the fire-count test can skip the intermediate count check; `>= 1` in the tag test is loose (it failed before the fix); the "no committed row holds a zone summon" claim was unverifiable from the diff (checked with jq over data/: no hit).
