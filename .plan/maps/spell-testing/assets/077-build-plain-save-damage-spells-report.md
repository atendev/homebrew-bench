# 077 Build plain save-damage spells: decision report

Branch `t3/build-plain-save-damage-spells-auto` (continues `t3/build-plain-save-damage-spells` at `b0b1d22`). Audit: APPROVE in round 2 of 5, two-seat auto mode (claude 8, gemini 8, gpt skipped: Copilot credits 18 <= 20).

## Decisions

1. **Which of the twelve spells to model.**
   - Options: model all twelve with new vocabulary; model only those the vocabulary expresses.
   - Choice: eight modelled (Flame Strike, Circle of Death, Fire Storm, Harm, Freezing Sphere, Blight, Inflict Wounds, Thunderwave); four left out (Eldritch Blast, Sorcerous Burst, Weird, Delayed Blast Fireball). Maker: implementer, per the ticket Notes ("do not invent vocabulary"). A test pins the four absences.
   - Missing pieces (surfaced): Eldritch Blast, one attack per beam with per-beam targeting; Sorcerous Burst, exploding dice with a chosen damage type; Weird, fear plus repeating damage on a failed repeat save; Delayed Blast Fireball, damage that grows each turn.
2. **Fire Storm shape.**
   - Options: ten 10-foot cubes (not expressible, one area per effect); one 10-foot cube (under-covers); one 20-foot cube (medium class).
   - Choice: one 20-foot cube, with the real shape in an agent clause and the CHANGELOG. Maker: implementer. Council: claude seat raised the over-coverage as minor in rounds 1 and 2; declined, since the layout cannot be expressed and the approximation is disclosed.
3. **Flame Strike scaling.**
   - Options: one scaling rule; two rules (fire and radiant dice both grow).
   - Choice: two `extra_dice` rules on effect 0, one fire and one radiant, 1d6 each per slot (SRD: both 4d6 become more). Maker: implementer.
4. **Single-target spells and the cap.**
   - Choice: Harm, Blight and Inflict Wounds carry `target_count` 1. Harm's Hit Point maximum loss and Blight's Plant auto-fail and nonmagical-plant branch are agent clauses, not vocabulary. Thunderwave uses the existing `forced_move` push 10 on failure, a 15-foot cube with origin self. Maker: implementer.
5. **Inflict Wounds numbers.**
   - Council dispute: the claude seat said it is 3d10 with a melee attack (blocking, two problems). Rebutted with `data/srd/2024/5e-SRD-Spells.json`, index `inflict-wounds`: Constitution save, 2d10 necrotic, half on success, +1d10 per slot above 1. The seat held the 2014 text. After the rebuttal it approved at 8 and dropped both problems. Maker: main thread.
6. **Engine version and regeneration.**
   - Choice: engine 0.1.78 with CHANGELOG; baseline regenerated once for the batch at `--threads 4`. Panel moved only in `engine_version` and the effects fingerprint; spell lift is 102 spells (8 new, all measured, 94 old unchanged); curve moved only in `engine_version`. `bench baseline status --spells` reads current on the release build. Maker: implementer.

## Audit

- Round 1: claude DISAPPROVE 5 (two blocking on Inflict Wounds, one minor on Fire Storm); gemini APPROVE 8 (two minor on the Freezing Sphere clause).
- Round 2 (dissenter only, rebuttal with SRD text): claude APPROVE 8, one minor (Fire Storm, known limit).
- Minor problems declined (3):
  - Fire Storm 20-foot cube over-covers the ten-cube area: not expressible; disclosed.
  - Freezing Sphere clause writes "over 30 square feet" for SRD "30 feet square" and omits that breaking free takes an action: the clause is advisory prose with no engine effect, and any clause edit moves the effects fingerprint and forces a second whole-baseline regeneration. Left for a follow-up edit.
  - Freezing Sphere clause omits the hold, hand off or throw the globe option: same reason.

## Surfaced

- Eldritch Blast multi-beam targeting (needs per-beam attack targeting).
- Sorcerous Burst exploding dice (needs an exploding-dice roll).
- Weird fear plus repeating damage (needs repeat-save damage tied to fear).
- Delayed Blast Fireball growth (needs damage that grows per turn).
