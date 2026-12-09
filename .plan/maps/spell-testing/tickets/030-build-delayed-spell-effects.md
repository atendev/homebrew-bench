---
id: 030
title: Build delayed spell effects
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build the delayed effects decided in [Delayed spell effects](028-delayed-spell-effects.md): with `settings.delayed_effects` on, the engine resolves an entry's `delayed` effects on their own clock, for each target that met the trigger.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- **Setting.** `settings.delayed_effects` on `EncounterSettings` and `StartSpec`, `serde(default, skip_serializing_if = "Not::not")`, as `round_durations` is. `bench start` and batch set it true. A save without it queues nothing and refolds as recorded.
- **Vocabulary.** `DelayedEffect` gains a required `trigger` (`always` | `hit` | `failed_save`) and an optional `effect_index` (default 0). `trigger` is optional in serde, so a save from before the setting still loads its embedded homebrew entries. The spell entry check (the `--spell` loader and `bench schema validate`) refuses a missing `trigger` with an error that names the field and its three values. The entry check runs on delayed effects as it does on `effects`, dice included. Only an `instant` delayed effect may be an `area`. A save with the setting on whose embedded entry has `delayed` without `trigger` is refused at load. `delay` accepts only `instant`, `until_end_of_next_turn` and `rounds: N`. The spell entry check refuses any other unit. A scaling rule names exactly one of `effect_index` or `delayed_index`, and a rule naming both or neither is refused. An `effect_index` or `delayed_index` out of range is refused. Regenerate `bench schema spell`.
- **Queue.** A pending delayed effect lives in encounter state with its spell, source, bearer, cast level, clock and concentration flag. `instant` resolves right after the cast's effects, even if they killed the target. Its `origin: target_creature` area resolves from the target as it stood when the cast resolved. `until_end_of_next_turn` fires at the end of the bearer's next turn, and a turn under way when it lands does not count. `rounds: N` fires when the source starts its Nth turn after the cast, using the Round duration tick: a downed or dead source keeps its slot, which counts, and only a source removed from the order, or never in it, falls back to the round clock. At the bearer's end of turn, pending effects fire in the order they were queued, after the end-of-turn repeat saves (see the order note below).
- **Lifecycle.** A countered cast, or a trigger that was not met for a target, queues nothing for that target. Two casts queue two pending effects, and both fire. A concentration spell's pending effect is dropped when its source's concentration ends. A non-concentration spell's fires with its source down or dead, credited to the source. A dead or removed bearer drops a timed delayed effect. An `instant` one resolves before any bearer check. A bearer at 0 HP that is still in the fight takes it as normal damage. Delayed damage triggers the bearer's concentration save. When the encounter ends, anything left in the queue is discarded.
- **Data.** In `data/spells/effects.json`, Acid Arrow's delayed effect becomes `until_end_of_next_turn` with trigger `hit`, keeps its `effect_index: 0` scaling rule of 1d4 on the initial damage, adds a second `delayed_index: 0` rule of 1d4 on the later damage, and drops its upcast clause. Its half-on-a-miss agent clause stays. Vitriolic Sphere's becomes `until_end_of_next_turn` with trigger `failed_save`, and its agent clause is dropped. Ice Knife's stays `instant` with trigger `always`, its save becomes `no_damage_on_success: true` with `half_on_success: false`, it takes a `delayed_index: 0` scaling rule of 1d6, and it drops its agent clause and upcast clause. Check homebrew fixtures and test data for other `delayed` entries.
- **Policy.** Both cast valuations, `effect_value`'s `Effect::Cast` arm (tactics.rs:1347, the caster's own spell choice) and the Counterspell `cast_value` (tactics.rs:1745), add each delayed effect at its scaled value. They score it through the same expected-value code as the immediate effects (save chance, area targets), multiplied by the trigger's chance (hit chance, fail chance, or 1). A delayed `area` is scored over the creatures it would reach, as an immediate area is. Both count delayed effects only when `settings.delayed_effects` is on, so a resumed old save scores none. `POLICY_VERSION` becomes 6.
- **Live mode.** A firing logs a `delayed_effect` event naming the spell, source and bearer, with the same public-view visibility as other monster-side events. Under `pc_dice: ask`, a PC source's delayed damage raises a pending prompt as its other damage rolls do. The cast card prints each delayed effect with its trigger and clock, for example "then 2d4 acid at the end of the target's next turn, on a hit".
- **Regenerate.** Regenerate `data/baseline/curve.json` (Vitriolic Sphere on standard casters 7 to 20, Acid Arrow on the black and silver dragon fixtures), `data/baseline/spell-panel.json` and `data/baseline/spell-lift.json`, at `--threads 4` or lower. If control win rates moved, re-pick the panel fixtures. State in the changelog which cells, fixtures and lift rows moved.
- **Docs.** A "Delayed effect" term in `CONTEXT.md`. A paragraph in ADR 0005 on the trigger, the three clocks and the declined bearer-chosen order. In `spell-intake.md`, map "at the end of its next turn" to `until_end_of_next_turn`, map "on a hit" and "on a failed save" to the trigger, and flag an inferred trigger. In `live-mode.md`, note that a save from before the setting leaves Acid Arrow's, Vitriolic Sphere's and Ice Knife's delayed parts to the agent, read from the spell text.
- **End-of-turn order.** [Repeat save timing](054-repeat-save-timing.md) decision 5 sets one order at the bearer's turn end: everything that expires goes first, then the repeat saves, then delayed effects land. This replaces the "before end-of-turn repeat saves" order from [Delayed spell effects](028-delayed-spell-effects.md), which was written while repeat saves rolled at turn start. A delayed `until_save` effect that lands at a turn end first rolls at the bearer's next turn end. Under `settings.end_of_turn_repeat_saves` off, repeat saves roll at turn start and this order does not arise.
- **Version.** The next engine version, with a changelog entry.
- **Policy version.** Both this ticket and [Build counter pricing](034-build-counter-pricing.md) bump `POLICY_VERSION` from 5 to 6 and regenerate the curve, the spell panel and the spell baseline. Whichever is built second takes version 7, or the two are built together. Decide at build time.

## Done when

- [ ] Acid Arrow on a hit deals its later damage at the end of the target's next turn, and on a miss queues nothing. A homebrew `until_end_of_next_turn` delayed effect that lands during its bearer's own turn (a reaction cast) skips that turn.
- [ ] Vitriolic Sphere's later damage lands only on creatures that failed the save.
- [ ] Ice Knife's explosion centres on the cast target, includes the target in the save, does not use the caster as the origin, fires on a hit or a miss and when the piercing damage killed the target, and deals nothing on a success.
- [ ] Upcast Acid Arrow scales both its initial and its later damage, and upcast Ice Knife scales its cold damage.
- [ ] A countered cast queues nothing. Two casts on one target both fire. A dead bearer drops the effect. A bearer at 0 HP takes it as damage.
- [ ] A homebrew concentration spell's delayed effect is dropped when concentration ends first.
- [ ] A homebrew `rounds: 2` delayed damage whose source dies before it fires still fires on the dead source's slot, credited to the source. One whose source has been removed from the initiative order fires on the round clock.
- [ ] A `delayed` entry without `trigger`, a disallowed delay unit, a timed delayed `area`, and a scaling rule naming both indexes are each refused by the entry check. A save from before the setting whose embedded homebrew entry has `delayed` with no `trigger` still loads and refolds.
- [ ] An old save without the setting refolds with the same hit points and end states, for an upcast Acid Arrow (only `upcast_clause` lines drift) and a Vitriolic Sphere cast (no drift).
- [ ] Policy v6 values the delayed effects in both the own-cast and the Counterspell valuation. The curve, panel and spell baseline are regenerated, and the changelog states what moved.
- [ ] Glossary, ADR 0005, `spell-intake.md`, `live-mode.md` and the cast card are updated, and `bench schema spell` is regenerated.

## Resolution

<Filled in at close.>

Last child thread: thread:delegated-task:command%3Amcp%3Aa0385a94-fe8e-4bbf-a353-9c1c2d9e3975%3Adelegate-task%3Awfm-1796606735-030-h3 | branch t3/delayed-spell-effects-auto-5

## Handoff

Branch `t3/delayed-spell-effects-auto-6b` (HEAD). `POLICY_VERSION` 7, engine 0.1.60. Audit round 2 done; next is round 3.

Done: build, baselines regenerated, CHANGELOG, all round 1 problems closed (old-save refold tests in live.rs with `tests/data/pre-delayed-*.json`, exact 0 HP assertion, area_plan test), trigger-less old save now tested through `store::load` and replay. 758 tests passed before that last test, which passes alone.

Round 2: gpt APPROVE 10; claude DISAPPROVE 6; gemini DISAPPROVE 7.

Open:
1. blocking (gemini), unverified: `bench-core/src/engine/delayed.rs:163` `pass_slots` decrements `clock` on each source slot, but the absent-source fallback compares `round >= started_round + n`, so `rounds: N` (N >= 3) fires early when the source leaves initiative after k turns. Reproduce with a test, then fix.

Closed this round:
- claude "ADR 0005 not updated" is false: `git diff 87927bc -- docs/adr` shows the paragraph. Pass that evidence to the claude seat.
- trigger-less save not loaded end to end (claude, gemini): fixed.

A fight-changing fix means regenerating the three baselines once.

Left: fix, rounds 3-5, decision report `assets/030-build-delayed-spell-effects-report.md`, timing close, resolution, push, PR if the repo uses them (base `wayfinder/spell-testing-master`). Write a fresh diff in the checkout (`git diff 87927bc HEAD -- . ':!data/baseline' ':!.plan' ':!bench-core/tests/data' ':!Cargo.lock'`) and delete it after. Wait on delegates with `t3_thread_wait`; gemini replied within 15 minutes this time.

Report choices: entry check also refuses trigger/effect mismatch and `rounds: 0`; area reach is engagement whatever the radius; a downed bearer's skipped slot counts as its turn; a creature felled by a firing on its slot is skipped; policy's delayed area counts engaged allies against it; targetless spell takes target count from delayed effects (`TargetCount::for_cast`).

Send each status report with `t3_thread_send` to thread `acd6b6ca-82ef-4054-a4fb-a9e7dec19a5b` too.

Never read engine.rs, tactics.rs, live.rs or batch.rs whole.
