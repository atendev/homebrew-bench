---
id: 104
title: Eldritch Blast multi-beam targeting
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

Is per-beam targeting (one attack roll per beam, beams spread over targets) worth adding to the closed effect vocabulary, and how would the effect express it?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [077 Build plain save-damage spells](077-build-plain-save-damage-spells.md) (report: ../assets/077-build-plain-save-damage-spells-report.md, Surfaced). Eldritch Blast was left out of the eight modelled spells because the vocabulary cannot express it; a test pins its absence.

## Resolution

Auto mode, two grilling rounds (main thread asked, a `sonnet` grilling subagent answered; Q20 and Q21 settled by the main thread). Report: [104 report](../assets/104-eldritch-blast-multi-beam-targeting-report.md). SRD 5.2.1 text read from `data/srd/2024/5e-SRD-Spells.json`.

**Yes, model Eldritch Blast exactly: one attack roll per beam, beam count by cantrip tier.** A single attack with multiplied dice gets variance and crits wrong, and with 125's damage riders a Hex on a level-11 Eldritch Blast fires on each of three hits, not once. Each beam is its own attack effect, so each rolls its own d20 and crits on its own (`resolve_effect` already rolls per attack effect).

**Vocabulary 1: cantrip tier scaling (`per_tier`).**

- `ScalingRule` takes `per_tier` as an alternative to `per_slot`, holding any of the four `Scaling` kinds. `per_tier` is allowed only on a level-0 entry; `per_slot` is refused on a level-0 entry (dead today: no cantrip has a scaling rule).
- The tier step is 0, 1, 2 or 3 at caster level 1, 5, 11 and 17, read from the stat block's `level` exactly as `cast_context` reads it now. No level means step 0. Counts are per step, so Eldritch Blast (`extra_effects` count 1) has 1, 2, 3 and 4 beams.
- An entry with any `per_tier` rule turns off the automatic cantrip dice multiplier for the whole entry. It states all its growth; dice growth is an `extra_dice` `per_tier` rule beside the others. Cantrips with no `per_tier` rule keep the automatic multiplier.

**Vocabulary 2: split casts (`split: true`).**

- A **split cast** maps target ids to effects: effect i resolves against its own id. The cast takes either 1 id (every effect at it) or exactly N ids, where N is the effect count at the cast level and tier, in effect order. Ids may repeat. Any other count is refused with one sentence ("takes 1 or N targets").
- A split entry holds only top-level `attack` effects whose own effect-level `target_count` is 1, and `damage` effects, in any mix. Anything else (area, zone, save, modifier, heal, cast, delayed) is refused. A one-effect entry is allowed; at one effect, 1 id is the only form.
- The entry-level `target_count` cap (ADR 0023) is refused on a split entry. The count has one reader. (The effect-level `target_count` on each attack stays and must be 1.) An `extra_targets` scaling rule (`per_slot` or `per_tier`) is refused on a split entry too; split entries grow by `extra_effects` only.
- Ids are declared with the action, as whole actions require (ADR 0004). A beam whose target dropped earlier in the volley is wasted unless the `retarget_downed` house rule is on. This is a known bias.
- Every count check reads the caster: live `bench action`, `bench spell --caster` and batch `fill_cap` pass the caster's stat block into the count, because `check_target_cap` today resolves effects with no block and would read one beam at level 5. Without a caster the cast card prints the tier table ("1 beam; 2 at level 5, 3 at 11, 4 at 17"), and `bench action` with no caster level counts step 0 and says so.

**Entries.** Eldritch Blast: one attack, 1d10 Force, range 120, `per_tier` `extra_effects` 1, `split: true`. Scorching Ray: `split: true`, its distribute clause removed; slot 3 takes 1 or 4 ids. Magic Missile: gains `split: true` and loses its entry-level `target_count: 1` cap and its override clause (reverses 021's workaround; old saved states keep their copied entries, and absent keys default, so no fingerprint or migration change). The pinned-absence test drops `eldritch-blast`.

**Batch.** A split plan spreads greedily at plan time: for each effect in order, take the hostile that maximizes min(expected effect damage, expected HP left after the plan's earlier effects). Expected damage for an attack is hit chance × its damage plus, against a creature carrying the caster's mark (125), hit chance × the rider average, both crit-weighted and after resistance, and the average for `damage` effects, which never carry riders (riders fire only on attack-roll hits). Ties go to the primary target, then the lowest id; a zero-value effect goes to the primary target. It is a deterministic heuristic, not an optimum. Policy version bump and regen. The party caster keeps Fire Bolt; Eldritch Blast gets its own spell-lift cantrip rows.

**Intake.** The intake reference changes: other cantrip growth is written as `per_tier` rules, not an agent clause; text that lets the caster direct copies at the same or different targets, or says "separate attack roll for each", is a split cast. The automatic multiplier and the "no cantrip growth" flag stay.

**Out of scope.** Agonizing Blast, Repelling Blast and other invocations: class features, which a stat block models as its own attack.

**Build.** One ticket, "Build split casts and cantrip tier scaling", blocked by "Build on-hit damage riders": the two keys and their checks, engine id mapping, caster-aware count checks, cast card, planner spread and policy bump, the three entries, intake doc, a new ADR (amends 0023 for split entries; cantrip growth in `cast_context`), CONTEXT terms "split cast" and "cantrip tier", and a regen. Tests: Eldritch Blast at tiers 1 to 4; Eldritch Blast with Hex (three hits, three rider rolls); Magic Missile darts with Hex carry no rider; Scorching Ray at slot 3 takes 1 or 4 ids and refuses 2; the refusal sentence; the card's tier table; planner concentrates on a hexed target, and spills overkill onto a second hostile. One ticket, because Scorching Ray and Magic Missile change the moment they become split; staging would leave a half-state baseline or need two regens.

Rejected: dice-multiplied single attack (wrong variance, crits and riders); reusing `per_slot` on cantrips (overloads a key); an entry `cantrip_growth` flag (can't express targets or mixed growth); fewer ids than effects with leftovers at the last id (surprising tails); a distinct-id `target_count` beside split (second reader); per-beam live prompts (break whole actions); resolve-time redirect in batch (duplicates `retarget_downed`).

Timing: wall 8m, active 6m, user 0s, wait 1m, blocked 0s | setup 1m, grill 3m, audit 3m (2 rounds) | tools 58 (8 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 140k | cost $2.62 opus-5-5 + $0.13 sonnet-5-5 + $0.01 haiku-5-5
