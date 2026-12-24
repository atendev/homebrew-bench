# 173 Switch the Dominate spells to damage-triggered saves: decision report

Built 122's shape as the ticket states. Gates used: wayfinder-runner council audit. Skipped: commit question and CI (master's brief).

## Build decisions (implementer)

| Question | Options | Choice |
|---|---|---|
| Keep `concentration` on the duration? | drop it; `until_save` with `concentration: true` | Kept, so losing concentration still ends the charm |
| Edit `standard-spells.json`? | edit; leave | Left. It lists ids only; the clause text lives in the generated caster blocks |
| New rules vintage step? | add one; reuse `DamageRepeatSaves` | Reused. The new keys are read from that vintage, and older vintages skip both the turn-end and the damage roll, as with concentration |
| Changelog | none; a line under Unreleased | A line, with no version bump |

## Stale baseline (expected, not regenerated)

The shared full regen covers these.

- Curve: 2728 of 6820 rows, party levels 13 to 20.
- Spell lift: 216 of 539 rows.
- Spell panel: party levels 13, 15 and 17.
- Three tests fail for this reason only: `baseline_check_fails_only_on_a_stale_row_and_a_fixture_selector_regenerates_just_that_row` (bench cli), `baseline::tests::the_committed_curve_is_stamped_from_current_inputs`, `a_panel_regen_that_picks_the_same_members_stales_no_lift_row`.

## Evidence

- `cargo test -p bench-core -p bench --no-fail-fast`: the three failures above and no others. The engine test added afterwards passed in a filtered run of 122 tests.
- `scripts/generate-party.py` rewrote caster 13 to 20; the only changes are the removed clause lines.
- New engine test: the SRD Dominate Person lands Charmed, then 1 damage rolls a `repeat_save`.

## Audit

Single mode, Claude seat (haiku). Gemini and GPT have no quota (master's brief). COUNCIL APPROVE, round 1, claude 8.

- Declined (minor): the 0.1.92 changelog entry says only Hideous Laughter's rows move. That entry describes 172's change, where it is true.
