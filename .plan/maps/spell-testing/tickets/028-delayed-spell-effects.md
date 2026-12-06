---
id: 028
title: Delayed spell effects
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: true
---

## Question

The engine never resolves an entry's `delayed` effects, so Acid Arrow and Vitriolic Sphere lift reads low. Do delayed effects get resolved, and on what clock?

Decide:

- Whether the engine resolves `delayed` effects, and whether it uses the source-anchored `rounds` count for their `delay`
- How a delayed effect interacts with concentration, a dead source and a countered cast
- Whether the committed spell baseline and curve move, and how the change is gated

## Notes

- Grill with `grilling` and `domain-modeling`. Read `CONTEXT.md` and the ADRs named below first.
- Source: [Rounds per round for spell durations](015-rounds-per-round-for-spell-durations.md) and [Build rounds per round](020-build-rounds-per-round.md) (`settings.round_durations`).
- This ticket decides only. If the answer needs engine or skill changes, surface build tickets for them; write no engine code here.

## Resolution

Yes. With a recorded `settings.delayed_effects`, the engine resolves an entry's `delayed` effects. Each one runs on its own clock and lands only on the targets that met its trigger. "At the end of its next turn" is anchored on the target, not on the source.

- **Premise.** Nothing reads `delayed` today, so Ice Knife's explosion never runs either. The SRD wording conditions the later damage: Acid Arrow's lands only on a hit, Vitriolic Sphere's only on a failed save, and Ice Knife's explosion on a hit or a miss.
- **Gate.** `settings.delayed_effects` follows the `round_durations` precedent. `bench start` and batch set it true. A save without it runs no delayed effects and refolds as recorded.
- **Clock.** A delay takes one of three units, and any other is refused when the entry is parsed or validated. `until_end_of_next_turn` fires at the end of the bearer's next turn (the creature it lands on), and a turn under way does not count. Acid Arrow and Vitriolic Sphere move from `rounds: 1` to this unit, because "its" is the target, and `rounds: 1` is anchored on the source, so it could fire before the target acts. `rounds: N` fires when the source starts its Nth turn after the cast, as a Round duration ends, with the same round-clock fallback. `instant` resolves right after the cast's effects, even if those effects killed the target: Ice Knife's shard explodes on a hit or a miss, and its `origin: target_creature` area resolves from the target as it stood when the cast resolved. Only an `instant` delayed effect may be an `area`. A timed one lands on the bearers fixed at the cast, so a timed `area` is refused.
- **Trigger.** Each delayed entry gets a required `trigger`: `always`, `hit` or `failed_save`, plus an optional `effect_index` (default 0) naming the effect whose per-target outcome counts. `always` lands on each cast target. Homebrew gets no default, so a `--spell` file with `delayed` but no `trigger` is refused by an error that names the field and its three values. The refusal is in the entry check, not in serde, so a save from before the setting still loads its embedded homebrew entries. Without the setting they never run. A nestable `delayed` Effect variant was rejected: Ice Knife's hit-or-miss case has no nesting place, and moving it into `effects` would change old-save refolds outside the gate.
- **Concentration, source, target.** A delayed effect from a concentration spell is dropped if the source's concentration ends before it fires. A non-concentration spell's delayed effect fires even when its source is down or dead. A downed or dead source keeps its initiative slot (ticket 020), and that slot still counts toward `rounds`. Only a source removed from the initiative order, or never in it, falls back to the round clock. The damage is credited to the source. A dead or removed bearer drops a timed delayed effect. An `instant` one resolves first, as above. A target at 0 HP that is still in the fight takes it as normal damage (a failed death save). Delayed damage on a concentrating bearer triggers its concentration save.
- **Cast outcome.** A countered cast queues nothing. A `hit` or `failed_save` trigger that was not met queues nothing for that target. Two casts on one target queue two pending effects, and both fire, because delayed damage is a one-time event and the modifier combining rule does not apply. Anything still queued when the encounter ends is discarded.
- **Order.** At the end of the bearer's turn, delayed effects fire in the order they were queued, before its end-of-turn repeat saves, with no policy choice. The 2024 rule lets the creature whose turn it is choose the order. That fidelity point is declined and recorded in ADR 0005.
- **Upcast.** Each scaling rule names exactly one of `effect_index` or `delayed_index`, and an entry may hold several rules. Acid Arrow keeps its `effect_index: 0` rule (initial 4d4, +1d4 per slot) and adds a `delayed_index: 0` rule (later 2d4, +1d4 per slot), since the SRD scales "both initial and later" damage. Ice Knife's explosion takes `delayed_index: 0` with 1d6 per slot. Both drop their upcast clauses. Vitriolic Sphere scales its initial damage only.
- **Entry fixes.** Ice Knife's explosion save becomes `no_damage_on_success: true` ("must succeed ... or take", ticket 014's rule). The explosion and the `failed_save` trigger now model Ice Knife's and Vitriolic Sphere's agent clauses, so those clauses are dropped. Acid Arrow's half-on-a-miss clause stays, because Attack has no miss damage. SRD casts log no agent clauses ([SRD agent clauses on cast](026-srd-agent-clauses-on-cast.md) is open), so only Acid Arrow's and Ice Knife's `upcast_clause` lines drift on an old refold. `live-mode.md` says a save from before the setting leaves these three spells' delayed parts to the agent.
- **Policy.** The policy values a cast in two places: `effect_value`'s `Effect::Cast` arm (bench-core/src/tactics.rs:1347), which picks the caster's own spell, and the Counterspell `cast_value` (tactics.rs:1745). Both add each delayed effect at its scaled value, through the same expected-value code as the cast's immediate effects, so a delayed save or area is scored as one. They multiply that value by the trigger's chance (hit chance, fail chance, or 1), and count delayed effects only when `settings.delayed_effects` is on. The policy moves to v6.
- **Live mode.** A firing logs a `delayed_effect` event naming the spell, source and bearer, with the same visibility as other monster-side events. Under `pc_dice: ask`, a PC source's delayed damage raises a pending prompt as its other damage rolls do. The cast card prints each delayed effect with its trigger and clock. `spell-intake.md` maps the wording to `delay` and `trigger` and flags an inferred trigger.
- **Baseline and curve.** They move. Standard casters 7 to 20 carry Vitriolic Sphere, and the black and silver dragon fixtures cast Acid Arrow, so the build regenerates the curve, the spell panel and the spell baseline, and states what moved.
- **Surfaced.** [Build delayed spell effects](030-build-delayed-spell-effects.md) does all of the above in one slice, with a glossary term "Delayed effect" and an ADR 0005 paragraph.

Decided in auto mode by a grilling subagent over three rounds and 25 questions. It accepted every recommendation. It added the concentration unit test, the Vitriolic Sphere old-save refold test and the dead-source `rounds` test. Its concern about scaling under old saves was moot, because delayed effects do not run there.

## Handoff

Branch `t3/delayed-spell-effects-auto`, commit below (`wip:`). Grilling done: three rounds, 25 questions, all recommendations accepted; the Resolution above is the answer. Surfaced ticket 030 Build delayed spell effects written (number may clash with a sibling thread's new ticket; the master renumbers if so).

Council (auto, full: claude haiku, gemini-4-neon, gpt copilot). Last audit round: 3. Round 3 verdicts: claude APPROVE 8, gemini APPROVE 8, gpt APPROVE 9.
Fixed after round 3, needs a round 4 confirm from all three seats on the changed hunks (028 Policy and "Concentration, source, target" bullets; 030 Vocabulary, Lifecycle and Policy notes):
1. Policy counts delayed effects only with `settings.delayed_effects` on (claude, gemini).
2. Delayed `area` scored over the creatures it reaches (gemini, minor).
3. A save with the setting on and an untriggered embedded entry is refused at load (claude, minor).
4. The dead-bearer drop applies to timed delays only; `instant` resolves first (claude, minor).
Earlier ledger: r1 claude scaling ambiguity fixed; r1 gemini policy hook, Ice Knife area, dead-source slot and serde fixed; r2 claude SRD-clause premise rebutted (engine.rs:7413).

Left: round 4, then finish `.plan/maps/spell-testing/assets/028-delayed-spell-effects-report.md` (Audit section), set status closed and claimed false, delete this section, run the Timing close, commit, push, return DONE with the Decisions line.
