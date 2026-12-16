# 133 Build on-hit damage riders: decision report

Branch `t3/build-on-hit-damage-riders-4` (from `11123c0`, handoff 3). Shape, order, tests, ADR and policy bump follow 125's Resolution (build B1).

## Decisions

| # | Question | Options | Choice | By |
|---|---|---|---|---|
| 1 | Rider vocabulary | new effect kind vs timed-modifier target | `ModifierTarget::ExtraDamage {dice,type,from,attack}` with change `none`; `from: source` marks, `from: bearer` riders (per 125) | implementer, 125 |
| 2 | Order on one hit | marks first vs bearer riders first | attack's own damage, then marks, then `from: bearer` riders (per 125) | implementer, 125 |
| 3 | What "weapon" means | tag on the attack vs state flag | `weapon` = an attack roll no spell makes; tracked by a `by_spell` flag in `EncounterState`; `melee_weapon` adds a reach check | implementer |
| 4 | Where a spell's attack counts as a spell | cast path only vs every path | every path: cast, repeat, zone moment, delayed effect. New `resolve_spell_effect` helper (zone.rs, delayed.rs) and `replace(&mut state.by_spell, repeated.is_some())` in `resolve_action`. Added after round 1 blocking problem | council (claude, gemini), fixed by implementer |
| 5 | Mark valuation target | every target the Action plan hits vs top-ranked opponent | top-ranked opponent only; recorded as a known bias in ADR 0031 and surfaced as a follow-up | implementer, 125 |
| 6 | Mark moves when its target drops | build now vs later | later; recorded as a known bias and surfaced as a follow-up | implementer, 125 |
| 7 | Recast rule | per spell vs general | general: a concentration spell recasts when every instance it holds sits on a creature at 0 HP or gone | 125 |
| 8 | Version numbers | pick locally vs master's | policy 17, engine 0.1.84, ADR 0031 (master chose) | master |
| 9 | Baselines | regen once | one regen at the end (curve, panel, spell lift). 166 of 435 old spell-lift rows moved, none by more than 0.05 win lift. hex and hunters-mark rows are new | implementer |

## Audit

Round 1 (claude `haiku` 7, gemini `gemini-4-neon` 7; gpt skipped, Copilot credits 18):
1. blocking, claude+gemini: repeat path set `by_spell` false, so a `weapon` rider fired on a repeated spell attack. FIXED (decision 4); test `a_repeat_is_a_spell_attack_so_a_weapon_rider_skips_it` fails without the fix.
2. minor, gemini: no test for a save or a 0-HP hit. FIXED, two tests in riders.rs.
3. minor, claude+gemini: policy passes `a.reach.is_some()` as `engaged`. REBUTTED and documented in ADR 0031: no shipped entry uses `weapon` or `melee_weapon`.
4. minor, claude: `AttackFilter::matches` ignores by_spell. DECLINED: no caller sets `weapon`; one seat.
5. minor, claude: weak Necrotic assertion in batch.rs. FIXED.

Round 2 (fix hunks `git diff 17d0ecc..HEAD -- bench-core docs`): claude `haiku` APPROVE 8. Confirmed problem 1 fixed: `by_spell` is set and restored on the repeat, error, zone and delayed paths, and no path leaves it false for a spell's attack. Gemini stalled for 10 minutes and was cancelled, so claude judged round 2 alone. Gemini's last verdict is round 1's 7 (DISAPPROVE on the blocking problem, since fixed). Claude's two round-2 problems:
1. minor: `&&`/`||` precedence in the hit count of the repeat test. FIXED (parenthesized; test passes).
2. minor: the rebuttal of 3 overstated "cannot change any result". FIXED by adding the homebrew case to ADR 0031's known biases.

Neither round-2 fix changes engine behaviour, so baselines were not regenerated again.

## Declined minors
- Problem 4 (`AttackFilter::matches` ignores by_spell): no caller sets `weapon`; raised by one seat.

## Tests
Full `nice -n 19 cargo test --no-fail-fast` passed at handoff 3 (986 bench-core tests); the changed repeat test passes after the round-2 fix.

## Surfaced
- Move a Hex or Hunter's Mark mark after its target drops (blocked by this ticket).
- Value a mark across every target the Action plan hits (the top-opponent-only bias; blocked by this ticket).
