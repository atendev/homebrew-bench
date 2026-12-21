# 059 Structured engine events and plan kinds: decision report

Branch `t3/structured-engine-events-plan-kinds-2` (picked up from `7faebbd6`). Moves no numbers; no regen.

## Decisions

1. **Where do the facts live?** Options: parse the log text harder, or add fields to `EngineEvent`. Chose fields: `amount` (heal HP), `source_spell`, `cast_id`, all optional and skipped when empty; log text unchanged (ADR 0006). Made by the implementer.
2. **How a zone's firing is credited.** Options: keep the hand-kept `ZONE_EFFECT_KINDS` list in batch, or have the engine mark the firing's events. Chose the engine: `credit_firing` in `engine/zone.rs` stamps `source_spell` and `cast_id` on the events a firing resolves from the zone source. It stops at a second save, a cast, a repeat, and any `zone*` event, which reproduces where the old list-driven chain ended. Implementer; the `zone*` stop was added after the council's round 1.
3. **`Plan.kind: PlanKind`.** Strike, Heal, Revive, Fill, Zone, Summon, Command, Modifier, Teleport, Repeat. `pick_best` matches on kind, not on the reason prefix. Implementer.
4. **`PlanKind::Fill` reproduces an old bug on purpose.** Old `pick_best` used `reason.starts_with("heals"/"revives")`. A multi-target heal or revive (cap > 1) has a `fill_note` prefix, so it never matched and was never held to the heal rules. Giving it `Heal`/`Revive` moved the curve and panel (first proof failed). Chose a `Fill` kind that `pick_best` ignores, so numbers hold. The behaviour is surfaced as a separate rule-change ticket (RULES_EPOCH bump and regen). Implementer.
5. **`REPEAT_ABILITY_ID` const** replaces the `"repeat"` literals in `cast.rs`, `plan.rs`, `summon.rs`. The literal at `action.rs:65` is left to ticket 062.
6. **Tests.** A batch test rewords the cast, repeat, zone and heal lines and the credit stays the same; an engine test covers the zone marks; a policy test pins kind-versus-reason in `pick_best`.

## Proof

- `cargo test --workspace` passes (1142 bench-core lib tests); `bench baseline status` shows 0 stale.
- With the final binary, curve, panel and spells outputs (`--full --fights 1`) are byte-identical to the before-binary; `--test-spell` lift.json is identical for spirit-guardians, spiritual-weapon (summon) and a repeat pack (5 fights each).
- Grep for `" casts "`, `" repeats "`, `"ZONE "`, `"regains"` in batch production code: empty.

## Audit

Council (claude + gemini; gpt skipped, Copilot credits 17 <= 20).
- Round 1: claude APPROVE 8, gemini DISAPPROVE 7. Gemini blocked on (a) the `pick_best` test being vacuous and (b) `credit_firing` clobbering a nested zone's events. Both fixed. Claude's minor (another heal event without `amount`) rebutted: `resolve.rs:208` is the only producer.
- Round 2: gemini APPROVE 8, claude APPROVE 8. Minors: the `Strike`/"heals a" assertion could not flip (fixed with a distinct action id); `zone_hold`/`zone_skip` not stopped (fixed). Declined: Revive-at-tie asymmetry (Revive is exempt by design).
- Round 3 (confirming the two small fixes): claude APPROVE 8, gemini APPROVE 9. Declined: a doc comment wrapped wider than its neighbours (style).
