# 175 Build the hold chance and condition overlap: decision report

Audit: single-mode (Claude seat, sonnet; Gemini and GPT have no quota). APPROVE at round 2, score 8. Round 1 also approved at 8 with two minor problems, both fixed.

## Decisions

| Question | Options | Choice | By |
| --- | --- | --- | --- |
| Where the rules live | grow value.rs; new module | new `tactics/hold.rs` | main thread |
| How to find an ally's likely action | a second cache; record it in `ThreatParts` | `ThreatParts.likely`, the first action with the most capped damage | main thread |
| Does "stops it acting" read one condition or the roll | one; the roll | the roll, so a Charmed plus Incapacitated cast is not focused through its Charmed half | main thread |
| `on_damage` under a rules vintage before `DamageRepeatSaves` | discount; no discount | no discount, the engine rolls no trigger there | main thread |
| Repeat save with no DC and no landing save | refuse; DC 10 | DC 10, as the engine rolls it | main thread |
| `choose_one` or band lists beside a condition | sum; same roll | same roll, with the save's DC | seat (round 1), built by main thread |
| Old test `a_choice_does_not_put_a_lone_opponent_to_sleep` | keep; delete | deleted: one ally hit between leaves hold 0.47, above Frightened's 0.25, so sleep is now right | main thread |
| `save_count` test with an outside condition (debuffs.rs) | keep prone; use a non-condition | forced push, since conditions of one roll now overlap | main thread |
| Early-stop counts in spell_panel.rs and verify.rs tests | leave red; update | aboleth single level 3 stops at 30 fights with 1 win (was 20 with 0) | main thread |

## Declined minor problems (round 2)

- `stops` passes down into a nested list but not up to the sibling conditions. No shipped entry puts a `choose_one` or band beside a condition in one roll.
- A `choose_one` option is picked before the merge with sibling conditions. Same reason.

## Stale tests (data/baseline not regenerated)

- bench `cli`: `baseline_check_fails_only_on_a_stale_row_and_a_fixture_selector_regenerates_just_that_row`, `spells_selector_merges_one_spell_into_the_committed_table_and_dry_run_runs_nothing`
- bench `verify`: `a_doctored_panel_member_fails_verify_and_is_named`
- bench-core lib: `baseline::tests::the_committed_curve_is_stamped_from_current_inputs`
- bench-core `spell_row_fingerprints`: `a_panel_regen_that_picks_the_same_members_stales_no_lift_row`

With `POLICY_VERSION` held at 18, the two `cli` tests and the fingerprint test passed. The `verify` test still failed there because fights moved. The `calibration` ogre level 2 canary skips its stale row at v19 and fails at v18, so the regen should move that cell.

## Master notes

- Policy v19 is taken here; 177 also touches `POLICY_VERSION`. The crate version is not bumped.
- After the shared regen, rerun the five tests above.
