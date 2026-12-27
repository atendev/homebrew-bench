# Build target caps on spells with no effects: decision report

Ticket type: build task, resolved in auto mode over two threads (a build thread, then a handoff thread for the audit). The decision itself came from [Target caps on counted spells with no effects](../tickets/049-target-caps-on-counted-spells-with-no-effects.md); this ticket built it.

Council (auto, full): APPROVE at round 3. Seats: claude (haiku) 9, gemini 9, gpt 9. Round 1: claude 8, gemini 8, gpt 8, all APPROVE with minor problems only. Round 2: gpt 9 APPROVE, claude 7 DISAPPROVE (blocking: it could not verify a test outside the round 2 diff), gemini failed on a quota error. Round 3 re-checked the claude seat with evidence; gemini was retried once (a retry is not a round) and approved with 9.

Gates: the runner's commit gate was replaced by the master's rule (commit, no question). CI was skipped; the master runs it on the merged batch. The Jev audit was run by the parent session. `cargo test --workspace` passes (847 tests). Regen was run once in the build thread and not rerun, because the audit fixes changed no numbers (a doc comment, a test line, an intake note).

## What was built

- `SpellEffect::raises_cap(rule)` (spell.rs) is the one definition of a cap-raising rule: an `extra_targets` rule on an effect with no count of its own, or an index-free `extra_targets` rule on an entry with empty `effects` and `delayed`. `engine::target_cap`, the one-rule limit and the `target_count` requirement all use it.
- `check_scaling` accepts a rule that names neither index only when `raises_cap` holds. Any other index-free rule fails with a message that names the allowed case.
- fly: `target_count: 1`, the index-free rule, no `upcast_clause`, agent clause "Each target gains a Fly Speed of 60 feet and can hover for the duration." teleport and etherealness stay uncapped (tested).
- ADR 0023's Upcast bullet, `spell-intake.md`, CHANGELOG and the engine version (0.1.71) updated. The policy version did not move.
- Tests: each parse refusal (other scaling kinds, nonempty effects, nonempty delayed, missing `target_count`, two cap rules); fly's cap 1, 2 and 7 at levels 3, 4 and 9 and the SRD cap table; fly on the stat block path (`engine.rs`), the live path (`live.rs`), the batch path (`batch.rs`) and the cast card (`cast_card.rs`), covering 1 id at level 3, 2 at level 4, 0 refused and over the cap refused.
- Baselines regenerated with `--threads 4`: curve and panel moved only `engine_version` (panel `effects` fingerprint too); spell-lift moved only fly's upcast rows (`not_measured` to `never_cast`) plus `engine_version` and fingerprints.

## Decisions

| Question | Options | Choice | Who | Audit |
| --- | --- | --- | --- | --- |
| Where does the cap-raising predicate live? | duplicate the filter in parse and engine; one method on `SpellEffect` | one method, `raises_cap`, so parse validation and `target_cap` cannot drift | implementer | approved, all seats |
| What does a refused index-free rule say? | keep the old message; name the allowed case | name the allowed case ("only an extra_targets rule on an entry with no effects and no delayed effects may name neither") | implementer, per the 049 notes | approved |
| Do the card and `bench schema spell` need new code? | add card or schema code; derive from the engine and serde types | no new code: the card reads `ResolvedCast::target_cap` and the schema derives from the types. The `ScalingRule` and `target_count` doc comments carry the rule into the schema; one card test pins 1 id at level 3 and 1 to 2 at level 4 | implementer; round 1 claude seat asked for evidence, rebutted in round 3 | approved |
| Regen scope | batch with 048 and 050; own regen | own regen, as the ticket said; the regen asserted only fly's rows move | implementer | approved |

## Audit problems

Fixed after round 1:
- batch path had no 0-id refusal test (gpt and gemini): `refused(3, 0)` added.
- `SpellEffect::target_count` schema doc named only the effect-count form (gemini): now names the index-free rule.
- `spell-intake.md` said "no effects" without "no delayed effects" (gemini): fixed.

Declined (minor, one seat):
- gemini: the live test never executes a valid 1-id cast at level 3. The stat block path test executes `act(&mut state, "mage", "fly", &["a"])` at level 3, and the live test pins the refusals and the level 4 success.

Rebutted: claude, round 2 (blocking): "no card or schema test in the diff". The card test `fly_card_shows_its_cap_rising_with_the_slot` exists in HEAD and passes; the schema derives from the doc comments. The seat dropped it in round 3.

## Surfaced

None.
