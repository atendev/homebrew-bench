# Ticket 074 decision report: Hold Monster has no Undead exclusion

Branch `t3/hold-monster-undead-exclusion` (from `b1ddd8d`). Engine 0.1.77, `POLICY_VERSION` 13.

## Decisions

1. **Is an exclude list needed?** Options: write `hold-monster`'s limit as an allow list of every creature type but Undead, or add an exclude list. Chose the exclude list (implementer). A stat block's `type` is a raw string, and the fixtures carry `swarm of tiny beasts` (6) and `swarm of tiny undead` (1) next to the 14 SRD types. An allow list of the SRD types would have cut every swarm of beasts, which Hold Monster reaches, and any homebrew type spelled another way.
2. **Shape of the field.** `SavingThrow.creature_type_exclude: Option<Vec<String>>`, serde default and skipped when absent, so fixtures, the importer and every other spell entry stay byte-identical (implementer).
3. **Match rule.** `SavingThrow::reaches` is now `allowed && !excluded`. The exclude list matches any whole word of the type (split on non-alphanumerics, case ignored), so `Swarm of Tiny Undead` is Undead and `Undead (shapechanger)` would be too. The allow list stays a whole-type match, so Hold Person is unchanged (implementer). The engine's `resolve_save` and the planner's `type_barred` and `effect_value` both call `reaches`, so neither needed a change.
4. **Data.** `hold-monster` carries `creature_type_exclude: ["undead"]`. Party blocks already list Hold Monster as `modeled` with no clause, so no party regeneration (implementer).
5. **Version bump.** `POLICY_VERSION` 12 to 13 and engine 0.1.76 to 0.1.77, because a plan now lists different targets. ADR 0023, the batch-mode reference and the changelog updated (implementer).
6. **Tests, red then green.** Engine: `hold_monster_skips_undead_by_any_word_of_the_type_and_reaches_every_other_type` (humanoid, monstrosity and `swarm of tiny beasts` rolled; `undead` and `Swarm of Tiny Undead` log `no_effect` and are not paralyzed). Planner: `hold_monster_drops_an_undead_target_and_fills_with_the_rest` (a level 6 slot gives two targets; the undead is dropped and two others fill). Both failed before the data change. The planner test first used a level 5 slot, which caps at one target; fixed to level 6 (implementer). `cargo test --workspace`: 865 pass.
7. **Regeneration** (release build, `nice -n 19`, `--threads 4`; the first attempt on a debug build hit the 30-minute background limit and was discarded). Curve: 620 cells, 0 moved, so wins up 0, down 0, 0 band changes (only the fingerprint block changed). Panel: 0 members moved (fingerprint block and effects hash only). Spell lift: 355 rows, 1 moved. Hold Monster at party level 17 (upcast, cast level 9): casts 8 to 1 and ids per cast 2.0 to 1.0; win, single, group and casualty lift all unchanged at mean 0.0, so wins up 0, down 0. The earlier 8 casts were wasted on Undead targets whose paralysis changed no result. Baselines are committed so `baseline check` is current (implementer).

## Audit

Council, auto two-seat (gpt skipped: Copilot credits 18 <= 20).

`COUNCIL APPROVE | round 1 | claude 9 | gemini 8 | gpt skipped`.

- Round 1: claude 9 and gemini 8, no blocking problems. The first gemini run stalled on a held `grep` approval that no one could grant; it was cancelled and retried once with a read-only brief (a retry is not a round).
- Minor, one seat each, fixed: the changelog entry did not name the one moved spell-lift row (claude); the `type_barred` doc comment named only `creature_type_gate` (gemini). Both are comment or changelog edits, so the seats did not re-check them.
- Declined: none.

## Surfaced

- The exclude match is by whole word, so a homebrew type that merely contains a word such as `undead` in prose would be excluded. No data entry does this today. Not a ticket.
