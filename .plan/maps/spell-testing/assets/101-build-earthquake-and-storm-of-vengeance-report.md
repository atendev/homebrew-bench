# 101 decision report: Build Earthquake and Storm of Vengeance

## Decisions

All by the implementer. The ticket is a task, so there was no grilling.

1. **Several zones per cast.** The planner read one zone per cast. Options: value only the first, or sum all zones over one roster. Chose to sum. The roster comes from the area pick of the first placed zone with `appear`.
2. **Caster turns.** `appear` is turn 1, `source_end_turn` fires from turn 1 and `source_start_turn` from turn 2, limited by `turns`. Turn `t` weighs keep^(t-1). A spell counts once per caster turn across its zones, as the engine's once-per-turn record does. This changes ADR 0028's "first round safe" reading for `source_start_turn`, which counted the cast turn.
3. **`pick: N`.** The first N opponents of the roster in initiative order, no ally netting, which is what the engine does.
4. **`break_concentration`.** Zero, as the ticket says. No code was needed; a test pins it.
5. **Versions.** Policy v20 and engine 0.1.112. No epoch or vintage step: live outcomes of existing entries do not change.
6. **Entries.** Earthquake's Prone lasts `instant`, as Command's does (the creature stands on its turn). Deafened lasts while the caster concentrates.
7. **Regen.** The policy bump staled every row, so curve, panel and spell lift were regenerated once, without `--full`.

## Audit

Council in auto, two seats (gpt skipped: Copilot credits 17, needs more than 20). APPROVE in round 2: claude 8, gemini 8 (round 1 score, work unchanged since).

Round 1 claude raised one blocking problem, that closing auras lost the keep lag on caster-turn moments. Rebutted by arithmetic: with a horizon of at most 2, old `k * weighted_rounds(h-1)` and new `k^1 * (h-1)` are equal.

Declined minor problems:

- ADR aura bullet on the extra keep discount: still true.
- Dedup by turn depends on zone order: the engine skips the later zone the same way.
- The roster of an all-`pick` cast still counts caught allies (gemini): no shipped entry is all-`pick`.
- No test for a `pick` zone with an engaged ally, or for `k < 1` on caster turns (gemini).
- A cast with both a placed zone and an aura drops the aura's reason text (claude, round 2): no shipped entry mixes them.
- Ally harm for placed zones is now summed per target instead of taken from the area pick (claude, round 2): same terms; see the baseline comparison in the ticket.
- ADR 0028's "Value" bullet keeps its general first sentence (claude, round 2): the caster-turn bullet below it qualifies it.

## Skipped gates

The runner's requirement and implementation confirmations, the commit question (child of wayfinder-master) and CI.

## Known limits

Both spells read as large (4 targets). Storm of Vengeance is valued at turns 1 and 2 only.
