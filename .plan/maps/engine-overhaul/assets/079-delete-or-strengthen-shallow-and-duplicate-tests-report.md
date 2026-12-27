# 079 Delete or strengthen the shallow and duplicate tests: decision report

Audit: APPROVE in round 2 (claude 8, gemini 9; gpt out of quota). Declined minors: 3 (listed below). No test deleted; one added. Lib tests: 1155 passed + 2 ignored before, 1156 passed + 2 ignored after; `cargo test -p bench-core` is green. Deslop: the diff is 30 lines and was read by eye for restating comments, defensive checks and casts; none found.

## Shallow tests (the ticket's list found by name; files had moved into `tests/` folders)

| Test | Choice | Why |
| --- | --- | --- |
| `schema.rs` `schema_is_valid_json` | strengthened | Asserts the title, the property names and the required list, not "title or $schema exists". |
| `schema.rs` `validate_value_accepts_valid` | kept, inlined | An empty error list for valid input is already the property. One seat asked for more; declined. |
| `schema.rs` `validate_value_reports_missing_field` | strengthened | One error, path `(root)`, message names the missing field. |
| `schema.rs` (new) `validate_value_names_the_field_with_a_wrong_type` | added | Pins the `path` of a type error, which no test did. |
| `live/tests/homebrew.rs` `start_allows_a_declared_homebrew_upcast_and_an_undeclared_srd_one` | strengthened | `start` returns state and outcome: no warnings, and the homebrew spell list holds `spark-darts` (declared case) or is empty (SRD case). |
| `batch/tests/assumptions.rs` `an_assumption_with_something_to_resolve_is_accepted` | strengthened | The report's `standing_assumptions` carries exactly the accepted path in both cases. |
| `tactics/tests/policy.rs` `standard_party_blocks_yield_plans` | strengthened | The plan is for the actor and targets the ogre for every archetype and level tried, not just "some plan". |

## Counts

- Fixture count: asserted once, `bench-core/tests/fixtures.rs` `all_srd_monsters_graduate` (== 341, read through `embedded::fixtures()`). Removed `embedded.rs` (`>= 341`) and `stat_block.rs` (`> 341`, with its counter). `every_fixture_and_party_stat_block_loads` still loads every block.
- Party count: asserted once, `party.rs` `all_80_blocks_parse_and_validate`. Removed the `embedded.rs` copy.
- `cli.rs` (`count == len` of the same listing) and `calibration.rs` (`curve.fixtures + excluded == embedded::fixtures().len()`) compare two tables with each other and hold no literal. Left alone. The `batch.rs` line in the ticket no longer holds a count.
- Council note: one seat said the loop in `every_fixture_and_party_stat_block_loads` no longer proves it visited anything. Declined: the single count test reads the same embedded table.

## Haste

`batch/tests/haste.rs` `a_hasted_striker_makes_one_extra_attack_per_turn_and_never_a_multiattack` is no longer a statistics test (ticket 006 rewrote it): a deterministic turn log of the planner choosing one extra action and never a multiattack. `engine/tests/modifiers_and_haste.rs` pins the engine's extra attack. Different layers; kept.

## Declined minor problems

1. gemini: wrong-type schema test uses a flat path. The test now claims only that the field is named.
2. gemini: `validate_value_accepts_valid` is only inlined. The property is real.
3. claude: loop in the load test asserts no count. Counted in one place.

## Decisions

All by the main thread, no grilling. Audit: round 1 claude 7 (two evidence gaps, answered with grep and test output), gemini 8; round 2 claude 8, gemini 9.
