---
id: 274
title: What is Charmed worth to the batch planner?
type: grilling
mode: HITL
blocked_by: [273]
claimed_by: wfm-spell-testing-1798449536
claimed_at: 2026-12-31T07:38:00Z
---

## Question

The planner counts Charmed as half the target's threat, but the ban only moves that threat to someone else. What should it be worth?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [262](262-should-charmed-stop-its-bearer-attacking-the-charmer.md), "Tickets to add" item 2 (report: ../assets/262-should-charmed-stop-its-bearer-attacking-the-charmer-report.md).

## Answer

**It depends on who is left to attack and on whether damage ends the charm.** Charmed is worth all of the target's threat when only its charmers are left standing. Otherwise it is worth 0.5 x `q` of that threat, where `q` is the chance the condition survives one damage event. So Charm Person and Charm Monster are worth nothing while someone else stands, and a charm that damage can't end keeps today's 0.5. Resolved in auto mode: an opus grilling subagent decided 11 questions in one round. [Report](../assets/274-what-is-charmed-worth-to-the-batch-planner-report.md), [probe tables](../assets/274-probe-results.md), [script](../assets/274-probe.py), [patch](../assets/274-probe.patch).

**Why.** The question's premise is half right. When damage ends the charm, the caster's side must either spare the creature or free it, so moving its attacks buys nothing. When the side can keep hitting the charmed creature, keeping its attacks off the caster wins fights. Win lift in points, probe copies with no creature type limit, 200 fights per panel member, 95% interval:

| Copy | Party level | Today (0.5) | 1.0 alone, else 0 | 1.0 alone, else 0.5 | Decided rule |
|---|---|---|---|---|---|
| Ends on damage | 1 | -2.3 [-3.5, -1.1] | -0.9 [-1.6, -0.2] | -2.8 [-4.0, -1.5] | +0.2 [-0.4, +0.9] |
| Ends on damage | 3 | -4.0 [-5.3, -2.6] | -1.5 [-2.1, -0.9] | -4.3 [-5.7, -3.0] | -0.5 [-1.0, +0.1] |
| Ends on damage | 5 | -6.0 [-7.4, -4.5] | -0.8 [-1.2, -0.3] | -5.9 [-7.4, -4.4] | -0.4 [-0.9, +0.0] |
| Damage can't end it | 1 | +12.8 [+11.2, +14.4] | +6.9 [+5.8, +8.1] | +13.7 [+12.0, +15.3] | the same as the column before |
| Damage can't end it | 5 | +4.8 [+2.8, +6.7] | +2.4 [+1.7, +3.2] | +7.4 [+5.4, +9.3] | the same as the column before |

The harm from casting Charm Person is much smaller, not gone: at party level 5 the single-monster fights still lose 1.2 points [-2.1, -0.4]. A Compulsion-like copy gets worse above 0.5 (-2.5 at 1.0 against -0.5 at 0.5, party level 7). Irresistible Dance reads 0.0 at every price tried, so it shows no harm and proves nothing.

### The price (decided in auto mode)

1. **Alone.** A bearer is alone when it has no Active opponent that is not one of its charmers. Its charmers are the recorded sources of its Charmed conditions, plus the caster being scored. Downed creatures don't count as someone else. Summons, unseen creatures and creatures out of reach do. One shared check serves the price and both fixes below. It reads the recorded conditions itself, because `engine::charmers()` returns nothing for a bearer that can't act.
2. **Price.** 1.0 when alone, else 0.5 x `q`, with `q` from `survives_damage`. The hold chance and the rounds still multiply it. A save on damage therefore counts `q` twice, on purpose: once for the coming turn and once because the side has to hold back. No probe tested a `q` between 0 and 1.
3. **Lost actions.** A Charmed whose `while` takes Actions keeps at least `NO_ACTION_FACTOR` (0.75). The probe patch drops this, so don't copy it.
4. **Second round when alone.** It is also multiplied by `q`, because the charmer's own next attack would end the charm. Only the Charmed factor is scaled.
5. **First target when alone.** `only_held_left` counts an alone bearer as held, so the first target of a strike, area or zone plan is free to wake. Without this the last caster is charged for attacking a creature that can't attack back.

### The other readers of the price (decided in auto mode)

- **Threat average.** `threat_unnested` leaves the charmers out for each ability the ban bars and divides by the foes that remain, and that ability is worth 0 when none remain. Heals and other allowed uses still count every foe. `attack_share_of` does the same; the probe did not test that part. An alone bearer then has 0 threat and ranks last, which is right while another opponent can act.
- **Concentration keep.** `concentration_keep` skips a charmed foe's abilities that the ban bars against the caster. Today it still counts that foe's area saves. Not probed.
- **Focused.** `damage_events` calls a target focused when no other opponent can act. It uses the same check as the free first target, so an alone bearer no longer counts as another opponent there. Not probed.
- **Wake cost.** It reads the same price from the target as it stands. A creature under Charm Person has no wake cost while others stand, so allies attack it at its normal rank. This amends 160 and 176, which had it attacked last.
- **Escape.** `choose_escape` reads the same price in both its branches, since a grapple's `also` can hold Charmed. It must read it before it removes the condition, or the alone case never shows.
- **Irresistible Dance and Compulsion** take the rule with no special price: 0.5, or 1.0 when alone. Dance's other modifiers are priced beside it as now. **Dominate** takes it too until 261, where `controlled` prices itself higher and wins as the highest factor.

### Known biases, for ADR 0012

- A long charm that damage can't end is priced too low from party level 7. At level 9 its lift is +2.2 at 0.5 and +13.5 at 1.0; at level 15, +0.3 and +10.4. The two-round horizon is the likely cause, which no probe isolated. No SRD spell in the effects file has this shape, but homebrew could.
- The price when alone also counts the bearer's healing, which the ban does not stop.
- The price ignores reach, and whether the charmer was the one the bearer would have attacked.

### Records (decided in auto mode)

- The `charmed` feature epoch goes from 1 to 2. No `POLICY_VERSION` bump, no `RULES_EPOCH` bump, and no vintage step, because only batch calls the planner. This holds only if a fight with no Charmed condition takes the old path exactly.
- The build adds a paragraph to ADR 0012 and amends its hold chance and wake cost paragraphs. No new ADR and no new term in `CONTEXT.md`.

### Excluded

- 0.5 always: the ends-on-damage copy loses up to 6 points.
- 0 while others stand, whatever the charm: it halves the lift of a charm that damage can't end.
- 0 when alone too, for a charm that damage ends. The probe can't tell this apart from the decided rule: such a spell is never cast, so its lift is 0, and the decided rule's intervals all include 0. 1.0 is kept on reasoning: with only charmers left, the bearer loses its whole turn's attacks, and one rule then covers both kinds of charm.
- The measured fall in average threat: no better than 0 for one kind of charm, and worse than 0.5 for the other.
- 0.75 or 1.0 while others stand: better for the long charm at high levels, worse for Compulsion's shape.
- Counting only opponents within reach: the price would change with every move.

### Tickets to add

The master numbers them; this session leaves `map.md` alone.

1. **Build the Charmed price**: task, AFK, regen, not blocked. Everything above. It blocks 261, which changes the same planner files and prices `controlled` on top. It should also land before 259 and 275, or their rows go stale twice; that is a preference. If several share one regen, record this ticket's own before and after lifts first. Tests:
   - the price: 0, 0.5, 0.5 x `q` and 1.0, and 0.75 kept when Actions are lost
   - alone: two charmers, a downed ally, a summon, an unseen ally, and a recorded charmer plus a new caster
   - the second round scaled only when alone, and only on the Charmed factor
   - no wake cost under Charm Person while others stand; a free first target when alone, for a strike, an area and a zone; no free target when another enemy can act
   - threat: harm skips the charmer, heals still count, no division by zero
   - the concentration estimate ignores a charmed foe's area against its charmer, and an alone bearer does not stop another target from being focused
   - Charm Person's 0 does not hide a Frightened or Restrained factor on the same target
   - escape: an alone bearer tries it, one with other targets does not, and a grapple with Charmed in `also`
   - one caster against one charmed creature ends before the round cap
   - Hypnotic Pattern scores as before. Compare its lift rows directly, because the 40-row canary may not draw one

   Regenerate only the rows `bench baseline status` names, then run `bench baseline verify --sample 40 --threads 4`. If a row without the feature moves, stop: a full regen needs the user's say-so. The probe copies have no creature type limit, so the shipped rows will differ from the table.
2. **What is a long charm that damage can't end worth?**: grilling, blocked by ticket 1. From party level 7 the 0.5 understates it by up to 11 points, and this tool exists to rate homebrew. Low priority: no shipped spell needs it.
