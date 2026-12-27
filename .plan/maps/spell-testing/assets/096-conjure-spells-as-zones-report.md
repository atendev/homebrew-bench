# 096 Conjure spells as zones: decision report

Auto mode. The main thread wrote the questions and recommendations; a sonnet grilling subagent decided them over two rounds (15 + 6 questions). Every recommendation was accepted; the subagent's added flags are folded in. Council: two seats (gpt skipped, Copilot credits 18 <= 20).

| # | Question | Options | Choice | By |
|---|---|---|---|---|
| Q1 | Woodland Beings overlap with 088 | 088 keeps it / move to 096 | 088 keeps it as 080 placed it; 081's listing superseded | subagent (rec) |
| Q2 | Conjure Animals shape | Cube 30 / Sphere 15 | Placed zone, Cube 30 (class 4), on [enter, end_turn], no appear, spares chosen, Dex 3d10 no damage on success; Str-save Advantage as agent clause; over-catch recorded as known limit | subagent (rec + flag) |
| Q3 | Moving the pack/pillar | `move: with_caster` re-pick / static + agent clause / aura | `move: with_caster`, batch re-pick of the cast's area pick; dropped members keep "until the spell ends" conditions | subagent (rec) |
| Q4 | Re-pick timing | start of caster turn / end | Start, before its action (batch simplification of mid-turn move) | subagent (rec) |
| Q5 | Live mode | reuse `zone enter/leave` / new `zone move` | Reuse | subagent (rec) |
| Q6 | Conjure Elemental shape | `hold: 1` / `pick: 1` / agent clause | Static placed zone Cube 20 (class 3), on [enter, start_turn], `hold: 1`, Restrained `until_save` dex + concentration | subagent (rec) |
| Q7 | Elemental 4d8 on failed repeat | block on 106 / second zone / agent clause | Block on 106; agent clause if 106 rejects | subagent (rec) |
| Q8 | Elemental element | one variant Thunder / best-of at cast | Thunder (6 of 341 SRD monsters resist; Lightning 30, Cold 47, Fire 56) | subagent (rec) |
| Q9 | Repeat save vs zone start_turn same turn | repeat first, counts as affected | Accepted | subagent (rec) |
| Q10 | Conjure Celestial shape | two zones + `spares: opponents` / `ally_effect` / searing only | Two zones on one shared roster; batch never moves pillar only to heal | subagent (rec) |
| Q11 | Minor Elementals mechanism | 079 rider + `within` gate / `source_hit` moment / empty-on aura | 079 rider with `within` gate; 079 must double on crit and take upcast dice | subagent (rec) |
| Q12 | Minor Elementals type | fixed Acid / best-of per target | Fixed Acid (21 of 341), choice as agent clause | subagent (rec) |
| Q13 | Planner | as placed zones; hold like pick N; heal netted; rider value | Accepted; re-pick upside unvalued (known); policy bump | subagent (rec) |
| Q14 | Upcast | entry-level extra_dice | Accepted; build verifies Heal-in-zone and repeat damage | subagent (rec) |
| Q15/R1 | Build tickets | one engine ticket / split | Split: movable zones; held and ally-only zones; Animals+Celestial; Elemental; Minor Elementals; own ADR/CONTEXT subsections | subagent (flag + rec) |
| R2 | Hold scope | everywhere until condition ends | Accepted, also stops when the zone ends | subagent (rec + flag) |
| R3 | Loader rules | — | `move` only on target_point; `hold` >= 1, not on aura, effect must apply a condition; `spares: opponents` refused without an ally-side effect | subagent (rec + flag) |
| R4 | Re-pick on cast turn | none / yes | None; starts next caster turn | subagent (rec) |
| R5 | Hand checks | — | Animals two-turn re-pick incl. keep-all fires nothing; Celestial split; Elemental hold, reopen, no same-turn re-save | subagent (rec + flag) |
| R6 | 090 overlap | reuse `move` / second mechanism | 090 reuses `move` with an action gate | subagent (rec) |

## Audit

Round 1: COUNCIL APPROVE | round 1 | claude 8 | gemini cancelled | gpt skipped. The Gemini seat stalled waiting on a command approval it could not get in auto mode and was cancelled, so the gate ran on the Claude seat alone (single-seat rules: every problem fixed, rebutted or declined as clearly minor).

Declined minor problems:
- claude r1: Minor Elementals holds no zone, only a rider gate. Declined: the ticket's own question says it waits on 079's riders, 080 already called it "an aura read by a damage rider", and the resolution states the shape and the reason openly.

## Surfaced

1. Build movable zones (task, AFK, blocked by nothing; not regen)
2. Build held and ally-only zones (task, AFK, blocked by nothing; not regen)
3. Build Conjure Animals and Conjure Celestial (task, AFK, blocked by 1, 2, 086; regen)
4. Build Conjure Elemental (task, AFK, blocked by 2, 086, 106; regen)
5. Build Conjure Minor Elementals (task, AFK, blocked by 079; regen)
Note for 090: reuse `move` for Moonbeam's action-gated move.
