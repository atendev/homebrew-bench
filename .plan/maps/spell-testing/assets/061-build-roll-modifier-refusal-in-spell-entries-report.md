# Decision report: Build roll modifier refusal in spell entries

Build of the decision in ticket 059. Auto-mode child of wayfinder-master. No grilling.

| # | Question | Options | Choice | Made by |
|---|----------|---------|--------|---------|
| 1 | Where does the refusal live? | Only in `SpellEffect::parse`; or also in `check_homebrew_list` | Both. `check_homebrew_list` guards entries that arrive through state and batch specs by plain serde, which skip `parse` | implementer |
| 2 | How to name the path? | Boolean `holds_roll_modifier` only; or a path-returning walker | New `Effect::roll_modifier_path` returns `.on_hit[0]`, `.effect`, `.on_end[0]`; `holds_roll_modifier` is `is_some()` on it. It now walks `on_end`, which also closes the stat block gap | implementer |
| 3 | Stat block error text | Reword; or keep | Kept "a roll modifier is a trait effect" | implementer |
| 4 | Version and baselines | Bump only; or bump and regenerate | Bumped to 0.1.63. Two CLI tests compare the embedded baselines' engine version, so curve, spell panel and spell lift were regenerated with 4 threads. Only the three `engine_version` lines changed, so no cell moved and this is not a regen ticket | implementer |
| 5 | Records | New ADR; or edits | One sentence in ADR 0005's roll-modifier bullet, one line in the glossary, one line in `spell-intake.md`, a CHANGELOG line. No ADR | implementer |

## Tests

- `a_roll_modifier_in_a_spell_is_refused_in_every_position`: top level, `on_hit`, `on_failure`, area, `on_end` and `delayed[0]`, for an SRD and a homebrew entry; asserts the spell id, the path and the `timed_modifier` advice.
- `a_timed_modifier_with_advantage_still_loads_in_a_spell`.
- `a_roll_modifier_in_a_timed_modifiers_on_end_is_refused_at_load` (stat block action, trait and bonus action).
- `cargo test --workspace`: 773 pass.

## Audit

Council round 1, full mode: claude 8 APPROVE, gemini 10 APPROVE, gpt 9 APPROVE.

Declined minor problems (claude seat only):
1. Cargo.lock missing from the diff: it is in the commit; the diff file left it out.
2. "No committed file held one" has no evidence in the diff: ticket 059 checked `data/` and `bench-core/`, and every committed stat block and SRD spell still loads under the new check (full test suite passes).
