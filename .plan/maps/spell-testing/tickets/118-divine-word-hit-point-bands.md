---
id: 118
title: Divine Word hit point bands
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

Are Hit Point bands, as Divine Word applies them (`hp_gate` is never read by the engine), worth adding to the closed effect vocabulary, and how would the effect express them?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [078 Build save-or-suck condition spells](078-build-save-or-suck-condition-spells.md) (report: ../assets/078-build-save-or-suck-condition-spells-report.md, Surfaced). The piece is missing from the vocabulary; Divine Word was left out of the six modelled spells and a test pins its absence.

## Resolution

**Yes.** Hit Point bands join the closed vocabulary as a new effect, `hit_point_bands`. Six SRD spells and monster actions read a Hit Point threshold (Divine Word, Power Word Kill, Power Word Stun, Slaying Bow, Nightmare, Death Glare), and two of them, Power Word Stun (standard caster at levels 15 to 20) and Power Word Kill (17 to 20), do nothing in batch today. `hp_gate` cannot carry them: it holds one number and no "otherwise".

**Shape.**

```json
{"hit_point_bands": {
  "bands": [{"max": 100, "effects": ["dies"]}],
  "otherwise": [{"damage": {"dice": "12d12", "type": "psychic"}}]
}}
```

`bands` is not empty, each `max` is 1 or more and strictly ascending, and each band's `effects` is not empty. `otherwise` is optional (Divine Word has none).

**Reading rule.** When the bands element resolves, the engine reads each target's current Hit Points once. Temporary Hit Points do not count. The first band whose `max` is at or above that number applies, and only that band; above every band, `otherwise` applies. Effects listed before the bands element have already landed. A party member at 0 Hit Points is in the lowest band. Dead and Vanished targets are skipped. Thresholds are fixed numbers only.

**Placement.** Allowed at the top level of a spell or action, in an attack's `on_hit`, in a save's `on_failure`, and under an area. Refused at load: a band inside a band, bands in a zone, in `on_end` or in `delayed`, and bands directly in `on_failure` of a save whose own `damage` is not empty. That last one because `resolve_save` runs `on_failure` before the save's damage (`bench-core/src/engine/resolve.rs:368` and `:381`), so the bands would read Hit Points too early. "4d6, then dies at 20 or fewer" is written `on_failure: [damage, hit_point_bands]`.

**`dies`.** A new effect: Hit Points and temporary Hit Points go to 0, the creature is Dead (a party member too, with no death saves), its concentration ends with no save, and its summons vanish. A summon that is the target vanishes instead of being Dead. It is not damage, so resistance and massive damage play no part. It shares the end-of-life steps with `die_from_massive_damage`. Allowed in a band, in `otherwise`, and directly in a save's `on_failure`; refused elsewhere.

**`hp_gate`.** Refused when written, with an error that names `hit_point_bands`. `null` still parses, as with `repeat_save`. No file under `data/` writes a number.

**Repeat saves.** A bare `until_save` that is a direct element of a band, or of `otherwise`, takes the enclosing save's DC when the bands sit directly in `on_failure`, and the caster's spell save DC when they are at the top level of a spell entry, or under an area there, with no save around them (Power Word Stun has no first save). In a stat block's bands with no save around them, and in bands under `on_hit`, the DC must be written. `repeat_damage`, `save_count` and a spell-DC `escape` do not reach into a band, and a `scaling` row may not point at a bands element; all are refused until something needs them.

**Batch planner.** `effect_value` values the band the target is in now. `dies` counts as damage equal to the target's Hit Points, so the plan's kill credit applies when no save scales it down. The planner does not hold a spell until a target weakens. The policy version stays: ADR 0033 asks for a bump when a policy change can move outcomes, and the new arm is reachable only through entries and stat blocks whose own fingerprints change. `bench baseline verify --sample N` checks that claim. `RULES_EPOCH` stays for the same reason.

**Divine Word.** Modelled as a Bonus Action: a self-origin 30-foot area, a Charisma save, and four bands from the SRD 5.2.1 PDF (p. 125): 20 dies; 30 Blinded, Deafened and Stunned for 1 hour; 40 Blinded and Deafened for 10 minutes; 50 Deafened for 1 minute. The repo's `5e-SRD-Spells.json` lacks the 31-40 row, so the entry follows the PDF. The trip to the home plane for a Celestial, Elemental, Fey or Fiend is an agent clause. "Each creature of your choice" needs a new optional `spares: chosen` on an area, the word zones already use; without it `area_pick` counts allies engaged with a picked enemy as caught. `spares: opponents` on an area is refused for now.

**Left out.** Three SRD magic items also read a threshold (Mace of Disruption, Mace of Smiting, Nine Lives Stealer); no build here adds them. Sea Hag's Death Glare keeps its clause: it needs a `drop_to_zero` effect and a "one Frightened creature" requirement, and without the second it would drop any party member at 20 or fewer. Bloodied, percentage and Hit Point maximum thresholds stay agent clauses, with the reason given at intake. So does a save that deals half damage on a success and also has bands.

**Old saves.** No setting. A refold reads SRD entries from the embedded data, and the engine-version check already warns. Known cost: a live save where the agent applied Power Word Kill by hand would apply it twice on a refold.

**Records.** `CONTEXT.md` gains **Hit Point band** now. The first build writes the ADR 0005 bullet, with the resolve order and the no-bump reason. No new ADR.

**Tickets to add** (the master numbers them; this session leaves `map.md` alone).

1. **Build Hit Point bands**: task, AFK, regen. `hit_point_bands`, `dies`, the `hp_gate` refusal, the planner arm, the ADR bullet and the intake text ("fewer than N" is `max: N-1`; "N or more" goes in `otherwise`). `Effect::child_list` and `children_mut` return one field and one slice today, so they change to several, with a test that both visit the same nodes. Entries: Power Word Kill, Solar's Slaying Bow, and Incubus's Nightmare (Unconscious, 1 hour, `ends_on_damage`; the action to wake it stays a clause). Their damage moves from the save into `otherwise`. `strike_plan` keeps the first usable target in its ranking, so add a test with a high-Hit-Point top target and a second enemy under 100, and surface a ticket if the pick is plainly bad.
2. **Build Power Word Stun with bands**: task, AFK, regen, blocked by 1. The repeat-save DC through a band, and the entry: 150 or fewer Stunned with a Constitution repeat save, otherwise Speed 0 for `rounds: 1`, which ends when the caster's next turn starts.
3. **Build Divine Word**: task, AFK, regen (a new entry needs its spell-lift row), blocked by 1. `spares: chosen` on areas, the entry, and `divine-word` taken out of the absence test (`bench-core/src/spell/tests.rs:532`).
4. **Areas of chosen creatures spare allies**: task, AFK, regen, blocked by 3. Sweep the modelled area spells whose text lets the caster choose targets (Slow is one) and add `spares: chosen`. Separate because it moves unrelated rows.
5. **Effects that need a condition on the target**: grilling. Sea Hag's "one Frightened creature" and `drop_to_zero`.
6. **Creatures that leave the fight**: grilling. Banishment and Divine Word's trip to the home plane.
7. **Death Ward**: grilling. Dropping to 1 Hit Point instead of 0, and negating an instant kill (`dies`: Solar's Slaying Bow and homebrew). The standard healer has the spell with no effects.

Report: [118 report](../assets/118-divine-word-hit-point-bands-report.md).

Timing: wall 12m, active 11m, user 0s, wait 39s, blocked 0s | grill 6m, audit 4m (2 rounds), handoff 31s | tools 104 (38 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 149k | cost $5.36 opus-5-5 + $0.00 haiku-5-5
