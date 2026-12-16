# 105 Sorcerous Burst exploding dice — decision report

Grilling ticket, auto mode. The main thread wrote the questions, the options and a recommendation for each. A sonnet grilling subagent decided them over two rounds. A council audits the result. No engine code was written.

Evidence the main thread read:
- `Damage` (bench-core/src/effect.rs:306) is shared by stat blocks and spell entries.
- `bind_effect` binds the cast context, including `heal_bonus` = spellcasting modifier, and cantrip upgrade dice (engine.rs:1955, the test at 5051).
- `roll_dice` draws per die through `player_roll_in` (engine.rs:3955).
- The tactics policy scores expected damage with resistances (tactics.rs:2771, 4805).
- ADR 0022 keeps choices on the `bench action` command.
- SRD 5.2.1 text of Sorcerous Burst, Chromatic Orb and Spirit Guardians.
- The SRD scan for chosen damage types: Chromatic Orb, Dragon's Breath, Glyph of Warding and Conjure Minor Elementals, none of them modelled.

## Decisions

1. **Worth adding?**
   - Options: (a) both; (b) chosen type only; (c) neither; (d) approximate the spell with a fixed type and plain 1d8.
   - Choice: (a).
   - Reason: four more SRD spells use a chosen type, and the pick matters against Resistance. An exploding d8 averages 5.14, not 4.5, a 12% understatement. The cost is one new optional field (`explode`) and a backward-compatible widening of `type`.
   - Maker: main-thread recommendation, accepted by the grilling subagent.
2. **Chosen type shape.**
   - Options: (a) `type` takes one type or `{"choose": [...]}`, resolved at bind; (b) a spell-level `damage_choice` plus a marker; (c) a parallel `type_choices` field.
   - Choice: (a), with one choice per cast, the same list on every choice entry, and load refusing a named `extra_dice` filter on a choice entry.
   - Maker: recommendation accepted. The subagent added the refusals for an empty or duplicated list, and type resolution before scaling.
3. **Who picks.**
   - Options: a policy pick by summed multiplier with ties to list order; always the first listed; random; live defaulting to the policy pick.
   - Choice: the policy pick in batch, and `--damage-type` in live mode, refused when missing or invalid.
   - Maker: recommendation accepted. The subagent added a refusal of the flag on an ability with no choice.
4. **Exploding dice shape.**
   - Options: (a) `explode: {cap: spellcasting_modifier | N≥1}` on the maximum face; (b) a threshold field as well; (c) uncapped allowed.
   - Choice: (a). Homebrew with any other shape is refused at intake.
   - Maker: recommendation accepted.
5. **Exploding semantics.**
   - Options: chaining or no chaining; a per-roll cap or a per-cast cap shared across targets.
   - Choice: explosions chain. The cap covers every die of the entry in one roll, critical dice included, and explosion dice are not doubled. A cap of 0 or less means no explosions. The reroll is always taken. The SRD makes it optional, but an extra die only ever adds damage at no cost, so taking it is the dominant choice. ADR 0005 and the cast card disclose the simplification. This was added in council round 1 after the claude seat flagged it. Each explosion is one per-die draw, and with `pc_dice = ask` it prompts "explosion k of c". The cap is per damage roll, and the divergence on multi-target spells is disclosed. An area spell with exploding dice comes back to design review.
   - Maker: recommendation accepted. The subagent added the design-review rule (round 2).
6. **Expected value for the policy.**
   - Options: the exact closed form; ignoring explosions.
   - Choice: the exact form (s+1)/2 · (n + Σ_{j=1..c} P(Bin(n+j−1, 1/s) ≥ j)), with a brute-force cross-check test.
   - Maker: recommendation accepted. The subagent added the cross-check.
7. **Determinism.**
   - Choice: no extra draw is made without `explode` or a maximum roll. A seeded Fire Bolt log stays byte-identical, and a cap-0 Sorcerous Burst draws what a plain 1d8 draws. The monster baseline is not regenerated. `exploded` is serialized only on entries that have `explode`, so other logs do not change (council round 1, gemini seat).
   - Maker: recommendation accepted, plus the cap-0 test from the subagent.
8. **Bind order.**
   - Choice: type, then upgrade and `extra_dice`, then the cap. A level-5 test pins it.
   - Maker: recommendation accepted.
9. **Die size.**
   - Choice: refuse `explode` on dice with fewer than 2 sides.
   - Maker: recommendation accepted. The subagent's flat-dice refusal was declined: `dice` is always `NdM`, so a flat value cannot occur.
10. **Release and docs.**
    - Choice: an optional `explode` field and a `type` widening that keeps every existing entry parsing and serializing unchanged (council round 1, gemini seat), so schema_version stays 1 and the engine gets a minor bump. Bullets go in ADR 0005, 0012 and 0022, and the terms go in CONTEXT.md. No new ADR.
    - Maker: recommendation accepted.
11. **Build split.**
    - Options: one build ticket; vocabulary and spell as separate tickets.
    - Choice: one ticket, which regenerates the spell baseline once and alone and reviews the cantrip-tier rows after the regen.
    - Maker: recommendation accepted, plus the review step from the subagent.
12. **Left out.**
    - Chromatic Orb's leap goes to its own grilling ticket.
    - Dragon's Breath waits on "Actions a spell grants while it lasts".
    - Maker: main thread.

## Surfaced

- Build exploding dice, chosen damage type and Sorcerous Burst | task (regen) | blocked by Sorcerous Burst exploding dice
- Chromatic Orb leap on matching dice | grilling | -

## Audit

- Mode: council-audit auto mode with two seats, claude (haiku) and gemini (gemini-4-neon). The gpt seat was skipped because Copilot had 18 credits left, which is not above the 20 needed.
- Round 1: claude DISAPPROVE 7, gemini DISAPPROVE 7.
  - Fixed, claude seat: the optional reroll was always taken without disclosure. It is now disclosed with a reason.
  - Fixed, gemini seat:
    - The `type` change is now described as a widening, not an optional field.
    - `exploded` is serialized only on exploding entries.
    - A load-refusal test for a `cap` below 1 is added.
    - The engine version bump is recorded.
  - Rebutted, claude seat: the surfaced build ticket has no number. The master numbers and creates tickets.
  - Declined, claude seat: the HITL ticket was closed on model decisions. Auto mode was ordered by the master and is disclosed.
- Round 2: claude APPROVE 8, gemini APPROVE 10. **APPROVE.**
  - Declined (minor, claude seat): "ADR 0005 and the cast card state the rule" is in the present tense. The Docs section makes those edits build deliverables, so the bullet is the build's spec.
  - Declined (minor, claude seat): live play has no engine path to decline an explosion. Declining only lowers the caster's own damage, and the agent can adjust in the rare narrative case.
- Gate: wayfinder-runner step 5, run as the master ordered: commit without asking. The master merges.
