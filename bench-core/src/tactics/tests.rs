use super::*;
use crate::effect::{Attack, ChoiceOption, Damage, Multiattack};
use crate::encounter::{ActionEconomy, Side, StatBlockSnapshot};
use crate::rng::RngState;
use crate::stat_block::{AbilityKind, DamageType};
use std::collections::HashMap;

fn block(id: &str, hp: i32, ac: i32) -> StatBlock {
    serde_json::from_value(serde_json::json!({
        "id": id, "name": id, "source": "test", "schema_version": "1", "size": "medium",
        "type": "humanoid", "alignment": "neutral", "armor_class": [{"value": ac}],
        "hit_points": {"average": hp, "dice": "1d8"}, "speeds": {"walk": {"feet": 30}},
        "ability_scores": {"strength": 10, "dexterity": 10, "constitution": 10, "intelligence": 10, "wisdom": 10, "charisma": 10},
        "initiative": 0, "proficiency_bonus": 2, "senses": {"passive_perception": 10}
    }))
    .unwrap()
}

fn melee(id: &str, modifier: i32, dice: &str) -> AbilityEntry {
    AbilityEntry {
        id: id.into(),
        name: id.into(),
        desc: None,
        kind: AbilityKind::Modeled,
        effects: vec![Effect::Attack(Attack {
            modifier,
            reach: Some(5),
            range: None,
            target_count: 1,
            damage: vec![Damage { dice: dice.into(), damage_type: DamageType::Slashing, modifier: 0, magical: false, if_target: None, if_target_from_actor: false }],
            on_hit: vec![],
        })],
        agent_clauses: vec![],
        default_resolution: None,
        usage: None,
        trigger: None,
    }
}

fn fighter(id: &str, side: &str, hp: i32) -> Combatant {
    Combatant {
        id: id.into(),
        stat_block_id: id.into(),
        name: id.into(),
        side_id: side.into(),
        hp,
        temp_hp: 0,
        max_hp: hp,
        conditions: vec![],
        concentration: None,
        resources: HashMap::new(),
        action_economy: ActionEconomy::default(),
        engagement: vec![],
        ranges: HashMap::new(),
        end_state: EndState::Active,
        death_saves: Default::default(),
        summon: None,
        repeat: None,
    }
}

fn encounter(blocks: Vec<StatBlock>, mut combatants: Vec<Combatant>) -> EncounterState {
    for i in 0..combatants.len() {
        for j in 0..combatants.len() {
            if combatants[i].side_id != combatants[j].side_id {
                let other = combatants[j].id.clone();
                combatants[i].ranges.insert(other, RangeBand::Near);
            }
        }
    }
    let order = combatants.iter().map(|c| c.id.clone()).collect::<Vec<_>>();
    EncounterState {
        id: "t".into(),
        engine_version: "0".into(),
        origin_directory: "/tmp".into(),
        stat_blocks: blocks.into_iter().map(|b| StatBlockSnapshot::from_stat_block(b.id.clone(), b)).collect(),
        sides: vec![Side { id: "party".into(), name: "Party".into() }, Side { id: "monsters".into(), name: "Monsters".into() }],
        combatants,
        round: 1,
        active_turn: order.first().cloned(),
        initiative_order: order,
        active_effects: vec![],
        active_modifiers: vec![],
        standing_assumptions: vec![],
        pending_delayed: vec![],
        zones: vec![],
        zone_fired: vec![],
        repeat_damage: vec![],
        save_tallies: vec![],
        homebrew_spells: vec![],
        command_history: vec![],
        pending: None,
        rng: RngState::new(1),
        initiative_rolls: HashMap::new(),
        settings: Default::default(),
        ended: None,
        initial_snapshot: None,
        log: vec![],
        tamper_hash: String::new(),
        player_dice: Default::default(),
        reactions: Default::default(),
        rolled: vec![],
    by_spell: false,
    choice: None,
    }
}

/// A monster with a claw against PCs whose threat is set by their weapon dice.
fn duel(pc_dice: [&str; 2], pc_hp: [i32; 2]) -> EncounterState {
    let mut m = block("ogre", 50, 12);
    m.actions.push(melee("claw", 5, "2d8"));
    let mut a = block("a", pc_hp[0], 12);
    a.actions.push(melee("sword", 5, pc_dice[0]));
    let mut b = block("b", pc_hp[1], 12);
    b.actions.push(melee("sword", 5, pc_dice[1]));
    encounter(vec![m, a, b], vec![fighter("ogre", "monsters", 50), fighter("a", "party", pc_hp[0]), fighter("b", "party", pc_hp[1])])
}

fn choose_action(state: &EncounterState, actor: &str) -> Plan {
    choose(state, actor, Section::Action, &PolicyConstants::default()).expect("a plan")
}

fn entry(value: serde_json::Value) -> AbilityEntry {
    serde_json::from_value(value).unwrap()
}

fn hex(options: [(&str, &str); 2]) -> AbilityEntry {
    let options = options.map(|(id, condition)| {
        let condition = serde_json::json!({"condition": {"condition": condition, "duration": {"rounds": 2}, "ends_on_damage": condition == "unconscious"}});
        serde_json::json!({"id": id, "effects": [condition]})
    });
    entry(serde_json::json!({"id": "hex", "name": "hex", "kind": "modeled", "effects": [{"saving_throw": {"ability": "wis", "dc": 18, "damage": [],
        "half_on_success": false, "no_damage_on_success": false, "on_failure": [{"choose_one": {"options": options}}]}}]}))
}

fn choice_of(actor: &str, options: [(&str, &str); 2]) -> Option<String> {
    let mut state = duel(["1d8", "1d8"], [30, 30]);
    snapshot(&mut state, actor).actions = vec![hex(options)];
    choose_action(&state, actor).choice
}

#[test]
fn the_planner_takes_the_best_option_and_the_first_listed_on_a_tie() {
    assert_eq!(choice_of("ogre", [("scare", "frightened"), ("sleep", "unconscious")]).as_deref(), Some("sleep"));
    assert_eq!(choice_of("ogre", [("first", "poisoned"), ("second", "poisoned")]).as_deref(), Some("first"));
}

#[test]
fn a_choice_does_not_put_a_lone_opponent_to_sleep() {
    assert_eq!(choice_of("a", [("sleep", "unconscious"), ("scare", "frightened")]).as_deref(), Some("scare"));
}

fn ranged(id: &str, modifier: i32, dice: &str) -> AbilityEntry {
    entry(serde_json::json!({"id": id, "name": id, "kind": "modeled", "effects": [{"attack": {"modifier": modifier, "range": [80, 320],
        "target_count": 1, "damage": [{"dice": dice, "type": "piercing"}]}}]}))
}

fn ac_reaction(id: &str, n: i32, filter: &str) -> AbilityEntry {
    entry(serde_json::json!({"id": id, "name": id, "kind": "modeled", "trigger": {"hit_by_attack_roll": {"attack": filter}},
        "effects": [{"timed_modifier": {"change": {"add": n}, "duration": "triggering_attack", "target": "armor_class"}}]}))
}

fn engage(state: &mut EncounterState, a: &str, b: &str) {
    for (x, y) in [(a, b), (b, a)] {
        let c = state.combatants.iter_mut().find(|c| c.id == x).unwrap();
        c.engagement.push(y.into());
        c.ranges.insert(y.into(), RangeBand::Engaged);
    }
}

fn snapshot<'a>(state: &'a mut EncounterState, id: &str) -> &'a mut StatBlock {
    &mut state.stat_blocks.iter_mut().find(|s| s.id == id).unwrap().stat_block
}

/// An archer with a bow engaged with a brute that has a claw.
fn skirmish() -> EncounterState {
    let mut archer = block("archer", 20, 12);
    archer.actions.push(ranged("bow", 5, "2d6"));
    let mut brute = block("brute", 30, 12);
    brute.actions.push(melee("claw", 5, "1d8"));
    let mut state = encounter(vec![archer, brute], vec![fighter("archer", "party", 20), fighter("brute", "monsters", 30)]);
    engage(&mut state, "archer", "brute");
    state
}

fn ctx<'a>(state: &'a EncounterState, constants: &'a PolicyConstants) -> Ctx<'a> {
    Ctx::new(state, constants, Some(Section::Action))
}

fn penalty(state: &EncounterState) -> f64 {
    let constants = PolicyConstants::default();
    let ctx = ctx(state, &constants);
    ctx.step_out_penalty(ctx.combatant("archer").unwrap(), &[ctx.combatant("brute").unwrap()])
}

fn pick(state: &EncounterState, reactor: &str, mover: &str) -> OpportunityPick {
    let constants = PolicyConstants::default();
    let ctx = ctx(state, &constants);
    ctx.opportunity_value(ctx.combatant(reactor).unwrap(), ctx.combatant(mover).unwrap()).unwrap()
}

fn reserve(state: &EncounterState, reactor: &str) -> f64 {
    let constants = PolicyConstants::default();
    let ctx = ctx(state, &constants);
    ctx.reaction_reserve(ctx.combatant(reactor).unwrap())
}

fn opportunity_window(reactor: &str, mover: &str, options: &[&str]) -> ReactionWindow {
    ReactionWindow {
        reactor_id: reactor.into(),
        trigger: WindowTrigger::Opportunity { mover_id: mover.into() },
        options: options.iter().map(|id| crate::reaction::ReactionOption { id: id.to_string(), name: id.to_string() }).collect(),
    }
}

fn nimble_escape() -> AbilityEntry {
    entry(serde_json::json!({"id": "nimble-escape", "name": "Nimble Escape", "kind": "partly_modeled", "effects": ["disengage"]}))
}

/// The skirmish archer with a 4d10 bow, so it steps out to shoot, and Nimble Escape.
fn escaping_archer() -> EncounterState {
    let mut state = skirmish();
    snapshot(&mut state, "archer").actions = vec![ranged("bow", 5, "4d10")];
    snapshot(&mut state, "archer").bonus_actions.push(nimble_escape());
    state
}

fn extra_action_only(state: &mut EncounterState, only: Vec<ExtraActionUse>) {
    state.active_modifiers = hasted_by("x", "archer");
    for m in &mut state.active_modifiers {
        if let ModifierTarget::ExtraAction { only: uses } = &mut m.target {
            *uses = only.clone();
        }
    }
}

fn counter_window(spell: &str, level: u8, target: &str) -> ReactionWindow {
    ReactionWindow {
        reactor_id: "brute".into(),
        trigger: WindowTrigger::SpellCast { caster_id: "archer".into(), spell_id: spell.into(), level, target_ids: vec![target.into()], origin: None },
        options: vec![crate::reaction::ReactionOption { id: "counter".into(), name: "Counter".into() }],
    }
}

fn countering() -> EncounterState {
    let mut state = skirmish();
    snapshot(&mut state, "brute").reactions.push(entry(serde_json::json!({"id": "counter", "name": "Counter", "kind": "modeled",
        "trigger": {"spell_cast": {"caster": "enemy"}},
        "effects": [{"cast": {"spell_id": "counterspell", "slot_level": null, "upcast": false}}]})));
    set_counter_dc(&mut state, 40);
    state
}

fn set_counter_dc(state: &mut EncounterState, save_dc: i32) {
    snapshot(state, "brute").spellcasting = Some(crate::stat_block::Spellcasting { ability: crate::stat_block::Ability::Int, save_dc, attack_bonus: 0 });
}

fn combatant<'a>(state: &'a mut EncounterState, id: &str) -> &'a mut Combatant {
    state.combatants.iter_mut().find(|c| c.id == id).unwrap()
}

/// The counter and a Shield-like ward drawing on one per-day pool of `uses`.
fn shared_pool(uses: u32) -> EncounterState {
    let mut state = countering();
    let brute = snapshot(&mut state, "brute");
    let pool = || Some(Usage::PerDay { uses, group: Some("pm".into()) });
    brute.reactions[0].usage = pool();
    let mut ward = ac_reaction("ward", 5, "any");
    ward.usage = pool();
    brute.reactions.push(ward);
    state
}

fn use_term(state: &EncounterState) -> String {
    let reason = decide_reaction(state, &counter_window("fireball", 3, "brute"), &PolicyConstants::default()).1;
    let at = reason.find("+ use ").unwrap_or_else(|| panic!("{reason}")) + "+ use ".len();
    reason[at..].split_whitespace().next().unwrap().to_string()
}

fn spell_trigger() -> serde_json::Value {
    serde_json::json!({"spell_cast": {"caster": "enemy"}})
}

/// A spell-cast reaction that fires a ranged attack at the caster.
fn fire_at(id: &str, dice: &str) -> AbilityEntry {
    entry(serde_json::json!({"id": id, "name": id, "kind": "modeled", "trigger": spell_trigger(), "effects": [{"attack": {"modifier": 5,
        "range": [80, 320], "target_count": 1, "damage": [{"dice": dice, "type": "fire"}]}}]}))
}

fn window_of(options: &[&str], spell: &str, level: u8) -> ReactionWindow {
    let mut window = counter_window(spell, level, "brute");
    window.options = options.iter().map(|id| crate::reaction::ReactionOption { id: id.to_string(), name: id.to_string() }).collect();
    window
}

fn effects_of(state: &EncounterState, reactor: &str, reaction: &str) -> f64 {
    let constants = PolicyConstants::default();
    let ctx = ctx(state, &constants);
    let reactor = ctx.combatant(reactor).unwrap();
    let block = ctx.block(reactor).unwrap();
    let reaction = block.reactions.iter().find(|r| r.id == reaction).unwrap();
    ctx.reaction_effects_value(reactor, block, reaction, ctx.combatant("archer").unwrap())
}

fn limited_pool(reaction: &mut AbilityEntry) {
    reaction.usage = Some(Usage::PerDay { uses: 3, group: None });
}

fn haste_party() -> EncounterState {
    let mut squire = block("squire", 30, 5);
    squire.actions.clear();
    let mut state = caster_with(vec![squire]);
    only_haste(&mut state);
    state
}

fn denied(state: &EncounterState, spell: &str, level: u8, targets: &[&str]) -> f64 {
    let constants = PolicyConstants::default();
    let ctx = ctx(state, &constants);
    let ids: Vec<String> = targets.iter().map(|t| t.to_string()).collect();
    ctx.cast_value(ctx.combatant("standard-caster-05").unwrap(), spell, level, &ids, None).0
}

fn homebrew(state: &mut EncounterState, id: &str, effects: serde_json::Value) {
    state.homebrew_spells.push(serde_json::from_value(serde_json::json!({"id": id, "name": id, "level": 2, "casting_time": "action",
        "concentration": false, "source": "homebrew", "pasted_source": "x", "effects": effects})).unwrap());
}

fn ac_bonus(bearer: &str, source: &str) -> serde_json::Value {
    serde_json::json!({"timed_modifier": {"bearer": bearer, "change": {"add": 2}, "duration": {"rounds": 10},
        "source_ability": source, "target": {"armor_class": null}}})
}

fn counter_window_from(spell: &str, level: u8, target: &str, origin: Option<&str>) -> ReactionWindow {
    let mut window = counter_window(spell, level, target);
    let WindowTrigger::SpellCast { origin: slot, .. } = &mut window.trigger else { unreachable!() };
    *slot = origin.map(str::to_string);
    window
}

/// The archer holds a `mend` action that casts Cure Wounds, with a spell slot and the given
/// usage, and its ally downed; the brute holds the counter.
fn reviver(usage: Option<serde_json::Value>) -> EncounterState {
    let mut state = countering();
    let archer = snapshot(&mut state, "archer");
    archer.spell_slots = Some(vec![2]);
    let mut mend = serde_json::json!({"id": "mend", "name": "Mend", "kind": "modeled",
        "effects": [{"cast": {"spell_id": "cure-wounds", "slot_level": 1, "upcast": false}}]});
    if let Some(usage) = usage {
        mend["usage"] = usage;
    }
    archer.actions.push(entry(mend));
    let archer = combatant(&mut state, "archer");
    archer.hp = 0;
    archer.end_state = EndState::Unconscious;
    state
}

fn revive_reason(state: &EncounterState, origin: Option<&str>) -> (f64, String) {
    let constants = PolicyConstants::default();
    let one_round = {
        let ctx = ctx(state, &constants);
        ctx.revived_threat(ctx.combatant("archer").unwrap())
    };
    assert!(one_round > 0.0);
    let reason = decide_reaction(state, &counter_window_from("cure-wounds", 1, "archer", origin), &constants).1;
    (one_round, reason)
}

fn shove(feet: u32, direction: &str) -> Effect {
    Effect::ForcedMove(crate::effect::ForcedMove { feet, direction: direction.into() })
}

fn forced_move_control(state: &EncounterState, effect: &Effect) -> (f64, f64) {
    let constants = PolicyConstants::default();
    let ctx = ctx(state, &constants);
    let (ogre, a) = (ctx.combatant("ogre").unwrap(), ctx.combatant("a").unwrap());
    let block = ctx.block(ogre).unwrap();
    (ctx.effect_value(ogre, block, effect, a, 0, Footing::default()).0.control, ctx.threat(a))
}

fn party_block(archetype: &str, level: u8) -> StatBlock {
    let id = crate::party::block_id(archetype, level);
    serde_json::from_str(crate::embedded::party_member_json(&id).unwrap()).unwrap()
}

/// The level 5 caster, the given allies and an ogre with a heavy claw.
fn caster_with(allies: Vec<StatBlock>) -> EncounterState {
    let caster = party_block("caster", 5);
    let mut ogre = block("ogre", 80, 12);
    ogre.actions.push(melee("claw", 6, "3d10"));
    let mut combatants = vec![fighter("ogre", "monsters", 80)];
    let mut fighters: Vec<Combatant> = std::iter::once(&caster).chain(&allies).map(|b| fighter(&b.id, "party", b.hit_points.average)).collect();
    combatants.append(&mut fighters);
    let blocks = std::iter::once(caster).chain(allies).chain(std::iter::once(ogre)).collect();
    encounter(blocks, combatants)
}

fn hasted_by(source: &str, bearer: &str) -> Vec<crate::encounter::ActiveModifier> {
    let caster = party_block("caster", 5);
    let haste = caster.actions.iter().find(|a| a.id == "haste").unwrap();
    let Effect::Cast(cast) = &haste.effects[0] else { panic!() };
    engine::bound_cast_effects(&caster, &SpellBook::srd().unwrap(), cast)
        .unwrap()
        .0
        .into_iter()
        .map(|e| {
            let Effect::TimedModifier(m) = e else { panic!() };
            crate::encounter::ActiveModifier {
                target: m.target,
                change: m.change,
                remaining: m.duration,
                source: Some(source.into()),
                bearer: Some(bearer.into()),
                source_ability: m.source_ability,
                ends_on_damage: false,
                on_end: m.on_end,
                started_round: 0,
                while_condition: None,
            }
        })
        .collect()
}

fn only_haste(state: &mut EncounterState) {
    snapshot(state, "standard-caster-05").actions.retain(|a| a.id == "haste");
}

fn self_buff(change: serde_json::Value, target: serde_json::Value) -> AbilityEntry {
    entry(serde_json::json!({"id": "ward", "name": "Ward", "kind": "modeled",
        "effects": [{"timed_modifier": {"bearer": "self", "change": change, "duration": {"rounds": 2}, "source_ability": "ward", "target": target}}]}))
}

fn breath(ability: &str) -> AbilityEntry {
    entry(serde_json::json!({"id": "breath", "name": "Breath", "kind": "modeled", "effects": [{"saving_throw": {"ability": ability, "dc": 15,
        "damage": [{"dice": "6d10", "type": "fire"}], "half_on_success": true, "no_damage_on_success": false}}]}))
}

/// `caster_with` the allies and a decoy the ogre ranks first, whose flat smite no extra
/// action allows, against an ogre with 1000 HP: a long fight where the caster is safe.
fn long_fight(allies: Vec<StatBlock>) -> EncounterState {
    let mut decoy = block("decoy", 60, 22);
    decoy.actions.push(flat("smite", 60));
    let mut state = caster_with(allies.into_iter().chain(std::iter::once(decoy)).collect());
    state.combatants.iter_mut().find(|c| c.id == "ogre").unwrap().hp = 1000;
    state
}

fn haste_modifiers() -> Vec<TimedModifier> {
    let caster = party_block("caster", 5);
    let haste = caster.actions.iter().find(|a| a.id == "haste").unwrap();
    let Effect::Cast(cast) = &haste.effects[0] else { panic!() };
    engine::bound_cast_effects(&caster, &SpellBook::srd().unwrap(), cast)
        .unwrap()
        .0
        .into_iter()
        .map(|e| match e {
            Effect::TimedModifier(m) => m,
            _ => panic!(),
        })
        .collect()
}

/// In initiative order: a Con +2 caster (80 HP, AC 12) with a flat zap, a striker whose
/// +30 sword deals exactly its 2d6 average of 7, a decoy with a flat 10, and a brute with
/// a +5 2d6 claw. The brute ranks the decoy first unless the caster's zap is above 10.
fn haste_fight(caster_zap: i32, brute_hp: i32) -> EncounterState {
    let mut caster = block("caster", 80, 12);
    caster.ability_scores.constitution = 14;
    caster.actions.push(flat("zap", caster_zap));
    let mut striker = block("striker", 80, 12);
    striker.actions.push(melee("sword", 30, "2d6"));
    let mut decoy = block("decoy", 80, 12);
    decoy.actions.push(flat("smite", DECOY));
    let mut brute = block("brute", brute_hp, 12);
    brute.actions.push(melee("claw", 5, "2d6"));
    let combatants = vec![fighter("caster", "party", 80), fighter("striker", "party", 80), fighter("decoy", "party", 80), fighter("brute", "monsters", brute_hp)];
    encounter(vec![caster, striker, decoy, brute], combatants)
}

fn value_on(state: &EncounterState, bearer: &str, modifiers: &[TimedModifier]) -> BearerValue {
    let constants = PolicyConstants::default();
    let ctx = ctx(state, &constants);
    ctx.bearer_value(&BuffOutlook::new(ctx.combatant("caster").unwrap()), ctx.combatant(bearer).unwrap(), modifiers.iter())
}

const SWORD: f64 = 7.0;

const DECOY: i32 = 10;

fn recast_after_holding(hold: impl FnOnce(&mut EncounterState)) -> bool {
    let mut squire = block("squire", 30, 5);
    squire.actions.clear();
    let mut state = caster_with(vec![squire, party_block("striker", 5)]);
    only_haste(&mut state);
    state.combatants.iter_mut().find(|c| c.id == "standard-caster-05").unwrap().concentration = Some("haste".into());
    hold(&mut state);
    choose(&state, "standard-caster-05", Section::Action, &PolicyConstants::default()).is_some()
}

fn mark_of(dice: &str, damage_type: &str, attack: &str) -> TimedModifier {
    debuff("hex", serde_json::json!({"extra_damage": {"dice": dice, "type": damage_type, "from": "source", "attack": attack}}), serde_json::json!("none"))
}

/// `haste_fight` where the caster's one Action is a dagger and the brute has `brute_hp`.
fn marking_fight(brute_hp: i32) -> EncounterState {
    let mut state = haste_fight(5, brute_hp);
    snapshot(&mut state, "caster").actions = vec![melee("dagger", 5, "1d4")];
    state
}

fn afflict(state: &mut EncounterState, id: &str, condition: Condition) {
    let c = state.combatants.iter_mut().find(|c| c.id == id).unwrap();
    c.conditions.push(crate::encounter::ConditionInstance { condition, duration: Duration::Concentration, source: None, ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None });
}

fn bind(state: &mut EncounterState, id: &str, dc: i32) {
    let c = state.combatants.iter_mut().find(|c| c.id == id).unwrap();
    c.conditions[0].escape = Some(crate::effect::Escape { check: crate::effect::EscapeCheck::StrengthAthletics, dc: crate::effect::EscapeDc::Fixed(dc) });
}

fn expected_damage(state: &EncounterState, actor: &str, effect: &Effect, target: &str) -> f64 {
    let constants = PolicyConstants::default();
    let ctx = ctx(state, &constants);
    let actor = ctx.combatant(actor).unwrap();
    let block = ctx.block(actor).unwrap();
    ctx.effect_value(actor, block, effect, ctx.combatant(target).unwrap(), 0, Footing::default()).0.damage
}

fn misty_step() -> AbilityEntry {
    entry(serde_json::json!({"id": "misty-step", "name": "Misty Step", "kind": "modeled",
        "effects": [{"teleport": {"range": 30, "destination": "unoccupied space you can see"}}]}))
}

fn teleport_value(state: &EncounterState) -> f64 {
    let constants = PolicyConstants::default();
    let ctx = ctx(state, &constants);
    let archer = ctx.combatant("archer").unwrap();
    let teleport = misty_step().effects.remove(0);
    ctx.effect_value(archer, ctx.block(archer).unwrap(), &teleport, ctx.combatant("brute").unwrap(), 0, Footing::default()).0.survival
}

/// The archer holds Misty Step and is engaged by two brutes.
fn blinker() -> EncounterState {
    let mut archer = block("archer", 20, 12);
    archer.actions.push(misty_step());
    let mut brute = block("brute", 30, 12);
    brute.actions.push(melee("claw", 5, "1d8"));
    let mut other = block("other", 30, 12);
    other.actions.push(melee("claw", 5, "1d8"));
    let mut state = encounter(
        vec![archer, brute, other],
        vec![fighter("archer", "party", 20), fighter("brute", "monsters", 30), fighter("other", "monsters", 30)],
    );
    engage(&mut state, "archer", "brute");
    engage(&mut state, "archer", "other");
    state
}

fn send_away(range: u32) -> Effect {
    serde_json::from_value(serde_json::json!({"teleport": {"range": range, "destination": "away", "subject": "target"}})).unwrap()
}

fn flat(id: &str, amount: i32) -> AbilityEntry {
    entry(serde_json::json!({"id": id, "name": id, "kind": "modeled", "effects": [{"damage": {"dice": "0d1", "type": "force", "modifier": amount}}]}))
}

fn mender(id: &str, amount: i32) -> AbilityEntry {
    entry(serde_json::json!({"id": id, "name": id, "kind": "modeled", "effects": [{"heal": {"modifier": amount}}]}))
}

/// Two foes of 30 and 20 HP against allies dealing a flat 10 and 15.
fn short_fight() -> EncounterState {
    let mut a = block("a", 20, 12);
    a.actions.push(flat("zap", 10));
    let mut b = block("b", 20, 12);
    b.actions.push(flat("zap", 15));
    let mut x = block("x", 30, 12);
    x.actions.push(flat("zap", 1));
    let mut y = block("y", 20, 12);
    y.actions.push(flat("zap", 1));
    encounter(vec![a, b, x, y], vec![fighter("a", "party", 20), fighter("b", "party", 20), fighter("x", "monsters", 30), fighter("y", "monsters", 20)])
}

fn rounds_left(state: &EncounterState, actor: &str) -> f64 {
    let constants = PolicyConstants::default();
    let ctx = ctx(state, &constants);
    ctx.rounds_left(ctx.combatant(actor).unwrap())
}

fn acts_before(state: &EncounterState, actor: &str, bearer: &str) -> bool {
    let constants = PolicyConstants::default();
    let ctx = ctx(state, &constants);
    ctx.acts_before_opponents(ctx.combatant(actor).unwrap(), ctx.combatant(bearer).unwrap())
}

/// A Con +2 caster with 80 HP and AC 12, an ally and a brute with a +5 2d6 claw. The brute
/// ranks whichever of the two deals more first.
fn vigil(caster_first: bool) -> EncounterState {
    let mut caster = block("caster", 80, 12);
    caster.ability_scores.constitution = 14;
    caster.actions.push(flat("zap", if caster_first { 20 } else { 10 }));
    let mut ally = block("ally", 80, 12);
    ally.actions.push(flat("zap", 15));
    let mut brute = block("brute", 300, 12);
    brute.actions.push(melee("claw", 5, "2d6"));
    encounter(vec![caster, ally, brute], vec![fighter("caster", "party", 80), fighter("ally", "party", 80), fighter("brute", "monsters", 300)])
}

fn keep(state: &EncounterState) -> f64 {
    let constants = PolicyConstants::default();
    let ctx = ctx(state, &constants);
    ctx.concentration_keep(ctx.combatant("caster").unwrap())
}

fn blast(id: &str, amount: i32, area: bool) -> AbilityEntry {
    let save = serde_json::json!({"saving_throw": {"ability": "dex", "dc": 30, "damage": [{"dice": "0d1", "type": "fire", "modifier": amount}],
        "half_on_success": false, "no_damage_on_success": false}});
    let effect = if area { serde_json::json!({"area": {"area": {"cone": {"size": 60}}, "origin": "self_", "target_count": 4, "effect": save}}) } else { save };
    entry(serde_json::json!({"id": id, "name": id, "kind": "modeled", "effects": [effect]}))
}

/// Con +2 against DC 10: 13 of 20.
const KEEP_DC_10: f64 = 0.65;

/// The claw: 0.70 to hit plus 0.05 crit dice, over an average hit of 7.
const CLAW_HITS: f64 = (0.70 * 7.0 + 0.05 * 7.0) / 7.0;

fn bonus(target: serde_json::Value, change: serde_json::Value) -> TimedModifier {
    serde_json::from_value(serde_json::json!({"change": change, "duration": {"concentration": null}, "source_ability": "bless", "target": target})).unwrap()
}

fn active(bearer: &str, target: serde_json::Value, change: serde_json::Value) -> crate::encounter::ActiveModifier {
    serde_json::from_value(serde_json::json!({"target": target, "change": change, "remaining": {"concentration": null},
        "source": "caster", "bearer": bearer, "source_ability": "bless"}))
    .unwrap()
}

/// `haste_fight` with a brute that also spits acid for a Dexterity save.
fn spitting_fight() -> EncounterState {
    let mut state = haste_fight(25, 300);
    let brute = state.stat_blocks.iter_mut().find(|s| s.id == "brute").unwrap();
    brute.stat_block.actions = vec![entry(serde_json::json!({"id": "spit", "name": "spit", "kind": "modeled", "effects": [{"saving_throw": {
        "ability": "dex", "dc": 13, "half_on_success": true, "no_damage_on_success": false, "damage": [{"dice": "6d6", "type": "acid"}]}}]}))];
    state
}

fn debuff(source: &str, target: serde_json::Value, change: serde_json::Value) -> TimedModifier {
    serde_json::from_value(serde_json::json!({"change": change, "duration": {"concentration": null}, "source_ability": source, "target": target})).unwrap()
}

/// The spell's first effect from the effects file, unwrapped from its area, at DC `dc`.
fn spell_save(spell: &str, dc: i32) -> Effect {
    let file: serde_json::Value = serde_json::from_str(crate::embedded::spell_effects_json()).unwrap();
    let mut effect: Effect = serde_json::from_value(file[spell]["effects"][0].clone()).unwrap();
    if let Effect::Area(area) = effect {
        effect = *area.effect;
    }
    let Effect::SavingThrow(mut save) = effect else { panic!() };
    save.dc = dc;
    Effect::SavingThrow(save)
}

fn spell_modifiers(effect: &Effect) -> Vec<TimedModifier> {
    let Effect::SavingThrow(save) = effect else { panic!() };
    save.on_failure.iter().map(|e| match e {
        Effect::TimedModifier(m) => m.clone(),
        _ => panic!(),
    }).collect()
}

/// `haste_fight` where the caster also scorches for a Dexterity save, so the brute takes
/// save damage from the party.
fn scorching_fight(brute_hp: i32) -> EncounterState {
    let mut state = haste_fight(25, brute_hp);
    snapshot(&mut state, "caster").actions.push(entry(serde_json::json!({"id": "scorch", "name": "scorch", "kind": "modeled", "effects": [{"saving_throw": {
        "ability": "dex", "dc": 13, "half_on_success": true, "no_damage_on_success": false, "damage": [{"dice": "6d6", "type": "fire"}]}}]})));
    state
}

fn dread(concentration: bool) -> Effect {
    serde_json::from_value(serde_json::json!({"saving_throw": {"ability": "wis", "dc": 15, "half_on_success": false, "no_damage_on_success": true, "damage": [],
        "on_failure": [{"condition": {"condition": "frightened", "duration": {"until_save": {"ability": "wis", "concentration": concentration}}, "source_ability": "dread"}}],
        "repeat_damage": [{"dice": "2d6", "type": "force"}]}}))
    .unwrap()
}

fn rider_on(state: &EncounterState, effect: &Effect) -> Value {
    let constants = PolicyConstants::default();
    let ctx = ctx(state, &constants);
    let caster = ctx.combatant("caster").unwrap();
    ctx.effect_value(caster, ctx.block(caster).unwrap(), effect, ctx.combatant("brute").unwrap(), 0, Footing::default()).0
}

/// A caster whose only action casts `spell` at `slot`, with `allies` (id, hp) beside it and
/// one claw-armed ogre per foe.
fn filler(spell: &str, slot: Option<u8>, allies: &[(&str, i32)], foes: usize) -> EncounterState {
    let mut cleric = block("cleric", 30, 12);
    cleric.spell_slots = Some(vec![4; 9]);
    cleric.spellcasting = Some(crate::stat_block::Spellcasting { ability: crate::stat_block::Ability::Wis, save_dc: 14, attack_bonus: 5 });
    cleric.actions.push(AbilityEntry {
        effects: vec![Effect::Cast(crate::effect::Cast { spell_id: spell.into(), slot_level: slot, upcast: false })],
        ..melee("cast", 0, "1d1")
    });
    let mut blocks = vec![cleric];
    let mut combatants = vec![fighter("cleric", "party", 30)];
    for (id, hp) in allies {
        let mut ally = block(id, *hp, 12);
        ally.actions.push(melee("sword", 5, "1d8"));
        blocks.push(ally);
        combatants.push(fighter(id, "party", *hp));
    }
    for n in 0..foes {
        let id = format!("ogre-{n}");
        let mut ogre = block(&id, 60, 12);
        ogre.actions.push(melee("claw", 6, "2d8"));
        combatants.push(fighter(&id, "monsters", 60));
        blocks.push(ogre);
    }
    encounter(blocks, combatants)
}

fn cast_plan(state: &EncounterState) -> Plan {
    choose(state, "cleric", Section::Action, &PolicyConstants::default()).expect("a plan")
}

fn gated_area_homebrew(state: &mut EncounterState, id: &str, gate: serde_json::Value) {
    let mut save = serde_json::json!({"saving_throw": {"ability": "dex", "damage": [{"dice": "8d6", "magical": true, "type": "fire"}], "dc": 0,
        "half_on_success": true, "no_damage_on_success": false}});
    save["saving_throw"].as_object_mut().unwrap().extend(gate.as_object().unwrap().clone());
    let effect = serde_json::json!({"area": {"area": {"sphere": {"radius": 20}}, "effect": save, "origin": "target_point"}});
    state.homebrew_spells.push(serde_json::from_value(serde_json::json!({"id": id, "name": id, "level": 2, "casting_time": "action",
        "concentration": false, "source": "homebrew", "pasted_source": "x", "effects": [effect]})).unwrap());
}

fn wolf_block() -> StatBlock {
    let mut wolf = block("wolf", 11, 13);
    wolf.actions.push(melee("bite", 4, "2d4"));
    wolf
}

fn summon_spell(state: &mut EncounterState, id: &str, count: u32, command: &str, concentration: bool) {
    let effect = serde_json::json!({"summon": {"count": count, "command": command, "stat_block": wolf_block()}});
    state.homebrew_spells.push(serde_json::from_value(serde_json::json!({"id": id, "name": id, "level": 2, "casting_time": "action",
        "concentration": concentration, "source": "homebrew", "pasted_source": "x", "effects": [effect]})).unwrap());
}

/// A wolf of the cleric's side, held by `spell`, Near to every foe.
fn hold_wolf(state: &mut EncounterState, spell: &str, command: crate::summon::SummonCommand, commanded: bool) {
    crate::encounter::add_snapshot(&mut state.stat_blocks, &wolf_block()).unwrap();
    let mut wolf = fighter("wolf", "party", 11);
    wolf.summon = Some(crate::encounter::SummonLink { summoner: "cleric".into(), spell_id: spell.into(), command, commanded });
    for o in state.combatants.iter_mut().filter(|o| o.side_id != "party") {
        wolf.ranges.insert(o.id.clone(), RangeBand::Near);
        o.ranges.insert("wolf".into(), RangeBand::Near);
    }
    state.initiative_order.push("wolf".into());
    state.combatants.push(wolf);
}

fn hold_wolf_commanded(state: &mut EncounterState) {
    state.combatants.iter_mut().find(|c| c.id == "wolf").unwrap().summon.as_mut().unwrap().commanded = true;
}

fn blade_spell(state: &mut EncounterState, repeat: bool) {
    state.homebrew_spells.push(serde_json::from_value(serde_json::json!({"id": "blade", "name": "Blade", "level": 2, "casting_time": "action",
        "concentration": true, "repeat": repeat, "source": "homebrew", "pasted_source": "x", "target_count": 1,
        "effects": [{"attack": {"modifier": 5, "reach": 5, "target_count": 1, "damage": [{"dice": "2d8", "type": "force", "magical": true}]}}]})).unwrap());
}

fn hold_grant(state: &mut EncounterState, armed: bool) {
    let cleric = state.combatants.iter_mut().find(|c| c.id == "cleric").unwrap();
    cleric.concentration = Some("blade".into());
    cleric.repeat = Some(crate::encounter::RepeatGrant { spell_id: "blade".into(), level: 2, armed });
}

fn guardians_state(foes: usize) -> EncounterState {
    filler("spirit-guardians", Some(3), &[("a", 30)], foes)
}

fn set_band(state: &mut EncounterState, band: RangeBand) {
    for c in state.combatants.iter_mut().filter(|c| c.side_id == "party") {
        for r in c.ranges.values_mut() {
            *r = band;
        }
    }
    for c in state.combatants.iter_mut().filter(|c| c.side_id != "party") {
        for r in c.ranges.values_mut() {
            *r = band;
        }
    }
}

fn engage_pair(state: &mut EncounterState, a: &str, b: &str) {
    state.combatants.iter_mut().find(|c| c.id == a).unwrap().engagement.push(b.into());
}

/// Spirit Guardians' 3d8 radiant against an Ogre's Wisdom save at DC 14: it fails on 13 of 20 and
/// takes half on a success, so 13.5 x (0.65 + 0.35 / 2).
const GUARDIANS_PER_FOE: f64 = 13.5 * 0.825;

/// The firings a projected aura earns: one round of closing off the horizon, the bearer's end-of-turn
/// firing at the chance concentration holds, and the `enter` firing as the foes arrive.
fn closing_firings(state: &EncounterState) -> f64 {
    let constants = PolicyConstants::default();
    let ctx = ctx(state, &constants);
    let actor = ctx.combatant("cleric").unwrap();
    let (h, k) = (f64::from(BUFF_HORIZON).min(ctx.rounds_left(actor)), ctx.concentration_keep(actor));
    k * weighted_rounds((h - 1.0).max(0.0), k, false) + k
}

mod policy;
mod step_outs;
mod counters;
mod buffs;
mod forced_moves;
mod haste_and_marks;
mod escapes_and_advantage;
mod teleports;
mod concentration_and_saves;
mod debuffs;
mod fills;
mod summons_and_repeats;
mod zones;

/// Solar's Slaying Bow in miniature: a save that kills at 100 Hit Points or fewer, else deals damage.
fn slaying() -> serde_json::Value {
    serde_json::json!({"saving_throw": {"ability": "dex", "dc": 30, "half_on_success": false, "no_damage_on_success": true, "damage": [],
        "on_failure": [{"hit_point_bands": {"bands": [{"max": 100, "effects": ["dies"]}], "otherwise": [{"damage": {"dice": "12d8", "type": "radiant"}}]}}]}})
}

#[test]
fn a_band_is_valued_as_the_one_the_target_is_in_now() {
    let state = duel(["1d8", "1d8"], [100, 101]);
    let bow: Effect = serde_json::from_value(slaying()).unwrap();
    let killed = expected_damage(&state, "ogre", &bow, "a");
    let hurt = expected_damage(&state, "ogre", &bow, "b");
    assert!(killed > 90.0 && killed <= 100.0, "{killed}");
    assert!(hurt > 45.0 && hurt <= 54.0, "{hurt}");
}

/// `strike_plan` takes the first usable target by threat, so a band kill further down is passed over.
#[test]
fn a_strike_takes_a_band_kill_only_when_no_bigger_threat_is_above_the_band() {
    let pick = |pc_dice: [&str; 2]| {
        let mut state = duel(pc_dice, [250, 90]);
        snapshot(&mut state, "ogre").actions = vec![entry(serde_json::json!({"id": "bow", "name": "bow", "kind": "modeled", "effects": [slaying()]}))];
        choose_action(&state, "ogre").targets
    };
    assert_eq!(pick(["1d8", "1d8"]), ["b"]);
    assert_eq!(pick(["6d12", "1d4"]), ["a"]);
}
