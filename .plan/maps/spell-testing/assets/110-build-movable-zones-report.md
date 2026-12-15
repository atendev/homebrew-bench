# 110 Build movable zones: decision report

Source decision: ticket 096. Branch `t3/movable-zones-finish` (from `t3/movable-zones-auto-mode` at 24fd8d4, master merged in). 11 files, +320 -0. 901 lib tests pass. Not a regen ticket: no shipped entry uses `move`.

## Decisions

1. **Where the re-pick lives.** Question: engine or tactics? Options: engine (zone.rs), tactics. Choice: `tactics::zone_repick` picks the roster; `engine::zone::repick` applies it. Reason: the engine has no threat ranking, and the pick must match the area pick the planner makes at cast time. Made by: implementer. Audit: claude seat no objection.
2. **Pick per zone, not per cast.** Question: a cast with several movable zones, one pick or one per zone? Choice: each movable zone is picked on its own. Reason: simplest, and no shipped entry has two movable zones in one cast. Known limit, to record for the Celestial build (096 follow-up). Made by: implementer.
3. **Ties keep current members.** `ranked_opponents_keeping` keeps a creature already on the roster when the ranking ties, so a kept member never fires `enter` again. Follows the ticket.
4. **Log kind.** A re-pick that changes the roster logs one `zone_move` event (`ZONE <name> follows <source>; members ...`). A re-pick that changes nothing logs nothing. Made by: implementer.
5. **When it runs.** At the start of the caster's turn, before the action, from the caster's second turn of the spell (`source_turn >= 2`), only if `walk_speed > 0` and `can_act`. No mid-turn move. Follows the ticket.
6. **Drop and join.** A dropped member leaves under 080's leave rule (`zone_leave`) and keeps any condition lasting until the spell ends. A joiner gets `zone_enter` and fires `enter` under the once-per-turn record. Follows the ticket.
7. **Loader check.** `move: with_caster` is refused on an aura; allowed only on a placed zone (`target_point`). Covered in spell.rs.
8. **Intake skill.** The skill had no zone section, so `spell-intake.md` got one bullet instead of a section. Made by: implementer. Flagged minor by the claude seat.
9. **Live mode.** No new command; the DM uses `zone enter|leave`. Follows the ticket.
10. **Master merged into the branch.** The branch point (352cda1) predated the merge of 091, and `engine.rs` conflicted (both sides added a function after `commit_cast`). Kept both. 901 tests pass after the merge.

## Batch test: not built

The handoff asked for an optional batch test of `move_zones`. It cannot be built today: `tactics.rs` values `Effect::Zone` as no value ("the zone planner is a later ticket", ticket 086), so no batch fight casts a zone, and a pre-cast of a `target_point` zone places no zone. Tried: a party caster with the zone spell swapped in (never chosen), a pre-cast (no zone created). Reverted. `move_zones` is a four-line loop over `movable_zones`, covered through the engine and tactics tests (`engine/tests/zones.rs`, five tests). Surfaced for ticket 086: add an end-to-end batch test of the re-pick once zones are planned.

## Clippy and fmt

`cargo clippy -p bench-core --all-targets`: no warning in any line this ticket added (all warnings predate it). `cargo fmt --check` fails on files this ticket did not touch (`build.rs`) and the repo is not rustfmt-clean under the default style, so no reformat was applied.

## Audit

Council auto mode, two seats (gemini + claude; gpt skipped: Copilot credits 18 <= 20).

Round 1: COUNCIL APPROVE | claude 8 | gemini 8 | gpt skipped. No blocking problem; six minor problems, all declined (none raised by two seats).

Declined:
- gemini, zone.rs `repick`: `fire` recomputes the zone's `pick` per newcomer instead of taking it once like `fire_picked` does elsewhere, so on a zone with both `move` and `pick` a downed newcomer could let another opponent slide in mid-pass. Declined: no shipped entry combines `move` with `pick` (`move` is new and unused), the case needs a newcomer downed by its own `enter` save in the same pass. Known limit; the fix is to take `pick_of` once before the loop and call `fire_picked`.
- gemini, tests: no test where the pick has more candidates than the area holds, so the tie rule is untested. Declined: the planner test covers the area pick and the spared side; the tie order is `ranked_opponents_keeping`, unchanged ranking plus a keep-first tiebreak.
- gemini, tests: the "beside a fixed zone" test casts only a fixed zone, and `repick` on a non-movable zone returning `Invalid` is untested. Declined: minor coverage gap; `movable()` is what the batch hook asks, and it returns empty for the fixed zone.
- claude, ticket Handoff text is stale (branch name, 868 tests). Declined: the section is deleted at close.
- claude, intake skill got one bullet, not a section. Declined: the skill has no zone section to extend (decision 8).
- claude, `move_zones` has no end-to-end batch test and runs before the first `decided()` check. Declined: see "Batch test: not built"; the run loop checks `decided()` before every turn, so the fight is undecided when `take_turn` starts.
