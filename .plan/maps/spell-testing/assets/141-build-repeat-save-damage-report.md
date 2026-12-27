# 141 Build repeat-save damage: decision report

Ticket: [141](../tickets/141-build-repeat-save-damage.md). Source decisions: 106's report (decisions 1 to 12). Engine 0.1.85, policy v18, ADR 0032.

## Decisions

1. **Where repeat damage resolves.** Question: when does a failed group's repeat damage land? Options: at the existing repeat-save moment (`grouped_repeat_saves`); per-instance timing. Chosen: the existing moment, per 106 decision 7. Made by the implementer. All groups roll first, saved instances end, then each failed group deals its damage once through the ordinary damage path in group order. A down bearer, or one downed by an earlier group, takes nothing more.
2. **State record.** Question: how does the engine remember a group owes repeat damage? Options: a field on the condition or modifier instances; a separate record per group. Chosen: a `RepeatDamage` record in `EncounterState` keyed by bearer, source, source ability, ability and DC, written by `record_repeat_damage` only when the save's condition or modifier landed (an immune bearer leaves none). Made by the implementer. Reason: one record per group avoids double damage across the condition and the modifier of the same cast.
3. **Loader rules.** Chosen as 106 decision 5: refuse an empty list, a save with no direct un-dc'd `until_save`, mixed save abilities, and a missing or mixed `source_ability`. The dead `SavingThrow.repeat_save` field keeps a doc comment and the spell loader refuses a non-null value (decision 6).
4. **Live mode.** The repeat dice take the landing damage's player-dice treatment, set by the source's side. A `repeat_damage` event is logged per failed group with no pending prompt (decision 8).
5. **Upcast.** `extra_dice` reaches the repeat dice when the die size matches, otherwise only the landing damage (decision 9).
6. **Planner value.** `repeat_damage_value` in `tactics.rs` is average repeat damage x p_fail x sum over k=1..H of p^k, times the chance concentration holds (decision 10). The ticket's wording leaves out the p_fail factor; the code, ADR 0032 and the planner test include it, since repeat damage needs the first save to fail. `POLICY_VERSION` 18.
7. **Hideous Laughter (122).** Repeat damage is ordinary damage, no cross-blocking (decision 11).
8. **Known bias.** A record left by a condition that ended another way waits for the next repeat save to drop (ADR 0032).
9. **Baselines.** Panel, curve and spell lift were regenerated once, release binary, `--threads 4`. Only the three version stamps changed (policy 17 to 18, engine 0.1.84 to 0.1.85); no number moved.

## Audit

Round 1: claude 8 APPROVE with three minor problems. Gemini seat: first dispatch refused `full-access`, the retry with `auto-accept-edits` stalled past 10 minutes and was cancelled. Gpt skipped (Copilot credits 18).
- Fixed: the "condition never landed" test went through the loader error path and never reached the `landed` check; it now gives the bearer Frightened immunity and asserts no record (commit e160617).
- Declined (minor): the loader-refusal test asserts `is_err()` without matching messages (weaker evidence, each case is a distinct input); the ticket wording omits p_fail (wording only).

Round 2: claude 9 APPROVE on the fix. Single-seat approval, since gemini stalled and gpt was skipped.

## Verification

`nice -n 19 cargo test --no-fail-fast`: all green (1076 tests). 13 are the new repeat-damage and planner tests. Clippy has only old warnings.
