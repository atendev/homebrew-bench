# 076 Gated saves in Area, modifier and heal plans: decision report

Branch `t3/gated-saves-auto-mode`, from `wayfinder/spell-testing-master` at 844815b. Engine and policy versions unchanged: today's data has no gate on an Area, modifier or heal spell, so no cell moves and no regen was run. Full `cargo test` passes (808 lib tests, baseline fingerprint tests included).

## Decisions

1. **One shared filter or three copies.** Chosen: one. `type_barred` in `bench-core/src/tactics.rs` now takes the ability once and returns a closure `Fn(&Combatant) -> bool`. It computes the flattened effect list one time per plan instead of once per target. `plan_for`, `area_plan`, `modifier_plan` and `heal_plan` all read it. Made by: main thread (implementer).
2. **Look through an Area's own effect.** An area spell stores its save as `Effect::Area { effect: SavingThrow }`. The old `type_barred` only saw top-level saves, so a gated Area spell would not have been barred. New helper `flatten_save_effects` resolves casts and replaces each area with its inner effect, then `cast_card::rules_out` decides as before. Made by: main thread.
3. **Area plan drops barred allies as well as barred foes.** The engine skips a gated save on any creature, so a barred ally is not harmed. Both the ranked opponents and the caught-ally list use the filter. Made by: main thread.
4. **Modifier plan filters allies, opponents and the actor, only when the plan is targeted.** A self-only buff has no save to gate, so the actor is left alone then. Made by: main thread.
5. **Heal plan filters its three ally lists** (downed, spill, best-ally loop) with the same closure. `heals` and `heal_amount` never look inside a saving throw and `Effect::Heal` is never a save, so no ability can reach `heal_plan` while gated today. The wiring is one line per list and stays so a future gate lands in all plans. Made by: main thread. Audit: Claude seat raised "no test" as minor; declined (not reachable through data).
6. **Modifier plan is reachable only for a bare `TimedModifier` ability.** A gated save wrapping modifiers (a Bane-like spell) goes through `plan_for`. Gemini found this in round 1. Fix: a test that calls `Ctx::modifier_plan` directly with a gated save and hand-extracted modifiers. Red check: with the modifier filter removed it fails. The Bane-like `plan_for` test stays as a regression. Made by: Gemini seat (finding), main thread (fix).
7. **No version bump, no regen.** Behaviour on shipped data is unchanged. Made by: main thread, as the brief directed.
8. **Cast card left alone.** `cast_card::type_limit_of` also reads only top-level saves, so the card would not flag gated-out targets for a gated Area spell. That is the same latent class and out of this ticket's scope, but there is no data to show it today. Not surfaced as a defect.

## Tests added (`tactics.rs`)

- `a_gated_area_save_lists_neither_a_barred_foe_nor_a_barred_ally` (allow list and deny list; red with the filter off)
- `a_party_facing_only_barred_foes_gets_no_gated_area_plan`
- `a_gated_modifier_save_drops_a_barred_target_and_fills_with_the_rest` (through `plan_for`)
- `modifier_plan_reads_the_same_filter_when_handed_a_gated_save` (direct; red with the modifier filter off)

## Audit

Council in auto mode, two seats (Claude seat on haiku, Gemini 4 Neon). Copilot sat out: 18 credits left, floor is 20.

- Round 1: Claude APPROVE 8, Gemini APPROVE 8.
  - Claude minor: heal filters untested. Declined with the reason in decision 5.
  - Gemini minor 1: modifier test goes through `plan_for`. Fixed (decision 6).
  - Gemini minor 2: unused `wrap_in_area` flag. Fixed; helper renamed `gated_area_homebrew`.
- Round 2 (confirming, since fixes made round-1 approvals stale): Claude APPROVE 8, Gemini APPROVE 9.
  - Claude minor: a loose assertion in the new modifier test. Fixed by removing it.

Declined minor problems: 1 (heal filters untested).
