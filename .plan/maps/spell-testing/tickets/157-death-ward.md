---
id: 157
title: Death Ward
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: true
---

## Question

How should Death Ward work: dropping to 1 Hit Point instead of 0, and negating an instant kill (`dies`)? The standard healer has the spell with no effects.

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [118 Divine Word hit point bands](118-divine-word-hit-point-bands.md) (decision in its Resolution).

## Resolution

**A ward is a timed modifier the engine spends the next time its bearer would drop to 0 Hit Points.** Death Ward gets a real entry, so batch can cast it and live play no longer needs the agent to step in.

**Shape.** A new `ModifierTarget`, `death_ward`, with the change `none`:

```json
{"timed_modifier": {"target": "death_ward", "change": "none", "duration": {"hours": 8}}}
```

The bearer, the expiry, the pre-cast and the rule that same-spell modifiers do not stack come with the modifier. A general "Hit Point floor with N uses and a save" was rejected: Undead Fortitude is a save that never ends, so nothing else fits it. Undead Fortitude and Relentless Endurance stay clauses. The ward goes before them, because the engine applies it at the drop.

**What spends it.** One shared check. The first two cases need an Active creature; `dies` is also caught on a creature already at 0:

- Damage: Hit Points become 1. This covers massive damage that would kill an Active creature on its drop to 0. Temporary Hit Points soak first, as now.
- `drop_to_zero`: Hit Points become 1. Temporary Hit Points stay.
- `dies`: nothing changes. Hit Points and temporary Hit Points stay. The ward is spent only when `dies` would land, not when the save is passed.

`vanishes` is not a kill, so a ward does not stop it. On a creature already at 0, damage, death save failures and massive damage do not touch the ward, since there is no drop. A `dies` on that creature is negated and leaves it at 0.

One event spends one ward. Two wards never merge: the engine reads one same-named modifier at a time (`modifiers_on`, `bench-core/src/encounter.rs:713`), and the other stands for the next drop. A later hit of the same Multiattack is its own damage event and can down the creature from 1.

**Order.** In `apply_damage` (`bench-core/src/engine/damage.rs:3`) the check runs after the Hit Point loss and before the damage hooks, and `drops` becomes false. So a concentrating bearer rolls its Constitution save instead of losing concentration, a warded summon stays, and an on-damage repeat save still rolls. In `die_outright` it runs before Hit Points are set to 0 and before the summon hook. In `drop_to_zero` it runs before the summon case. `fall_at_zero` alone is too late: the hooks have run by then, and `dies` never reaches it. The `damage` event keeps its full amount, and a `death_ward` event that names the ability follows it. Spending the ward fires the modifier's `on_end`, as expiry does. It ends that modifier only.

**Load rules.** `death_ward` takes only the change `none`. It is refused with `ends_on_damage`, and the error says why: the hit it exists for would strip it. It counts as helpful wherever the code sorts helpful from harmful (`bench-core/src/effect.rs:1636`, `harmful` in `bench-core/src/engine/pre_cast.rs:172`). A homebrew ward without the instant-kill half, or one whose spell has other effects that end with it, says so in a clause.

**Batch price.** A term in `modifier_term`, counted once and not per round, in `survival`:

- The value is one landing hit: the largest average attack hit an opponent has ready (`incoming_rolls(bearer, Attacks(Any)).1`, the number Shield is capped by), or the expected save damage when no opponent has an attack. A creature left at 1 falls to the next hit, so a ward costs the enemy about one more hit. Heals are also counted in Hit Points saved.
- It applies only when the bearer is likely to drop in time: its opponents' summed damage per round, times the smaller of the modifier's own `horizon` (at most `BUFF_HORIZON`) and `rounds_left`, is at least its Hit Points plus temporary Hit Points. Otherwise it is 0.
- It is 0 on a bearer that already has any `death_ward`, whatever the source.
- Many bearers tie, since one monster has one largest hit. When the ability holds a `death_ward`, candidates are ordered by threat, then the caster, then the lower id. Other buffs keep their tie rule, so their rows do not move. `rank_buff_bearers` uses the same order.
- Monster casters price it the same way. No committed fixture has the spell.

The spell is still cast in the fight, as [Casts before an encounter](024-casts-before-an-encounter.md) decided, so its row measures a mid-fight cast and not the usual morning cast. A `never_cast` row is a possible honest result.

**Pricing against a warded creature.** The planner and the engine read one predicate. `dies` is worth 0 there and does not count as removing the target (`removes`, `bench-core/src/tactics/hold.rs:17`), so the other effects in the list count. `drop_to_zero` is worth Hit Points minus 1, and never below 0. A plan that deals one damage event (a single attack, an area, an Opportunity Attack) earns no kill bonus (`bench-core/src/tactics/plan.rs:135` and `:175`, `bench-core/src/tactics/reaction.rs:33`). A Multiattack keeps today's rule, a known limit. Healing a creature left at 1 needs no new rule.

**Versions.** No `RULES_EPOCH`, feature epoch, policy version or rules vintage step, as in the Hit Point band and `drop_to_zero` builds (ADR 0005). Only inputs that hold the new modifier reach the new code, and their own fingerprints change. `bench baseline verify --sample 40 --threads 4` checks the claim. Known cost: an old live save where the agent applied Death Ward by hand diverges on replay.

**Records.** `CONTEXT.md` gains **Death ward** now. The build adds a bullet to ADR 0005 (the modifier, the order, the no-bump reason) and one to ADR 0012 (the price and its limits). No new ADR.

**Ticket to add** (the master numbers it; this session leaves `map.md` alone).

1. **Build Death Ward**: task, AFK, regen. The `death_ward` target, the shared check, the load rules, the planner terms, and the `death-ward` entry with both clauses removed. The spell intake reference gets the modifier and the ward-first line. Tests: massive damage on a warded creature; a ward cast at 0, then a heal and a drop; two wards; a warded concentrating caster; a warded summon; `dies` at full Hit Points and at 0; `drop_to_zero`; a passed save keeps the ward; the refusals; each price rule above. The standard healer has the spell at levels 7 to 20, so its rows go stale. The tests for the one-event kill bonus cover a single attack, an area and an Opportunity Attack. Name the stale rows with `bench baseline status`, and regen last.

Report: [157 report](../assets/157-death-ward-report.md).

## Handoff

- **Branch:** `t3/death-ward-auto-mode`, at the `wip:` commit that adds this section. Not pushed, no PR.
- **Done:** both grilling rounds (nothing left open), the Resolution above, the report in `assets/157-death-ward-report.md`, and the **Death ward** term in `CONTEXT.md`. Ticket frontmatter is still open and claimed.
- **Audit:** round 1 of 5 used. Two seats, because Copilot has 17 credits left and `gpt` was skipped by auto mode. claude (haiku) APPROVE 8; gemini APPROVE 8. No blocking problem.
  - gemini, three minor, all fixed after its verdict and not re-checked: massive damage wording, the "Active creature" framing above `dies`, and the cutoff now uses the modifier's own `horizon`.
  - claude, one minor, rebut or decline: it had not checked the `never_cast` row or healer levels 7 to 20. Evidence: `data/baseline/spell-lift.json` has `death-ward` as `never_cast`, and 14 files under `data/party/standard` cast it.
- **Left, in order:**
  1. Audit round 2, a confirming round on the changed hunks for both seats.
  2. Add the verdicts and the declined problem to the report.
  3. Run the runner's Timing close (`--slug spell-testing --ticket 157 --name 'Death Ward'`).
  4. Delete this section, set `status: closed` and `claimed: false`, commit, push.
  5. Open a PR against `wayfinder/spell-testing-master`, link it, and return DONE with the Decisions line and one surfaced ticket: Build Death Ward, task, no blocker. Leave `map.md` alone.
- **Read first:** this file and the report. Source is needed only to answer the council: `bench-core/src/engine/damage.rs`, `bench-core/src/tactics/value.rs:442`.
