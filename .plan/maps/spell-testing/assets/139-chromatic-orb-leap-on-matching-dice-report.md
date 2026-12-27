# 139 Chromatic Orb leap on matching dice: decision report

This is a grilling ticket, run in auto mode. The main thread wrote the questions, the options and a recommendation for each. A sonnet grilling subagent decided them over two rounds, and a council audits the result. No engine code was written.

The main thread read this evidence:
- The SRD 5.2.1 text of Chromatic Orb (`data/srd/2024/5e-SRD-Spells.json`). It is a level-1 ranged spell attack at 90 ft and deals 3d8 of a chosen type: Acid, Cold, Fire, Lightning, Poison or Thunder. "If you roll the same number on two or more of the d8s, the orb leaps to a different target of your choice within 30 feet of the target. Make an attack roll against the new target, and make a new damage roll." Each slot level above 1 adds +1d8. "The orb can leap a maximum number of times equal to the level of the slot expended, and a creature can be targeted only once by each casting."
- The 105 decision, built by 138: `Damage.type` may be `{"choose": [...]}`, and `Damage.explode`. The 104 decision, built by 137: `split: true` casts with target ids named up front, and `per_tier`.
- ADR 0030 (repeat spell attacks), where `tally_casts` credits repeat damage to the cast.
- CONTEXT.md. The engine has no map positions, only engagement and a coarse range band. "Cast level" is the term to use, not "slot".
- The spell priority list scores Chromatic Orb 48, with the note "Solid level 1 attack spell with leap".

These numbers drove the choices:
- The chance that n d8s show at least one repeated face is 1 − 8!/((8−n)!·8ⁿ). That gives 34.4% for 3 dice, 59.0% for 4, 79.5% for 5 and 92.3% for 6.
- Each leap makes new rolls that are independent of the earlier ones, so by linearity of expectation the chain's value is each target's expected damage times the chance the chain reaches it. Mapping each face f to 9−f keeps every match a match, so a roll's mean damage given a match equals its unconditional mean, and conditioning on the leap does not bias the earlier target's damage.
- At level 1 with a hit chance of 0.65, the main attack is worth 0.65 × 13.5 = 8.78. The leap adds about 0.65 × 0.344 × 8.78 ≈ 1.96, so the full spell is worth about 10.74. Leaving the leap out understates the spell by about 18%, and the gap grows with cast level.

## Decisions

1. **Worth adding?**
   - Options: (a) add a `leap` key and model Chromatic Orb with it; (b) model the orb without the leap and disclose the gap; (c) a flat expected-damage bonus; (d) leave the orb unmodelled.
   - Choice: (a).
   - Reason: Chromatic Orb is a level-1 comparison baseline, and an 18% understatement that grows with cast level is too large to only disclose. (c) breaks the per-roll logs and live play.
   - Maker: main-thread recommendation, accepted by the grilling subagent.
2. **Shape.**
   - Options: (a) an optional field on an `attack` effect, `leap: {"max": "cast_level" | N≥1}`, with a fixed trigger; (b) a general dice-trigger vocabulary (`on_dice: {when, then}`); (c) a spell-level key.
   - Choice: (a). The trigger is always "two or more of this effect's damage dice show the same face", and the payoff is always a leap. Intake refuses homebrew with any other trigger or payoff, and the refusal says the vocabulary is closed.
   - Reason: Chromatic Orb is the only SRD user, so (b) would be speculative generality.
   - Maker: recommendation accepted. The subagent added the wording of the refusal.
3. **Semantics.**
   - Choice:
     - Only a hit rolls damage, so only a hit can leap.
     - The match check covers every die of the effect's own damage roll, crit-doubled dice included, since the SRD says "two or more of the d8s". Dice added by other sources, such as features and riders, are excluded.
     - Each leap is a full new attack: a new attack roll and a new damage roll of the same bound dice and the same chosen type. Reactions such as Shield apply within the normal reaction budget.
     - A leap's damage roll can trigger the next leap while leaps remain.
     - The chain stops when `max` is reached, an attack misses, a roll has no match, or no eligible target remains.
   - Alternatives considered: check only the non-crit dice; let a missed leap still pass on.
   - Maker: recommendation accepted. The subagent added the crit and reaction-budget notes for the ADR.
4. **The 30-foot range.**
   - Options: (a) no range field, so every living opponent this cast has not targeted is eligible; (b) a range field mapped to engagement or the range band.
   - Choice: (a). Intake accepts a homebrew leap range of 30 ft or more and refuses a shorter one, because the coarse band cannot honestly express it. ADR 0005 and the cast card disclose that the engine overstates who is in reach.
   - Maker: recommendation accepted. The subagent added the reason for the refusal.
5. **Who picks the leap target.**
   - Options: (a) in batch, the planner picks; in live, ids are named up front; (b) a live pending prompt (ADR 0004) for each leap; (c) the planner picks in live too.
   - Choice: (a).
     - In batch, the planner picks the eligible opponent with the highest expected damage value, using the scoring of the split-cast greedy spread.
     - In live, a party caster names 1 target id plus up to L leap ids in order, where L is `max` bound at the cast level. When a leap fires, it uses the next named id, skipping ids that are down.
     - A monster caster in live uses the planner pick.
     - When a leap fires in live with no named id left, it is lost and logged as a `leap` event with `skipped: no_target`.
   - Reason: this matches how split casts name their ids up front. (b) is exact but adds a mid-resolution prompt for one spell. The cast card discloses that the order is fixed before the rolls.
   - Maker: recommendation accepted. The subagent added the `skipped` event.
6. **Refused combinations (load errors).**
   - Choice: refuse `leap` on a non-`attack` effect, on an effect with no damage or with more than one damage entry, together with `explode` on the same effect, in a `split: true` entry and in a `repeat: true` entry. Also refuse `max` below 1, and more than one effect with `leap` in one entry (gemini seat, round 1), so that a cast has one chain, one id list and one chain value.
   - Reason: none of these has an SRD user, and their meaning is unclear.
   - Maker: recommendation accepted.
7. **Cantrips.**
   - Choice: refuse `max: "cast_level"` on a cantrip entry, because a cantrip has no cast level. A homebrew cantrip may use a fixed N.
   - Rejected: mapping cantrips to the caster's tier (`per_tier`). No SRD cantrip leaps.
   - Maker: recommendation accepted (round 2).
8. **Upper bound on a fixed N.**
   - Options: (a) no bound; (b) refuse N > 9; (c) cap N at the spell's highest cast level (the subagent's round-1 refinement).
   - Choice: (a). A fixed N counts leaps and is not tied to cast level, and the number of targets already cuts the chain.
   - Maker: the main thread recommended declining the subagent's own refinement, and the subagent withdrew it (round 2).
9. **Live id validation.**
   - Choice: a live cast takes 1 to 1+L ids. More ids are refused. A duplicate id is refused, including the primary target named again as a leap id. Fewer ids are fine: leaps past the named ids are lost and logged as skipped. In batch, the chain simply ends when targets run out, with no skipped event.
   - Maker: recommendation accepted. The subagent added the primary-target duplicate (round 2).
10. **"Targeted" on a miss.**
    - Choice: a creature counts as targeted once its attack roll is made, hit or miss, which follows the SRD "targeted only once by each casting".
    - Maker: recommendation accepted (round 2).
11. **Planner value.**
    - Options: the exact closed form; ignore the leap.
    - Choice: the exact form, chain value = Σ_k (Π_{j<k} q_j) · E[damage against target k].
      - Here q_j = P(normal hit on j) · p_match(n) + P(crit on j) · p_match(2n).
      - The targets come in planner order, and the chain is cut at `max` leaps or when targets run out.
      - A brute-force cross-check test covers the crit term and the case where targets run out before `max`.
    - Maker: recommendation accepted. The subagent added the two test cases.
12. **Determinism, logs, credit.**
    - Choice:
      - No extra draw happens when `leap` is absent or no match occurs. A golden-log test shows that the seeded logs of spells without `leap` stay byte-identical.
      - Each leap emits a `leap` event with the leap index, target, attack and damage. The event appears only for entries with `leap`.
      - `tally_casts` credits leap damage and control to the cast, as it does for `repeat`.
      - With `pc_dice = ask`, each leap's attack and damage dice prompt as normal draws.
    - Maker: recommendation accepted. The subagent added the golden-log test.
13. **Docs and release.**
    - Choice: the field is optional, so older files load unchanged and schema_version stays 1. The engine gets a minor bump.
      - Bullets go in ADR 0005 (closed vocabulary, with the range and order disclosures) and ADR 0014 (spell effects file).
      - CONTEXT.md gets the term **Leap**, worded with "cast level", not "slot".
      - No new ADR.
    - Maker: recommendation accepted.
14. **Build split.**
    - Options: one build ticket; vocabulary and spell as two tickets.
    - Choice: one regen ticket, blocked by "Build exploding dice, chosen damage type and Sorcerous Burst", which supplies the chosen type.
      - The planner change lands first.
      - The ticket then adds `chromatic-orb` at level 1, with `type: {"choose": ["acid", "cold", "fire", "lightning", "poison", "thunder"]}`, 3d8 plus 1d8 per cast level above 1, and `leap: {"max": "cast_level"}`.
      - It regenerates the spell baseline once and alone, then reviews the level-1 rows.
      - It regenerates the monster baselines only if the policy version actually moves.
    - Maker: recommendation accepted. The subagent added the order of work.

## Surfaced

- Build Chromatic Orb leap | task (regen) | blocked by Build exploding dice, chosen damage type and Sorcerous Burst

## Audit

- Mode: council-audit auto mode with two seats, claude (haiku) and gemini (gemini-4-neon). The gpt seat was skipped because Copilot had 18 credits left, which is not above the 20 needed.
- Round 1: claude APPROVE 8, gemini APPROVE 8.
  - Fixed, both seats: "understates by 22%" used the main attack as its base. Against the full spell value of 10.74 the figure is 18%, and the report and ticket now say 18%.
  - Fixed, gemini seat: the chain value now rests on independent leap rolls and linearity of expectation, and the f→9−f symmetry is kept only for the conditioning point.
  - Fixed, gemini seat: load now refuses more than one `leap` effect in one entry, so a cast has one chain, one id list and one chain value.
- Round 2 (confirming, after the fixes): claude APPROVE 9, gemini APPROVE 8. **APPROVE.**
  - Declined (minor, gemini seat): the ticket summary writes q_j with `P(hit)` where the report says `P(normal hit on j)`. The ticket links the report, whose Decision 11 is the exact form the build follows.

## Gate

Wayfinder-runner step 5 was run as the master ordered: commit without asking. The master merges.
