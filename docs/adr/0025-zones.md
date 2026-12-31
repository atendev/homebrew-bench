# Zones: a spell's area that stays and acts at listed moments

An Area resolves once, at cast. A spell such as Spirit Guardians or Black Tentacles keeps its area for the spell's duration and hurts the creatures in it as turns go by. The `zone` effect variant models that, built from ticket 080's decision.

`{"zone": {"area": <Area>, "origin": "self_" | "target_point", "on": [<moments>], "effect": <effect>, "spares": "chosen"?, "duration": <duration>?}}`

- **Scope.** The variant is a top-level entry in a spell's `effects`. The loader refuses it anywhere else, even under an attack's `on_hit`, a save's `on_failure` or a modifier's `on_end`, a `duration` that is not rounds, minutes, hours or days, an empty `on`, and an inner effect that is itself a zone or an Area. Upcast `extra_dice` looks inside a zone as it does inside an Area. A stat block may not carry one: a zone belongs to a spell entry, and a stat block cast reaches it through `cast`.
- **Moments.** `appear` covers the creatures in the zone at cast. `enter` covers a creature becoming a member. `start_turn` and `end_turn` cover a member's own turn. There is no `exit`.
- **Once per turn.** One record keys on creature, spell and initiative turn of any creature. Two copies of the same spell share it, as the 2024 combining rule says. A foe can take `enter` on the caster's turn and `end_turn` on its own. A second firing in one turn logs `zone_skip`. Homebrew text that allows more is flagged at intake and reads as once per turn.
- **Spares.** `spares: chosen` leaves the caster's side unaffected, as Spirit Guardians' designation does. Without it, allies count.
- **Aura reading.** At each check every opponent engaged with the bearer is a member. For a radius of 10 feet or more, and only while the bearer's band to that opposing side is `engaged` or `near`, the aura fills from opponents in melee with the bearer's side, in initiative order. At `far` there is no fill. Unless `spares: chosen`, allies engaged with a member fill next. A 5-foot aura reads no fill. One cap covers the reading: the Area's size-class count (small 2, medium 3, large 4), engaged opponents first and never dropped, then fill opponents, then allies. The engine recomputes after every move, forced move, teleport, and engagement change; a `zone` command edits the roster directly, and the next recompute applies it. A creature that becomes engaged with the bearer fires `enter`, whichever of them moved. A fill member never fires `enter`.
- **Placed zone roster.** Set at cast: in live mode the DM names it, in batch it is the area pick with the allies it catches. A member leaves when it moves, is force-moved or teleported, or stops being active (drops to 0 HP, dies or vanishes). In batch no creature joins after the cast, except through a movable zone's re-pick. Leaving does not end a condition held "until the spell ends".
- **Endings.** A zone ends with its spell: when concentration ends (a concentration spell's zone always ends with it, whether or not it also has a `duration`), when its round duration runs out (counted on the caster's turns from the `RoundDurations` rules vintage on, else on the round clock), or, for an aura, when the bearer dies. A placed zone without concentration outlives a downed caster. A `zone_end` line says why.
- **Live and batch.** Moments fire by themselves at turn start and end. `bench zone enter|leave <zone> <creature>` adds or removes one creature on either kind, and `enter` fires the trigger. On an aura, a creature added or removed by hand reverts to the engagement reading when it or the bearer next changes band or engagement. `bench add --engaged-with` fires an aura's `enter`. Batch reads only the engagement, as Area does under ADR 0003. Log lines: `zone` (begins), `zone_enter`, `zone_leave`, `zone_skip`, `zone_end`.
- **Schema.** The JSON schemas are derived from the types, so `bench schema spell` and `bench schema monster` show `zone` with no committed file to regenerate.

## Caster-turn moments

Built from ticket 082 (Barrier, cage and terrain spells), so Earthquake and Storm of Vengeance fit the zone design.

- **Moments.** `source_start_turn` and `source_end_turn` fire on the zone caster's own turn and act on the zone's whole roster, in initiative order. A downed or dead caster has no turn. The once-per-turn record still holds, so Earthquake's cast-turn save and its end-of-cast-turn save never both land; the second logs `zone_skip`.
- **`turns: [N...]`.** Limits the caster-turn moments to the caster's Nth turn of the spell. The cast turn is 1, and the counter rises at each caster turn start (a cast made off the caster's turn counts as 1 too, so the next caster turn is 2). Absent, a caster-turn moment fires every caster turn. The loader refuses `turns` with no caster-turn moment in `on`, and a 0.
- **`pick: N`.** At most N members are affected, opponents of the caster only, the first N in initiative order. Fewer opponents, fewer land; allies on the roster are never taken. The loader refuses 0. It applies at every moment.
- **One roster per cast.** Every zone one cast puts up carries the same `cast` id. A `zone enter` or `zone leave` command names the cast and acts on all its zones, and a spell id that names zones of two casts is still refused. A move, forced move, teleport or death takes the creature out of all of them.
- **`break_concentration`.** A new effect that ends the target's concentration through the existing concentration-end path, so the target's concentration zones and held conditions end too. The loader allows it in a saving throw's `on_failure` and as a zone's effect, and refuses it elsewhere: at the top level or in an `on_hit`, `on_end` or Area of a spell or a stat block.
- **Known limits.** The planner values the caster-turn moments, `turns` and `pick` ([ADR 0028](0028-zone-planning.md)); `break_concentration` is worth zero to it. `pick` takes the first opponents in initiative order, not the best ones.

## Movable zones

Built from ticket 096 (Conjure spells as zones) as ticket 110.

- **`move: "with_caster"`.** An optional key on a placed zone (`origin: "target_point"`). The loader refuses it on an aura, which already moves with its bearer.
- **Batch re-pick.** From the caster's second turn of the spell on (the cast turn's pick is the roster), at the start of the caster's turn and before its action, if the caster can move (`walk_speed` above 0 and `can_act`), the cast's area pick runs again. The batch driver asks the planner (`tactics::zone_repick`) for the pick and the engine applies it (`repick_zone`). The pick is the area cast's own: opponents by threat and the zone effect's expected damage up to the size-class count, then the allies in melee with them unless the zone spares the caster's side, with a tie keeping the creature already on the roster.
- **Roster change.** A member the pick drops leaves under the usual leave rule (`zone_leave`) and keeps any condition that lasts until the spell ends. A creature the pick adds joins (`zone_enter`) and fires `enter`, subject to the once-per-turn record; a kept member never fires `enter` again. A change logs one `zone_move` line. A cast with no change logs nothing.
- **Live mode.** No command. The DM moves the zone with `zone enter|leave`.
- **Known limits.** The text moves the zone mid-turn with the caster's movement; start of turn is the batch simplification. Each movable zone of one cast is picked on its own. Ticket 090 reuses `move` for the granted moves below.

## Granted moves

Built from ticket 090 (Actions a spell grants while it lasts) as ticket 144. Moonbeam and Flaming Sphere.

- **`move: "action" | "bonus_action"`.** The caster may spend that action on a later turn to move the zone, on placed zones only. It runs `with_caster`'s re-pick when the action is spent, not at turn start. The loader refuses it on a spell that is not concentration, on a spell that also has `repeat`, and on a spell whose zones carry different `move` values.
- **`moved_into`.** A moment for the one creature a move rams, on any `move` value, under the once-per-turn record. In batch it is the first opponent the re-pick adds, else the first opponent it keeps, never an ally. A creature walking in and `zone enter` never fire it. The loader refuses it on a zone with no `move` key and on an aura. A move that changes no roster still rams.
- **The grant.** It arms when the caster's turn of the cast ends, or at once when cast off-turn or before the fight. It ends with its zone, so with concentration. One spent action moves every zone of the cast, each picked on its own.
- **Planning.** The move is a plan of its own action kind: what it fires (`enter` on the added members, `moved_into` on the rammed one, opponents minus allies) plus the change in the zones' per-round value times the rounds a repeat counts (ADR 0030). A move that changes no roster and rams nobody is worth 0. The cast gains nothing for the grant.
- **Live mode.** `bench zone move <zone> <creatures...>` spends the action and sets the roster to the creatures named; the first takes `moved_into`. It refuses a spent or unarmed grant as `repeat` does.
- **Known limits.** Flaming Sphere's ram on the cast turn is lost. No move distance is modeled: a move re-picks from the whole fight. Moonbeam slid off a kept member and back to force a second save is not modeled.

## Held zones and ally-only zones

Built from ticket 096 (Conjure spells as zones) as ticket 111.

- **`hold: N`.** An optional key on a zone, N at least 1. While at least N living creatures carry a condition this zone applied, wherever they are (a creature force-moved off the roster still counts), the zone's moments do nothing and log one `zone_hold` line. A condition a held zone applies is tagged with the zone's id (`ConditionInstance.zone`); a creature stops counting when that condition ends, when it dies or vanishes, or when the zone ends (which clears the tags; the condition itself stays if it outlives the zone).
- **Loader checks.** The loader refuses `hold` below 1, `hold` on an aura, and `hold` on a zone whose effect cannot apply a condition.
- **Same-turn order.** A repeat save that rolls for a condition a held zone applied writes the once-per-turn record for that creature and spell, pass or fail, so a creature that breaks free is not saved again by the zone's `start_turn` that turn. The hold reopens for the other members once the condition ends. Only a held zone writes this record; a zone without `hold` leaves repeat saves out of it.
- **`spares: opponents`.** The zone affects only the caster's side, the mirror of `spares: chosen`. A zone has at most one `spares` value. The loader refuses it on a zone whose effect holds nothing for an ally (a heal, temporary HP or a beneficial modifier is what it accepts). A placed zone takes only the caster's side at cast, repick and the `zone` command. An ally-only aura reads the bearer's engaged allies (never the bearer, never an opponent), capped by the area's size-class count, with no fill.
- **Known limits.** The planner for ally zones is a later ticket: `zone_repick` for an ally-only zone keeps the current roster. A held creature that fails its repeat save logs `zone_hold`, not `zone_skip`.

## Wall zones

Built from ticket 082 (Barrier, cage and terrain spells) as ticket 102.

- **`wall: true`.** An optional key on a placed zone. The loader refuses it on an aura and with any moment other than `appear`, `enter` and `end_turn`.
- **Batch step-out.** At the start of its own turn, a member that can move (walk speed above 0 and `can_act`) leaves every wall it is in (`zone_leave`), before it acts. A member that cannot move stays and takes the `end_turn` moment. So in batch a wall deals its `appear` damage to the cast's pick.
- **Live mode.** Nothing steps out by itself. The DM uses `zone leave`.
- **Entries.** Blade Barrier, Wall of Fire, Wall of Ice and Wall of Thorns are wall zones read as a Line 5 feet wide. Grease is an ordinary placed zone, not a wall. Cover, Difficult Terrain, blocked passage and ring walls stay agent clauses.
- **Known limits.** No crossing reading: an opponent never enters a wall in batch. A creature under a behavior that only says it does nothing still steps out if it can move and act.

## Stat block auras

Settled by ticket 180 and built in ticket 190.

- **Where.** A zone is refused on a stat block except as a top-level effect of a `traits` entry, where it is an always-on aura. Its origin is `self_`; `duration`, `turns`, `move`, `hold`, the `appear` moment and a `usage` on the trait are refused, since nothing is cast. An aura an action switches on stays an agent clause.
- **Life.** It goes up when its bearer joins the fight (start, `bench add`, summon) and ends when the bearer dies or leaves. While the bearer is down it has no members.
- **Names.** It carries the trait's id where a cast zone carries the spell id, keeps a `zone-N` id, and no spell tally counts its events. Each bearer's aura has its own once-per-turn record.
- **`while_able`.** The moments do nothing while the bearer cannot act.
- **`needs_sight`.** A member that cannot see the bearer is skipped with no roll. Both keys are refused on a spell's zone.
  An Unconscious or downed member doesn't see, a ruling it shares with a save's `target_sees` (ADR 0017), from the `UnawareTargets` rules vintage on. A trait aura's own save refuses `target_sees: "user"`, so sight of the bearer has one spelling.
- **Aura immunity.** `immunity_after_success: true` on the aura's own saving throw bars a creature that succeeds from that bearer's trait for the rest of the encounter. ADR 0005 says where else the key is allowed: one saving throw of a stat block ability.
- **Planner.** The aura takes no decision, and no creature closes or keeps away because of it. A `near` creature out of melee escapes it, and a 5-foot aura never reaches the bearer's allies.

## Known limits

- In batch no foe walks into a placed zone and a member never leaves on its own, so repeat damage reads low and high at once. No net is claimed.
- A melee member stays in a zone even when the creature it is engaged with stands outside the area. The fill reading is coarse.
- A zone that runs out by its own `duration` while its spell still holds concentration releases no condition tied to that concentration; the condition ends when the caster stops concentrating.
- A zone lasting minutes, hours or days has no clock before the `LongDurations` rules vintage, so it holds until concentration ends or the encounter does.
- A creature that escapes a placed zone's condition does not walk out, so it saves again at the next `end_turn`. The batch escape choice multiplies in the chance of passing each save that would land the same condition before the creature next acts: the rest of this turn, the other casters' turns and its own next turn start, one per spell per turn. It does not count a different condition that would also spoil the plan, a creature newly entering, or that a zone or its concentration could end first.
- The batch planner values a cast zone (ADR 0028), and the shipped set includes zone entries such as Spirit Guardians and Stinking Cloud.

## Considered options

- **A key on Area.** Rejected: an Area always resolves at cast, and an aura does not.
- **Engaged-only aura members.** Rejected: a 15-foot aura would read as 5 feet.
- **ADR 0017's "anywhere" reading.** Rejected: it reaches the whole encounter.
- **A fixed cast roster for an aura.** Rejected: it loses "moves with you".
