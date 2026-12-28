# Open spell tickets after the engine overhaul

Checked on 2026-12-28 at main `e5c33d79` (engine 0.1.119, `POLICY_VERSION` 21, `RULES_EPOCH` 4). Nothing was built, tested or regenerated. Three Sonnet agents did the per-ticket code lookups. The claims that change what gets built were checked again by hand, but not every line of theirs.

## Counts

49 open tickets: **27 VALID, 22 UPDATE, 0 DONE, 0 DROP.**

## Table

| Ticket | Verdict | One line |
| --- | --- | --- |
| 098 sealed-off enclosures | UPDATE | Rebuild on main and copy from the draft; do not rebase |
| 099 seal planning and entries | UPDATE | No policy version bump; the planner reads seals through `engine::query` |
| 103 skill: barriers and terrain | UPDATE | Caster-turn text already written; walls, seals and the refusal are not |
| 112 Conjure Animals, Celestial | UPDATE | The planner needs more work than stated: zone healing and spared allies |
| 113 Conjure Elemental | UPDATE | The engine cannot roll a repeat save at the start of a turn |
| 114 Conjure Minor Elementals | UPDATE | The planner does not value bearer riders at all |
| 126 Stoneskin | UPDATE | SRD 5.2.1 resists all B/P/S damage, not only nonmagical |
| 127 Enlarge/Reduce | UPDATE | Riders and `choose_one` now cover much of it; redesign first |
| 128 Vampiric Touch | VALID | Unblocked; use `repeat: "action"` |
| 129 Foresight | VALID | Also update the not-measured test in `spell_lift.rs` |
| 134 own-hit window, Divine Smite | UPDATE | The rider ADR is 0031, not 0029; no policy bump expected |
| 135 move a mark | VALID | A mark needs its own grant kind (`check_repeat`) |
| 136 other on-hit spells | VALID | Still blocked by 134 |
| 137 split casts, cantrip tiers | UPDATE | Regen is wide: the standard caster casts Magic Missile and Scorching Ray |
| 138 Sorcerous Burst | UPDATE | `choose_one` and `--choose` now exist |
| 140 Delayed Blast Fireball | VALID | As written |
| 142 Weird, Phantasmal Killer | UPDATE | Weird should spare allies; pins moved |
| 144 granted zone moves | VALID | Nothing built |
| 145 skill: granted actions | UPDATE | The repeat half is already written |
| 146 Chromatic Orb leap | UPDATE | Also blocked by 137 |
| 148 Flesh to Stone | VALID | Absence pin is now in `spell/tests.rs` |
| 149 petrifying monster actions | VALID | Regen curve and panel cells for the four monsters |
| 150 mark across all targets | VALID | Prefer a marks feature epoch over a policy bump |
| 152 Power Word Stun | UPDATE | Curve and panel rows go stale too, not only spell rows |
| 159 Eyebite | UPDATE | `immunity_after_success` already widened for monster actions |
| 163 seal escapes | UPDATE | No policy or engine version bump |
| 164 Maze, Banishment | VALID | Blocked by 163 |
| 166 band kill or higher threat | VALID | Pinned test still there |
| 167 save escapes, Irresistible Dance | UPDATE | No policy bump; the save must honour both resistances |
| 181 Sea Hag's Death Glare | VALID | Edit through `data/srd/corrections.json` or the importer |
| 182 grapples from attacks | VALID | Still open |
| 183 wake cost | UPDATE | Add `blocked_by: [205]` |
| 187 gold dragons' Banish | UPDATE | The ancient dragon deals 7d6, not 3d6 |
| 191 SRD auras | VALID | Balor, Salamander, Pit Fiend and Hezrou are panel members, so lift rows stale |
| 194 Speed 0 | UPDATE | Also needs a rules vintage step |
| 198 Faerie Fire | VALID | Best after 205 |
| 201 upcast rows for summons | VALID | As written |
| 202 pre-cast summons | VALID | As written |
| 205 condition horizon | VALID | Nothing built |
| 206 caster-directed control | VALID | As written |
| 210 SRD save immunity | VALID | Some of these actions are still unmodelled |
| 214 turn-start modifiers, escapes | VALID | Nothing built |
| 215 Phantasmal Force | VALID | Blocked by 214 |
| 218 Legendary and Magic Resistance | VALID | No fixture switched yet; wide regen |
| 221 tidy how magic is carried | VALID | All six items still there |
| 222 breath weapons in concentration | VALID | Problem still there |
| 223 regen for 222 | UPDATE | Make it the one shared full regen |
| 224 resistance windows for add/override | VALID | Still true |
| 225 batch 19 review findings | VALID | All eight items still there |

## Applies to many tickets

These are not counted as UPDATE on their own. Put them in every build brief.

- **"Regenerate the spell baseline once"** means only the rows `bench baseline status` names (`bench baseline check --spells`), started with `scripts/regen.sh`. When curve or panel rows are stale, run curve, then panel, then spells. Never edit `data/baseline/*.json`.
- **"Policy version bump"** in a source ticket is usually wrong now (ADR 0036). A path only a new entry reaches needs no bump. A change confined to one feature raises that feature's epoch. Only the rest raises `POLICY_VERSION`, which stales every row and needs the user's say-so.
- **"Engine version bump"** is `Cargo.toml` and `CHANGELOG.md` only. It stales nothing.
- A change to live outcomes of an old save also needs a `RulesVintage` step (ADR 0035).
- A new effect must name its feature in `row_fingerprint/features.rs` (the match has no wildcard).
- After a feature epoch bump run `bench baseline verify --sample 40 --threads 4`. After adding a simulation test run `scripts/slow-tests.sh`.
- ADR numbers: 0029 is free and reserved by the 098 draft. The next new one is 0038.
- `bench-core` is still one crate (engine-overhaul 069). Engine, tactics and batch are split into submodules, and `tests/import_direction.rs` limits what the planner may import.

## Blockers

All `blocked_by` links hold, with these changes:

- 146: add 137 (139 picks leap targets with the spread scoring 137 builds).
- 183: add 205 (its kill-test helper does not exist yet).
- 223: widen to every ticket that shares the full regen (222, 205, 183, 194, 150).

Still waiting on an open ticket: 099 and 103 (098), 136 (134), 145 (144), 146 (138), 163 (098, 099), 164 and 187 (163), 215 (214), 223 (222).

## The UPDATE tickets

**098.** The draft is on `t3/build-sealed-off-enclosures-4` (`6e76125c`, 21 commits, 1,155 behind main; `-1` to `-3` are earlier states of the same work). **Rebuild, do not rebase:** `engine.rs`, `batch.rs` and `tactics.rs` have all been split since.

- Copy nearly as is: `engine/seal.rs` (resolve, across, refusal, release, cutting engagement, dropping zone membership, expiry, concentration end), `engine/tests/seal.rs`, `sealed_result` / `won_by_seal` / `Outcome::Draw` with their four batch tests, the loader check in `spell.rs`, the ADR 0029 text, the `CONTEXT.md` terms and the decision table in its report.
- Redo: the gates, now in `engine/{action,reaction,movement,delayed,zone,resolve}.rs`; seal ticks as entries in the turn hook lists; `tag_nested` / `tag_seal`, replaced by the effect walker; the planner filter through `engine::query`; batch edits in `batch/fight.rs`.
- Throw away: the hand edits of `data/baseline/*.json` engine versions.
- Gate the paths added since the draft: stat block auras, spell repeats, on-hit riders, behaviour tables, resistance windows and `vanishes` (156: a vanishing creature drops out of its seal).
- Its audit never passed: round 1 disapproved, the fixes landed, round 2 never ran.
- No vintage step, epoch bump or regen is expected for a new effect with no shipped entry. Check with `bench baseline check --spells`.
- The short-seal rule from 156 belongs to 163, so the 098 ADR keeps it as a known limit.

**099.** All three planner points still hold: `breaks_own_concentration` and `concentration_keep` (`tactics/threat.rs`) do not see seals, and `effect_value` sums. Do not bump `POLICY_VERSION`; add a seal feature. The Banishment and Maze follow-up it asks for is ticket 164.

**103.** `references/spell-zones.md` already covers `source_start_turn`, `source_end_turn`, `turns`, `pick` and `break_concentration`. Missing: `wall: true`, seal entries and the terrain refusal. Fix the line that lists a wall as only an agent clause, and the seal refusal in `spell-intake.md`.

**112.** `move`, `spares`, `no_damage_on_success`, shared rosters and `extra_dice` on a zone heal already work. `zone_plan` (`tactics/zone.rs`) sums damage and control but no healing, and counts allies in a placed zone's roster as harm even under `spares: chosen`. `top_zones` skips `spares: opponents`, and the shared roster must include allies for Healing Light. The 110 `pick` plus `move` limit does not apply.

**113.** SRD: the Restrained target repeats the save at the **start** of its turn. `Duration::UntilSave` has `turn_end` and `on_damage` only. Decide between a new start-of-turn moment (with a vintage step) and accepting end of turn. `hold` exists in the engine but not in the planner. `repeat_damage` exists, so the agent-clause fallback is moot. The `spares` gap in 112 applies.

**114.** Ticket 133, not 079, built the rider; crit doubling and `extra_dice` work. The planner matches only `RiderFrom::Source` (`tactics/value.rs`), so the bearer valuation must be written. No `within` gate exists; `engine::zone::aura_reading` takes a whole zone and needs adapting.

**126.** `data/srd/2024/5e-SRD-Spells.json`: Resistance to Bludgeoning, Piercing and Slashing. No temporary resistance exists. The planner's resistance-adjusted averages must see the modifier. The absence pin is in `spell/tests.rs`.

**127.** Enlarge's +1d4 fits `ExtraDamage {from: bearer}` (ADR 0031), and the two options fit `choose_one`. Gaps: Reduce subtracts 1d4, a rider needs a fixed damage type, `damage_rolls` is still unread and the engine never reads size. Reading `damage_rolls` may not be the best route.

**134.** Its source (125) says to amend ADR 0029 and bump the policy. The ADR is 0031. Smite logic is reachable only through the new entry. `Damage.creature_type_gate` still does not exist.

**137.** The standard caster casts Magic Missile and Scorching Ray, so changing them stales curve, panel and lift rows widely. Get the user's OK. 104's "damage effects never carry riders" is no longer true for `spell_damage` marks.

**138.** 105 predates `choose_one` and `bench action --choose`. Reuse `--choose` instead of adding `--damage-type`, or say why not. The `type: {choose}` union is still reasonable.

**142.** Weird says "each creature of your choice": give its area `spares: "chosen"` and add it to the spare-allies test. The absence pins are in `spell/tests.rs`. 113's blockers are resolved, but it is not built, so it does not join this regen.

**145.** `spell-summons.md` already documents both `repeat` values and area repeats. Left: `move` values, `moved_into`, the out-of-scope list, intake flags, and the `spell-zones.md` rows that call granted actions "not modeled".

**146.** See Blockers.

**152.** The repeat-save DC still does not pass through a band (`check_repeat_dc_under`). The standard caster casts Power Word Stun, so curve and panel rows at its high levels go stale too.

**159.** 209 already widened `immunity_after_success` for stat block abilities, not spells. 162's Panicked shape replaces 117's.

**163.** 119 says "engine and policy version bumps", which contradicts "no regen". Use a feature epoch only if rows move. `intelligence_investigation` and seal support in `holds_by_concentration` are not built.

**167.** The new planner paths are reachable only through the changed entry, so expect no policy bump. `roll_repeat_save` now takes `magical` and `stakes`, so the escape save must honour Magic Resistance and Legendary Resistance. Fear now uses `while` as well as Stinking Cloud, so a fix to it also needs a vintage step.

**183.** See Blockers. Take the next policy number at build time and share the full regen.

**187.** Fixtures: adult 3d6 (DC 21), ancient 7d6 (DC 24). Fixtures are generated, so edit through the corrections file or importer. The adult is a level 13 panel member, so that level's lift rows go stale too.

**194.** Change both `walk_speed` and the flyer branch of `speed_is_zero` (`engine/rolls.rs`). Its source (171) also requires a `RulesVintage` step, which the ticket omits.

**223.** 205, 183 and 194 each also need a full regen. Run one, here, and move 205's curve, panel and spell report here.

## Old branches

- `t3/spell-areas-spare-allies-auto` holds one commit (`409bca76`): Sleep and Slow spare allies, a test and a restamp. The same change is on main as `f06d0f19` (ticket 154, closed). Nothing to reuse.
- `t3/build-sealed-off-enclosures*`: see 098. `ready.py` lists 098 as given up.

## Suggested order

Rules: only one regen ticket runs at a time (map Notes). Arrows are a strict order, usually because the tickets share files. A lane marked "beside" has no regen and little file overlap.

| Batch | Regen lane | Beside it | Regen |
| --- | --- | --- | --- |
| 1 tidy | 225 → 221 | 224 after 225; grillings 166, 182, 201, 202, 206 | none |
| 2 one full regen | 222 → 205 → 183 → 194 → 150 → 223 | grillings only | full, **needs the user's OK** |
| 3 data entries | 140 → 129 → 142 → 148 → 198 | 098 (no regen) | own rows |
| 4 seals | 099 | 103 after 098 | own rows |
| 5 damage dice | 137 → 138 → 146 → 152 | none (shares attack and cast code) | wide |
| 6 riders and self effects | 134 → 135 → 128 → 126 → 127 | 136 grilling after 134 | own rows |
| 7 zones | 144 → 112 → 113 → 114 | 145 after 144 | own rows |
| 8 escapes and seals out | 215 → 167 → 159 → 164 → 187 | 214 before 215, then 163 before 164 (never 163, 167, 214 side by side) | own rows; 187 wide |
| 9 monsters | 181 → 191 → 210 → 149 → 218 | none (all go through the importer) | wide; 218 may need `--full` |

- Batch 2 goes early so every later lift row is measured on the final policy. If the user does not want the full regen yet, start at batch 3.
- 218 goes after 225 (its item 1 is the planner ignoring Legendary Resistance) and last, because it moves many monsters and reports before and after.
- 149 can move to Out of scope instead, as the ticket allows: it is monster work, not spell testing.
