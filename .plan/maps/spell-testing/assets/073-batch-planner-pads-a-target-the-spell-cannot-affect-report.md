# Ticket 073 decision report: batch planner pads a target the spell cannot affect

Branch `t3/batch-planner-target-fill-auto-2` (from `5828cdb`). Engine 0.1.76, `POLICY_VERSION` 12.

## Decisions

1. **Where to read the limit.** Options: add a new field for creature-type limits, or read the existing `creature_type_gate` on `SavingThrow`, which the engine never read. Chose the existing field (implementer). One field means data, planner and engine share one meaning.
2. **One predicate.** `SavingThrow::reaches(creature_type)` (effect.rs), case ignored, absent gate reaches everyone. The planner and the engine both call it (implementer).
3. **Engine enforces too.** `resolve_save` skips the save and logs a `no_effect` event for an unreached type (implementer). Otherwise the plan would list nothing the engine still resolved, and a live cast on an undead foe would paralyze it.
4. **Planner gate.** `plan_for` drops a target through `type_barred`: the ability has effects and every effect (a cast's own effects counted) is a saving throw whose gate leaves the target's type out. Any other effect still reaches the target (implementer). `effect_value` returns zero for an unreached save so the ranking agrees.
5. **Scope.** Gate only `plan_for`. Area, modifier and heal plans are not gated, since no data entry carries a gate there. Recorded as a known limit in ADR 0023 (implementer; council claude seat noted it as minor).
6. **Data.** `hold-person` carries `creature_type_gate: ["humanoid"]`; its prose clause "Only Humanoids can be targeted." is removed so the limit lives in one place. Standard caster party blocks regenerated with `generate-party.py`; Hold Person is now `modeled` there (implementer).
7. **Version bump.** `POLICY_VERSION` 11 to 12 and engine 0.1.75 to 0.1.76. A change in which targets a plan lists moves numbers, so baselines go stale (implementer; the ticket asked to check).
8. **Tests.** Red then green: a Hold Person cast with one undead foe lists only the other targets (`2 of 2`), and a party facing only undead gets no Hold Person plan. `cargo test --workspace` passes.
9. **Regeneration** (`--threads 4`, `nice -n 19`). Curve: 620 cells, 77 moved, wins up 11, down 57, equal 9, 0 band changes, largest CR 7 level 4 0.3017 to 0.2317 (the party's Hold Person no longer paralyzes non-humanoid foes). Panel: membership changed at level 5 (young-black-dragon out; remorhaz and young-bronze-dragon in) and level 7 (djinni out; fire-giant in); of 51 kept members 1 up, 1 down, 49 equal. Spell lift: 355 rows, 106 moved; measured 230 to 229, never_cast 78 to 79; of 225 rows measured both times lift up 15, down 33, same 177. Hold Person rows 0, 1, 3, 6, 7 go measured to never_cast; hold-monster row 0 goes never_cast to measured.

## Audit

Council, auto two-seat (gpt skipped: Copilot credits 18 <= 20). `COUNCIL APPROVE | round 2 | claude 8 | gemini 9 | gpt skipped`.

- Round 1: claude 8, gemini 8, no blocking problems. Fixed: test name `the_fingerprint_carries_policy_version_11` renamed to `_12` (claude); no engine test for the `no_effect` skip, so `hold_person_skips_a_creature_outside_its_type_limit_and_logs_no_effect` added (gemini); ADR said Area, modifier and heal plans "are not gated", raised by both seats, reworded to say the engine still skips an Area save and the planner scores it zero (the plan list filter is `plan_for` only).
- Declined, minor, one seat each: first plan test leaves two humanoids for a cap of 2 so it does not exercise a partial fill (gemini; the second test covers all-undead and the first asserts the undead is excluded and not padded).
- Round 2 (changed hunks): claude 8, gemini 9. Declined, minor: ADR claim "no plan lists a target it would skip" holds only while no Area, modifier or heal ability carries a gate, and nothing enforces it (claude; the known limit is the ADR sentence and a surfaced note); the engine bump not shown in round-2 hunks (claude; it was in the round-1 diff). The first gemini round-2 run stalled on a command approval and was cancelled and retried once with the diff inline.

## Surfaced

- Hold Monster has no Undead exclusion in `data/spells/effects.json` (SRD: not Undead).
- The cast card does not warn when a target is gated out.
- An Area plan with a gated save is not filtered (no data hits it today).
