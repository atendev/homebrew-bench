# Decision report: Build SRD repeat-save entries (063)

Branch `t3/srd-repeat-save-entries-auto-mode-1`, engine 0.1.66. Built by two implementer threads (the first ran out of context after the build; the second fixed the last test, audited and closed).

## Decisions

1. **Entry shape.** Question: how do the four spells carry the repeat save? Options: keep the repeat-save agent clauses, or move to `until_save`. Choice: hold-person, hold-monster and slow (all four modifiers) on `until_save {wis, concentration: true}`; sunburst on `until_save {con}` with `concentration: false`. The repeat-save clauses of the four and of polymorph are deleted. Made by: ticket 056 decisions 2, 4, 6; implemented by the implementer. Audit: approved.
2. **Version.** ENGINE_VERSION is `env!("CARGO_PKG_VERSION")` (`bench-core/src/lib.rs:37`), so the workspace bump to 0.1.66 is the engine bump. Done before any regeneration.
3. **Regeneration order and the party step.** Question: curve, panel, spell baseline in order, as the ticket says. Finding: the party blocks (`data/party/standard/*`) embed spell clauses, so the party fingerprint moved with the entries. Choice: regenerate the party blocks first (`python3 -I scripts/generate-party.py`), then curve, panel and spell-lift again. Curve, panel and lift were run twice at 0.1.66; the second run is the one on disk. `bench baseline status` is clean. Made by: implementer.
4. **Failing replay test.** `live::tests::a_state_saved_before_srd_clause_events_replays_and_only_gains_the_clause_lines` replays an engine-0.1.60 fixture that casts hold-person as its fifth command. The entry changed, so the replay no longer matched. Options: (a) edit the fixture (refused: tamper hash), (b) swap to a spell this ticket did not change (impossible, the fixture is fixed), (c) change the test to say exactly what still holds. Choice: (c). The test now asserts replay first diverges at index 5 (the respond after the cast), so the first five per-command state hashes match; command 4 is hold-person and command 5 is respond; it folds the first five commands and checks that their non-clause lines equal the recorded log and that the only clause lines gained are the two magic-missile ones. Made by: main thread; one council seat (gemini) pushed the fold from four commands to five.
5. **No new settings flag, policy version or ADR**, as the ticket says.

## Tests added

- `bench-core/src/spell.rs`: three scan and shape tests (the SRD text scan from 056 decision 8; the converted entries tie their repeat save to concentration only when the spell does; no agent clause of a converted entry or polymorph repeats a save).
- `bench-core/src/engine.rs`: three cast tests (hold person and hold monster bind the caster's DC and end on a successful end-of-turn WIS save or when concentration ends; slow clears all four modifiers on one successful save; sunburst's blindness ends on a successful CON save with nothing tied to concentration).
- Workspace: `cargo test --workspace` passes (bench-core 737 tests, 0 failures).

## Results (fights 100 per cell, before to after)

- **Curve:** 82 of 620 cells moved (CR 4 to 24, party levels 3 to 9); no band changed. Win rate fell in every moved cell. Largest: CR8 L4 0.348 to 0.288, CR11 L5 0.363 to 0.304, CR7 L3 0.168 to 0.110, CR9 L4 0.188 to 0.134, CR14 L5 down 0.05, CR14 L3 and L4 0.017 and 0.020 to 0.
- **Spell lift (headline win_lift mean):** hold-person 0.0517 to 0.0367 (casts 167 to 192); slow -0.1283 to -0.1217; sunburst 0.085 to 0.0583; hold-monster `never_cast` at every level (unchanged); polymorph `never_cast` at every level (unchanged). Hold-person upcast L5 0.010 to 0.0167.
- **Panel:** changed at 4 of 9 levels, and 62 of 94 spell-lift entries moved, so unrelated headlines shifted too: fireball and lightning-bolt +0.162, haste +0.123, hypnotic-pattern +0.082 (panel control rates shifted).

## Findings to carry forward

- Party blocks embed spell clauses, so a spell-entry change moves the party fingerprint and the party blocks need their own regeneration step before curve, panel and lift.
- A spell-entry change moves the panel, which moves unrelated spells' headline lift. Read lift shifts against the panel shift, not alone.

## Council audit

Auto mode, full three seats.
- Round 1: claude DISAPPROVE 7 (minor only), gemini APPROVE 8, gpt APPROVE 9.
- Round 2 (after the test fold fix): claude APPROVE 8, gemini APPROVE 8, gpt APPROVE 9.

Minor problems declined or rebutted:
- Dropped `folded.game_hash()` check (claude): rebutted. `first_divergence == Some(5)` already proves the first five per-command hashes match; a full-state hash cannot match at the fixture's end because command 5 diverges.
- ENGINE_VERSION bump not in diff (claude): rebutted, derived from the Cargo version.
- Generated files and resolution not in the diff (claude): not a defect; checked by `bench baseline status` and the recorded numbers.
- SRD scan phrases too narrow (gemini): declined, one seat. The phrases are the ones 056 decision 8 set and the test asserts the four targets are caught.
- Command 5 (respond) not folded or compared, and divergence reason not stated in the test (claude, round 2): declined. The divergence at the respond is the fixture's known drift after the entry change; one seat.
- Assertion message misstated why hold-person gains no clause (gemini, round 2): fixed.
