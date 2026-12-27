# 069 Build distance on spell-cast triggers: decision report

Build ticket, auto mode, implemented by one child thread. Decisions follow [068's resolution](../tickets/068-distance-on-spell-cast-triggers.md); only build-level choices are new.

## Decisions

| # | Question | Options | Choice | Who |
| --- | --- | --- | --- | --- |
| 1 | Field type | `Option<u32>`; `Option<u16>` | `Option<u32>`, `#[serde(default, skip_serializing_if = "Option::is_none")]`, so an absent key round-trips unchanged and the type stays `Copy` | implementer |
| 2 | Where 0 is refused | serde custom type; `check_trigger` in the loader | `check_trigger`, the existing trigger load check, so the error names the entry id | implementer |
| 3 | Construction of the no-distance trigger | edit every literal; helper | `ReactionTrigger::enemy_spell_cast()`, a const helper, used by the lift and the tests | implementer |
| 4 | Where the filter sits | after the ready check; before it | Before `ability_ready`, in `spell_cast_windows`, via `spell_cast_in_range`, so a reactor with no option in range gets no window (068 "Per option") | implementer, per 068 |
| 5 | Range reading | new distance model; reuse `within_5_feet` | Reuse `within_5_feet`: 5 or less needs engagement on either side, longer or absent is anywhere | implementer, per 068 / ADR 0017 |
| 6 | JSON schema | hand edit; derived | Derived by `schemars` from the enum, so no schema file changes | implementer |
| 7 | Version | 0.1.67 | 0.1.67; the policy version, fixtures and party fingerprints stay | implementer, per 068 |
| 8 | Baselines | leave stale; regenerate | The engine-version bump makes the curve, panel and spell lift read stale and fails two CLI tests, so all three were regenerated at 0.1.67 with `--threads 4`. They change only in `engine_version` (see Verification). The master will meet baseline conflicts with 064 and 070 at merge and regenerates once on the merged batch | implementer |
| 9 | Intake docs | one place; each | A bullet in `batch-mode.md` (the monster intake, with the copy rule and refusals), a pointer in `spell-intake.md`, and the live-mode line in `live-mode.md` | implementer |

## Tests added

- `a_spell_cast_trigger_reads_within_feet_and_refuses_zero` (loader: 5 and 60 round-trip, 0, -5 and 2.5 refused, the 0 error text).
- `a_five_foot_spell_cast_option_opens_a_window_only_when_engaged` (engaged, not engaged, engagement recorded on the caster's side).
- `a_mixed_cast_window_lists_only_the_options_in_range` (60 and 5 together, engaged and not).
- `a_sixty_foot_or_absent_distance_still_opens_a_window_unengaged` (60, none, 6).
- Existing tests cover the absent-key behavior and still pass.

## Docs

ADR 0019 (a "Distance, as built" bullet), ADR 0017 (the "No reaction trigger reads it yet" line), ADR 0005, CONTEXT.md, `batch-mode.md`, `spell-intake.md`, `live-mode.md` and CHANGELOG.

## Verification and audit

- `cargo test`: 814 tests pass (38 CLI, 741 bench-core unit, the rest integration). The engine-version bump made the curve, spell panel and spell lift read stale and failed two CLI tests; regenerating all three at 0.1.67 with `--threads 4` changed only the three `engine_version` lines. `bench baseline status` reads current, and `bench schema monster` shows `within_feet`.
- Council audit, auto mode, full seats, round 1: APPROVE. claude 8, gemini 10, gpt 8.
- Minor problems: (1) claude: the CHANGELOG said "the fixtures ... change only in their engine version", which the diff does not show. Fixed: it now says the policy version and fingerprints stay. (2) claude: no committed JSON schema artifact. Declined, one seat, rebutted: the schema is derived by `schemars` and `bench schema monster` prints the key; no schema file is committed. Declined: 1.
- Merge note for the master: 064, 070 and this branch each bump the engine version, so Cargo.toml, Cargo.lock, CHANGELOG and the three baseline files conflict. Keep every CHANGELOG line, take the next free version, then regenerate the baselines once on the merged batch.
