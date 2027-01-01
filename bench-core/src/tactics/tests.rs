use super::*;
use crate::engine;
use crate::effect::{Attack, ChoiceOption, Damage, DamageEffect, Multiattack};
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
    AbilityEntry { magical_effect: false, repeats_spell: false, must_see: None,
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
        resources: Default::default(),
        action_economy: ActionEconomy::default(),
        engagement: vec![],
        ranges: Default::default(),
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
    EncounterState { magic: Default::default(),
        turn_behavior: None,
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
        aura_immunities: vec![],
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
    source_spell: None,
    spell_marked: vec![],
    resolving: None,
    choice: None,
    unseen_at_start: Vec::new(),
    }
}

/// A monster with a claw against PCs whose threat is set by their weapon dice.
fn claw_duel(pc_dice: [&str; 2], pc_hp: [i32; 2]) -> EncounterState {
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
    let mut state = claw_duel(["1d8", "1d8"], [30, 30]);
    snapshot(&mut state, actor).actions = vec![hex(options)];
    choose_action(&state, actor).choice
}

#[test]
fn the_planner_takes_the_best_option_and_the_first_listed_on_a_tie() {
    assert_eq!(choice_of("ogre", [("scare", "frightened"), ("sleep", "unconscious")]).as_deref(), Some("sleep"));
    assert_eq!(choice_of("ogre", [("first", "poisoned"), ("second", "poisoned")]).as_deref(), Some("first"));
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

/// Plans one extra Action in `Section::Action` without adding it to the block, so the baseline attacks stay the only ones buff and debuff values read.
fn effect_plan(state: &EncounterState, actor_id: &str, id: &str, effects: Vec<serde_json::Value>) -> Option<Plan> {
    let ability = entry(serde_json::json!({"id": id, "name": id, "kind": "modeled", "effects": effects}));
    let constants = PolicyConstants::default();
    let ctx = Ctx::new(state, &constants, Some(Section::Action));
    let actor = ctx.combatant(actor_id)?;
    if !can_act(actor) || query::no_actions(state, actor_id) || Ctx::held_back(actor) || ability.effects.is_empty() {
        return None;
    }
    let block = ctx.block(actor)?;
    ctx.plan_for(actor, block, &ability, Section::Action).filter(|plan| plan.score > 0.0)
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

fn opportunity_window(reactor: &str, mover: &str, options: &[&str]) -> ReactionWindow {
    ReactionWindow {
        reactor_id: reactor.into(),
        trigger: WindowTrigger::Opportunity { mover_id: mover.into() },
        options: options.iter().map(|id| engine::ReactionOption { id: id.to_string(), name: id.to_string() }).collect(),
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
        options: vec![engine::ReactionOption { id: "counter".into(), name: "Counter".into() }],
    }
}

fn number_after(reason: &str, label: &str) -> f64 {
    let at = reason.find(label).unwrap_or_else(|| panic!("{reason}")) + label.len();
    reason[at..].split(|c: char| !c.is_ascii_digit() && c != '.' && c != '-').next().unwrap().parse().unwrap()
}

/// The terms of a counter decision's reason, read back from its line, so a test names the term that moved.
struct Price {
    take: bool,
    expected: f64,
    value: f64,
    chance: f64,
    effects: f64,
    reserve: f64,
    use_cost: f64,
    cost: f64,
}

impl Price {
    fn of(reason: &str) -> Price {
        let after = |key: &str| number_after(reason, key);
        Price {
            take: reason.contains(" > reserve "),
            expected: after("expected "),
            value: after("= "),
            chance: after(" × "),
            effects: after("effects "),
            reserve: after("reserve "),
            use_cost: after("use "),
            cost: after("cost "),
        }
    }

    /// The formula holds, whatever the terms are: expected is chance times value plus effects, and the reaction is taken only when it beats what it costs.
    fn check(&self, reason: &str) -> &Self {
        assert!((self.expected - (self.value * self.chance + self.effects)).abs() < 0.1, "expected is value × chance + effects: {reason}");
        assert_eq!(self.take, self.expected > self.reserve + self.use_cost + self.cost, "taken exactly when expected beats reserve + use + cost: {reason}");
        self
    }
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.006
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
    window.options = options.iter().map(|id| engine::ReactionOption { id: id.to_string(), name: id.to_string() }).collect();
    window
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

fn homebrew(state: &mut EncounterState, id: &str, effects: serde_json::Value) {
    state.homebrew_spells.push(crate::testing::homebrew_spell(id, 2, "action", serde_json::json!({"effects": effects, "pasted_source": "x"})));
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

/// The ogre's only action carries the one effect, and the plan `choose` makes of it comes back.
fn lone_effect_plan(state: &EncounterState, effect: serde_json::Value) -> Option<Plan> {
    let mut state = state.clone();
    snapshot(&mut state, "ogre").actions = vec![entry(serde_json::json!({"id": "fx", "name": "fx", "kind": "modeled", "effects": [effect]}))];
    choose(&state, "ogre", Section::Action, &PolicyConstants::default())
}

fn control_of(state: &EncounterState, effect: serde_json::Value) -> f64 {
    lone_effect_plan(state, effect).map_or(0.0, |plan| plan.control)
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
    query::bound_cast_effects(&caster, &SpellBook::srd().unwrap(), cast)
        .unwrap()
        .0
        .into_iter()
        .map(|e| {
            let Effect::TimedModifier(m) = e else { panic!() };
            crate::encounter::ActiveModifier { magic: Default::default(),
                target: m.target,
                change: m.change,
                remaining: m.duration,
                source: Some(source.into()),
                bearer: Some(bearer.into()),
                source_ability: m.source_ability,
                ends_on_damage: false,
                on_end: m.on_end, on_turn_start: vec![], escape: None, by_spell: false, source_spell: None,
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
    query::bound_cast_effects(&caster, &SpellBook::srd().unwrap(), cast)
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
    c.conditions.push(crate::encounter::ConditionInstance { magic: Default::default(), condition, duration: Duration::Concentration, source: None, ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None, grapple: None });
}

fn bind(state: &mut EncounterState, id: &str, dc: i32) {
    let c = state.combatants.iter_mut().find(|c| c.id == id).unwrap();
    c.conditions[0].escape = Some(crate::effect::Escape { check: crate::effect::EscapeCheck::StrengthAthletics, dc: crate::effect::EscapeDc::Fixed(dc), disadvantage: false });
}

fn misty_step() -> AbilityEntry {
    entry(serde_json::json!({"id": "misty-step", "name": "Misty Step", "kind": "modeled",
        "effects": [{"teleport": {"range": 30, "destination": "unoccupied space you can see"}}]}))
}

fn teleport_value(state: &EncounterState) -> f64 {
    let mut state = state.clone();
    snapshot(&mut state, "archer").actions = vec![misty_step()];
    choose(&state, "archer", Section::Action, &PolicyConstants::default()).map_or(0.0, |plan| plan.survival)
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

fn send_away(range: u32) -> serde_json::Value {
    serde_json::json!({"teleport": {"range": range, "destination": "away", "subject": "target"}})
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
        "concentration": true, "repeat": repeat.then_some("bonus_action"), "source": "homebrew", "pasted_source": "x", "target_count": 1,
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

mod policy;
mod step_outs;
mod counters;
mod buffs;
mod forced_moves;
mod granted_moves;
mod grapples;
mod haste_and_marks;
mod escapes_and_advantage;
mod teleports;
mod concentration_and_saves;
mod debuffs;
mod fills;
mod summons_and_repeats;
mod zones;
mod death_ward;
mod valuation_cache;
mod hold;
mod kill_bands;
mod legendary_resistance;
mod save_advantage;
mod magic_resistance;
mod later;
mod horizon;
mod wake;
mod folded_spells;
mod charm;

/// Solar's Slaying Bow in miniature: a save that kills at 100 Hit Points or fewer, else deals damage.
fn slaying() -> serde_json::Value {
    serde_json::json!({"saving_throw": {"ability": "dex", "dc": 30, "half_on_success": false, "no_damage_on_success": true, "damage": [],
        "on_failure": [{"hit_point_bands": {"bands": [{"max": 100, "effects": ["dies"]}], "otherwise": [{"damage": {"dice": "12d8", "type": "radiant"}}]}}]}})
}

#[test]
fn a_band_is_valued_as_the_one_the_target_is_in_now() {
    let bow = entry(serde_json::json!({"id": "bow", "name": "bow", "kind": "modeled", "effects": [slaying()]}));
    let lone = |hp: i32| {
        let mut state = claw_duel(["1d8", "1d8"], [hp, hp]);
        state.combatants.retain(|c| c.id != "b");
        snapshot(&mut state, "ogre").actions = vec![bow.clone()];
        choose_action(&state, "ogre").expected_damage
    };
    let (killed, hurt) = (lone(100), lone(101));
    assert!(killed > 90.0 && killed <= 100.0, "{killed}");
    assert!(hurt > 45.0 && hurt <= 54.0, "{hurt}");
}

#[test]
fn a_confusion_table_removes_70_percent_of_a_turns_threat() {
    let rows = serde_json::from_value::<Vec<crate::effect::BehaviorRow>>(serde_json::json!([
        {"from": 1, "to": 1, "behavior": "move_away"}, {"from": 2, "to": 6, "behavior": "nothing"},
        {"from": 7, "to": 8, "behavior": "attack_random"}, {"from": 9, "to": 10, "behavior": "normal"}
    ]))
    .unwrap();
    assert!(close(behavior::table_factor(10, &rows), 0.7));
}

#[test]
fn a_foes_likely_rolls_come_from_the_alternative_it_can_see_to_use() {
    let mut brute = block("brute", 30, 14);
    brute.actions.push(melee("claw", 5, "1d8"));
    let mut gaze = melee("gaze", 5, "1d8");
    gaze.must_see = Some(crate::effect::MustSee::Target);
    brute.actions.push(gaze);
    let mut state = encounter(vec![block("archer", 20, 12), brute], vec![fighter("archer", "party", 20), fighter("brute", "monsters", 30)]);
    state.settings.rules_vintage = crate::rules_vintage::RulesVintage::CURRENT;
    state.combatants[0].conditions.push(crate::encounter::ConditionInstance { magic: Default::default(), condition: Condition::Invisible, duration: crate::effect::Duration::Rounds(10), source: None, ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None, grapple: None });
    let step: MultiattackStep = serde_json::from_value(serde_json::json!({"alternatives": {"sets": [
        [{"action": {"action_id": "gaze", "count": 1}}, {"action": {"action_id": "claw", "count": 3}}],
        [{"action": {"action_id": "claw", "count": 1}}],
    ]}}))
    .unwrap();
    let constants = PolicyConstants::default();
    let ctx = ctx(&state, &constants);
    let (brute, archer) = (&state.combatants[1], &state.combatants[0]);
    let rolls = |s: &MultiattackStep| ctx.multiattack_step_rolls(brute, ctx.block(brute).unwrap(), s, archer, Rolls::Attacks(AttackFilter::Any), 0, Footing::default()).0;
    let one_claw: MultiattackStep = serde_json::from_value(serde_json::json!({"action": {"action_id": "claw", "count": 1}})).unwrap();
    assert!(rolls(&one_claw) > 0.0);
    assert_eq!(rolls(&step), rolls(&one_claw));
}

#[test]
fn the_planned_command_spell_casts_while_its_caster_holds_an_uncommanded_summon() {
    let mut state = claw_duel(["1d8", "1d8"], [30, 30]);
    let caster = snapshot(&mut state, "a");
    caster.spellcasting = Some(crate::stat_block::Spellcasting { ability: crate::stat_block::Ability::Wis, save_dc: 18, attack_bonus: 0 });
    caster.spell_slots = Some(vec![2]);
    caster.actions = vec![entry(serde_json::json!({"id": "command", "name": "command", "kind": "modeled",
        "effects": [{"cast": {"spell_id": "command", "slot_level": 1, "upcast": false}}]}))];
    state.combatants.iter_mut().find(|c| c.id == "b").unwrap().summon =
        Some(crate::encounter::SummonLink { summoner: "a".into(), spell_id: "conjure".into(), command: crate::summon::SummonCommand::BonusAction, commanded: false });
    state.settings.rules_vintage = crate::rules_vintage::RulesVintage::CURRENT;
    state.active_turn = Some("a".into());
    let plan = choose_action(&state, "a");
    assert_eq!(plan.action_id, "command");
    crate::engine::step_events(&mut state, crate::engine::StepRequest::Action {
        actor_id: "a".into(), action_id: plan.action_id, target_ids: plan.targets, slot_level: None, extra: false, choice: plan.choice,
    }).unwrap();
    assert!(state.combatants.iter().find(|c| c.id == "a").unwrap().action_economy.action_used);
    assert!(state.combatants.iter().find(|c| c.id == "b").unwrap().summon.as_ref().unwrap().is_uncommanded());
}

#[test]
fn a_command_is_only_ever_halt_or_grovel() {
    let choice = |allies: &dyn Fn(&mut EncounterState)| {
        let mut state = claw_duel(["1d8", "1d8"], [30, 30]);
        allies(&mut state);
        engage(&mut state, "ogre", "a");
        let caster = snapshot(&mut state, "a");
        caster.spellcasting = Some(crate::stat_block::Spellcasting { ability: crate::stat_block::Ability::Wis, save_dc: 18, attack_bonus: 0 });
        caster.spell_slots = Some(vec![2]);
        caster.actions = vec![entry(serde_json::json!({"id": "command", "name": "command", "kind": "modeled",
            "effects": [{"cast": {"spell_id": "command", "slot_level": 1, "upcast": false}}]}))];
        choose_action(&state, "a").choice.unwrap()
    };
    assert_eq!(choice(&|state| engage(state, "ogre", "b")), "grovel", "a melee ally makes use of Prone");
    let immune = |state: &mut EncounterState| snapshot(state, "ogre").condition_immunities = vec![Condition::Prone];
    assert_eq!(choice(&immune), "halt", "where Prone adds nothing the tie goes to the first listed, never to approach");
}
