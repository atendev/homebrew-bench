---
id: 222
title: Count breath weapons in the concentration estimate
type: task
mode: AFK
blocked_by: []
claimed_by: wfm-spell-testing-1798449536
claimed_at: 2026-12-29T06:43:35Z
---

## Question

- `concentration_keep` (`tactics/threat.rs`) and `events_from` (`tactics/hold.rs`) treat an action as an area save when it has an `area` effect or `prose_area` reads one, through one shared helper. A test for each. The `hold.rs` case was read, not traced, so say whether its behavior changes.
- Tests on a dragon fixture: a ready breath lowers the keep of a caster the dragon does not rank first, and a spent breath still counts 0.
- Raise `POLICY_VERSION` (ADR 0036: a tactics change not confined to one feature). No rules vintage step and no `RULES_EPOCH` bump, since only batch policy moves: outside `tactics` itself, the engine reaches it only from `batch.rs`, `batch/fight.rs`, `pre_cast.rs` (batch pre-casts) and the baseline fingerprints, and no live command calls it. This stales every row, so name any test that reads committed rows and fails until the regen.
- Record control win rates before and after at each party level. A drop whose paired interval excludes 0 gets one attempt at an explanation, then stop and ask. It is a check for a mistake in the fix, not a results gate.
- Update ADR 0012's keep paragraph with the helper and two known biases: foes that switch to the caster after the cast (38 of 41 stone golem casts ended that way), and a spent breath that recharges before the foe acts. With a temporary horizon 3 override inside `zone_plan` (not shipped), report how many Storm of Vengeance casts still lose concentration to an attack on the caster.

## Notes

- Skills: `tdd`, `code-review`.
- Source: the Follow-up work of [220](220-decide-whether-zone-plans-look-past-the-buff-horizon.md).

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/count-breath-weapons-concentration`; SHA is the `wip:` commit that adds this section.

Done: fix, tests, ADR 0012, measurements, decision report (`../assets/222-count-breath-weapons-in-the-concentration-estimate-report.md`). Council round 1: claude opus DISAPPROVE 6 (blocking: Line breaths counted 0, fixed with a test, not re-checked; minor: state the 62 of 66, fixed), gemini APPROVE 10, gpt skipped. No problems declined.

Left, in order:
1. Waiting on the user: level 15 control win rate fell 2.40 points (report). Keep Line breaths counted (recommended), or count only what `prose_area` reads.
2. Council round 2, both seats. Deslop is done.
3. Remove this section, add `## Resolution`, commit `feat:` (or `fix:`), push. Check whether `Cargo.toml` versions need a patch bump. Report DONE to the master.

Surfaced: the attack planner plans Line breaths as single-target (task, blocks nothing named).
