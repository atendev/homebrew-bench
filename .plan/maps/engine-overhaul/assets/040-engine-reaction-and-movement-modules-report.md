# 040 engine.rs reaction and movement modules: decision report

A pure move of the reaction and movement clusters out of `bench-core/src/engine.rs` into `engine/reaction.rs` and `engine/movement.rs`. Audit: APPROVE in round 1 (single-mode, Claude seat, 8/10); two minor problems declined.

## Decisions

1. **Cluster membership.** The ticket's line numbers are at commit 1177f6e, so each range was resolved to function names, then to current lines, and cut by script (`mv.py` in the scratchpad), not retyped. Choice (implementer):
   - `engine/reaction.rs`: `spell_cast_countered`, `spell_cast_in_range`, `reaction_melee_cannot_reach`, `spell_cast_windows`, `blame_reaction`, `Ineligible` (with `reason`), `opportunity_eligibility`, `opportunity_eligible`, `can_react`, `opportunity_windows`, `hit_window`, `ask`, `is_melee_attack`, `opportunity_attack_action`, `opportunity_attack_candidates`.
   - `engine/movement.rs`: `move_combatant` (whole; ticket 044 splits it), `band_change_cost`, `set_band`, `apply_forced_move`.
   - The crate's top-level `reaction.rs` is untouched; ticket 064 folds it later.
2. **Visibility and wiring.** Private items became `pub(super)`; `Ineligible::reason` too, because `move_combatant` calls it across modules. `engine.rs` declares `mod movement; mod reaction;` and imports `use movement::*;` and `pub(crate) use reaction::*;`. The `pub(crate)` form keeps `engine::opportunity_eligible` and `engine::opportunity_attack_candidates` reachable from `tactics/reaction.rs`; a plain `use` broke that build.
3. **Verification.** `git diff --color-moved=zebra`: 46 non-moved lines, all `mod`/`use` lines, `use super::*;` and `pub(super)` on signature lines. `cargo test -p bench-core --lib`: 1,059 passed, 2 ignored (same as 039); workspace: 1,153 passed, 0 failed. Curve equality pass: base-HEAD and new release binaries, `baseline generate --fights 1 --threads 4`, scratch `--out`: byte-identical (4,463,753 bytes). Live journey (live-encounter recipe): every check PASS; extra step, an ogre moving away from an engaged striker returns the `reaction` prompt "Opportunity Attack on ogre (shortsword)?". `scripts/slow-tests.sh`: no test over 10 s. No regen.
4. **Council.** Single-mode (gemini and gpt out of quota), Claude seat (haiku): APPROVE, 8/10, round 1. Declined minors: (a) no pre-move test count in the evidence, so "pass count unchanged" looks asserted. Declined because `tests.rs` and `engine/tests/` are untouched, and 1,059 equals the count in the 039 report. (b) the seat did not re-run the journey or the curve pass. Declined because it is a reading limit of the seat, not a defect.
5. **Deslop.** Nothing to remove: the diff is a move and added no new code.

## Surfaced

None.
