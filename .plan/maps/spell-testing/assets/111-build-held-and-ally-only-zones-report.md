# 111 Build held and ally-only zones: decision report

Branch `t3/build-held-ally-only-zones-2`. Auto mode, no grilling. Decisions made by the implementer (main thread) unless noted.

## Decisions

1. **Where the hold count lives.** Options: a counter on the zone, or tag each condition the zone applies. Chose a tag, `ConditionInstance.zone: Option<String>`, and count living creatures carrying it (`holders()`). This gives "wherever they are", "ends with the condition" and "dies" for free. `end_zone` clears the tags, so a condition that outlives the zone no longer holds anything, and a reused zone id is not held by an old tag.
2. **Repeat-save ordering.** A repeat save for a condition tagged by a held zone writes the once-per-turn record (080) for that creature and spell, pass or fail. Only held zones write it. A zone without `hold` is unchanged, so no existing behaviour moves.
3. **Held creature's own moment.** When a creature fails its repeat save, the zone's `start_turn` logs `zone_hold` rather than `zone_skip`, because the hold check runs first. Same effect (nothing happens); the log names the stronger reason. Test pins it.
4. **Ally-only aura.** `spares: opponents` on an aura reads the bearer's engaged allies, never the bearer, capped by the area's size-class count, with no fill. Placed zones filter by side at cast, repick and the `zone` command (`spares_side`).
5. **Planner.** `zone_repick` for an ally-only zone returns the current roster. The ally planner belongs to a later ticket. Recorded as a known limit in ADR 0025 and the intake bullet.
6. **Loader checks.** `hold` below 1, on an aura, or on a zone whose effect cannot apply a condition is refused. `spares: opponents` is refused unless the effect holds something for an ally (`holds_for_ally`: heal, temp HP, or a beneficial timed modifier).
7. **Council round 1 fix (claude seat, blocking).** `holds_for_ally` treated `ModifierChange::None` as beneficial, but reactions `none` is a penalty (Slow). Now `None` counts only on `extra_action` and `see_invisible`; `Set(n)` counts only on `armor_class`. Loader tests added for both. Seat's minor problem about `Set` on other targets fixed by the same change.
8. **Council round 1 (claude seat, blocking: tests unevidenced).** Rebutted: the seat read a stale handoff note. `cargo test -p bench-core --lib` passes 917, the other crates pass.

## Docs
ADR 0025 subsection "Held zones and ally-only zones"; CONTEXT.md "Held zone" and "Ally-only zone"; one bullet in `references/spell-intake.md`.

## Audit
Council, auto mode, two seats planned (claude, gemini; gpt skipped: Copilot credits 18 <= 20).
- Round 1: claude DISAPPROVE 6 (problems 7 and 8 above). The gemini seat hung over 10 minutes with no reply and was cancelled, per the master's instruction; it counts as skipped.
- Round 2: claude APPROVE 8 (single seat). Two minor problems. (a) The ticket's Handoff section is stale: deleted at close. (b) The dead-creature case in the grip test ran on a rebuilt state: fixed (commit `tests: dead creature case runs on one encounter`); the test now clears the once-per-turn record so the hold alone is what it proves. Declined minor problems: none.

## Surfaced
None.
