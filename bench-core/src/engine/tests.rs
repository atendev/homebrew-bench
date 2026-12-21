mod attack_and_save_dice;
mod attack_dispositions;
mod attacks_against;
mod cast_windows;
mod combat_basics;
mod concentration_repeat_saves;
mod damage_and_casts;
mod delayed_effects;
mod durations_and_turn_end_saves;
mod dying_and_movement;
mod escape;
mod hit_point_bands;
mod lighting;
mod modifiers_and_haste;
mod no_actions;
mod opportunity_and_legendary;
mod repeat;
mod repeat_damage;
mod save_count;
mod repeat_saves_and_holds;
mod riders;
mod save_rolls_and_teleport;
mod shield_parry_and_windows;
mod source_durations;
mod streams;
mod nested_binding;
mod summon;
mod zone_summon;
mod zones;

use super::*;
use crate::effect::{Attack, Damage};
use crate::encounter::{Side, StatBlockSnapshot};
use crate::reaction::{ReactionAnswer, ReactionOption, WindowTrigger};
use crate::rng::RngState;
use crate::stat_block::{
    AbilityScores, ArmorClass, HitPoints, Senses, Size, SpeedValue,
};

fn test_stat_block(id: &str, name: &str, hp: i32, ac: i32) -> StatBlock {
    StatBlock {
        id: id.into(),
        name: name.into(),
        source: "test".into(),
        schema_version: "1".into(),
        size: Size::Medium,
        size_choice: vec![],
        creature_type: "humanoid".into(),
        alignment: "neutral".into(),
        armor_class: vec![ArmorClass { value: ac, source: None }],
        hit_points: HitPoints { average: hp, dice: format!("{hp}d8") },
        speeds: {
            let mut m = HashMap::new();
            m.insert("walk".into(), SpeedValue { feet: 30, hover: false });
            m
        },
        ability_scores: AbilityScores {
            strength: 10,
            dexterity: 10,
            constitution: 10,
            intelligence: 10,
            wisdom: 10,
            charisma: 10,
        },
        saving_throws: HashMap::new(),
        skills: HashMap::new(),
        initiative: 0,
        proficiency_bonus: 2,
        damage_vulnerabilities: vec![],
        damage_resistances: vec![],
        damage_immunities: vec![],
        condition_immunities: vec![],
        senses: Senses { passive_perception: 10, ..Default::default() },
        languages: vec![],
        challenge_rating: None,
        xp: None,
        lair_xp: None,
        traits: vec![],
        actions: vec![],
        bonus_actions: vec![],
        reactions: vec![],
        legendary_actions: vec![],
        legendary_uses_per_round: 0,
        class: None,
        level: None,
        spell_slots: None,
        dying: false,
        death_saves: DeathSaves::default(),
        gear: vec![],
        spellcasting: None,
        notes: vec![],
        pasted_source: None,
        intake_flags: vec![],
    }
}

fn test_encounter(
    stat_blocks: Vec<StatBlock>,
    combatants: Vec<Combatant>,
) -> EncounterState {
    let stat_block_snapshots: Vec<StatBlockSnapshot> = stat_blocks
        .into_iter()
        .map(|s| StatBlockSnapshot::from_stat_block(s.id.clone(), s))
        .collect();
    let mut state = EncounterState {
        id: "test-enc".into(),
        engine_version: "0.1.0".into(),
        origin_directory: "/tmp".into(),
        stat_blocks: stat_block_snapshots,
        sides: vec![
            Side { id: "ally".into(), name: "Allies".into() },
            Side { id: "enemy".into(), name: "Enemies".into() },
        ],
        combatants,
        round: 1,
        initiative_order: vec![],
        active_turn: None,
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
    };
    state.initiative_order = state.combatants.iter().map(|c| c.id.clone()).collect();
    state.active_turn = state.initiative_order.first().cloned();
    state.update_tamper_hash();
    state
}

fn test_combatant(id: &str, stat_block_id: &str, hp: i32, side: &str) -> Combatant {
    Combatant {
        id: id.into(),
        stat_block_id: stat_block_id.into(),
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
        death_saves: DeathSaves::default(),
        summon: None,
        repeat: None,
    }
}

fn recharge_state(dice: &str, seed: u64) -> EncounterState {
    let mut block = test_stat_block("drake", "Drake", 20, 12);
    block.actions.push(crate::stat_block::AbilityEntry {
        id: "breath".into(),
        name: "Breath".into(),
        desc: None,
        kind: crate::stat_block::AbilityKind::Modeled,
        effects: vec![],
        agent_clauses: vec![],
        default_resolution: None,
        usage: Some(Usage::Recharge { dice: dice.into(), group: None }),
        trigger: None,
    });
    let mut drake = test_combatant("drake", "drake", 20, "enemy");
    drake.resources.insert("drake:breath".into(), 0);
    let mut state = test_encounter(vec![block], vec![drake]);
    state.rng = RngState::new(seed);
    state
}

fn with_condition(mut combatant: Combatant, condition: Condition) -> Combatant {
    combatant.conditions.push(ConditionInstance { condition, duration: Duration::Rounds(1), source: None, ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None });
    combatant
}

fn gated(dice: &str, modifier: i32, damage_type: DamageType, condition: Option<Condition>, from_actor: bool) -> Damage {
    Damage { dice: dice.into(), damage_type, modifier, magical: false, if_target: condition, if_target_from_actor: from_actor }
}

/// A goblin that cannot miss a fighter with an attack made of `damage` and `on_hit` effects.
fn attack_state(damage: Vec<Damage>, on_hit: Vec<Effect>, setup: impl FnOnce(&mut StatBlock, &mut Combatant)) -> EncounterState {
    let mut goblin_block = test_stat_block("goblin", "Goblin", 7, 15);
    goblin_block.actions.push(crate::stat_block::AbilityEntry {
        id: "bite".into(),
        name: "Bite".into(),
        desc: None,
        kind: crate::stat_block::AbilityKind::Modeled,
        effects: vec![Effect::Attack(Attack { modifier: 100, reach: Some(5), range: None, target_count: 1, damage, on_hit })],
        agent_clauses: vec![],
        default_resolution: None,
        usage: None,
        trigger: None,
    });
    let mut fighter_block = test_stat_block("fighter", "Fighter", 100, 5);
    let mut fighter = test_combatant("fighter", "fighter", 100, "ally");
    setup(&mut fighter_block, &mut fighter);
    let goblin = test_combatant("goblin", "goblin", 7, "enemy");
    let mut state = test_encounter(vec![fighter_block, goblin_block], vec![fighter, goblin]);
    state.combatants[0].engagement.push("goblin".into());
    state.combatants[1].engagement.push("fighter".into());
    state.active_turn = Some("goblin".into());
    state
}

/// Hit points the fighter lost to one bite, asserting the attack was a plain (non-critical) hit.
fn bite_damage(state: &mut EncounterState) -> i32 {
    let resp = step(state, StepRequest::Action { actor_id: "goblin".into(), action_id: "bite".into(), target_ids: vec!["fighter".into()], slot_level: None, extra: false, choice: None }).unwrap();
    let attack = resp.events.iter().find(|e| e.kind == "attack").expect("attack event");
    assert_ne!(attack.roll, Some(20), "seed produced a critical hit; pick another seed");
    assert!(attack.message.ends_with("(hit)"), "{}", attack.message);
    100 - state.combatants.iter().find(|c| c.id == "fighter").unwrap().hp
}

fn condition_from(condition: Condition, source: &str) -> ConditionInstance {
    ConditionInstance { condition, duration: Duration::Permanent, source: Some(source.into()), ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None }
}

/// The goblin's "bite" is a saving throw against the fighter; returns the hit points the fighter lost.
fn save_damage(dc: i32, half_on_success: bool, damage: Vec<Damage>, setup: impl FnOnce(&mut StatBlock, &mut Combatant)) -> i32 {
    let mut state = attack_state(vec![], vec![], setup);
    let save = crate::effect::SavingThrow {
        ability: Ability::Dex,
        dc,
        half_on_success,
        no_damage_on_success: false,
        repeat_save: None,
        two_stage: None,
        immunity_after_success: false,
        hp_gate: None,
        creature_type_gate: None,
        creature_type_exclude: None,
        damage,
        on_failure: vec![],
        repeat_damage: vec![],
        save_count: None,
    };
    let goblin = state.stat_blocks.iter_mut().find(|s| s.id == "goblin").unwrap();
    goblin.stat_block.actions[0].effects = vec![Effect::SavingThrow(save)];
    step(&mut state, StepRequest::Action { actor_id: "goblin".into(), action_id: "bite".into(), target_ids: vec!["fighter".into()], slot_level: None, extra: false, choice: None }).unwrap();
    100 - state.combatants.iter().find(|c| c.id == "fighter").unwrap().hp
}

fn fx(value: serde_json::Value) -> Effect {
    serde_json::from_value(value).unwrap()
}

fn ability(id: &str, effects: Vec<Effect>, usage: Option<Usage>) -> crate::stat_block::AbilityEntry {
    crate::stat_block::AbilityEntry {
        id: id.into(),
        name: id.into(),
        desc: None,
        kind: crate::stat_block::AbilityKind::Modeled,
        effects,
        agent_clauses: vec![],
        default_resolution: None,
        usage,
        trigger: None,
    }
}

fn cast(spell_id: &str, slot_level: Option<u8>) -> crate::effect::Cast {
    crate::effect::Cast { spell_id: spell_id.into(), slot_level, upcast: false }
}

fn caster_block(level: u8) -> StatBlock {
    let mut block = test_stat_block("mage", "Mage", 30, 12);
    block.class = Some("caster".into());
    block.dying = true;
    block.level = Some(level);
    block.ability_scores.wisdom = 16;
    block.spellcasting = Some(crate::stat_block::Spellcasting { ability: Ability::Wis, save_dc: 15, attack_bonus: 7 });
    block
}

fn pc_block(id: &str, hp: i32) -> StatBlock {
    let mut block = test_stat_block(id, id, hp, 10);
    block.class = Some("fighter".into());
    block.dying = true;
    block
}

fn smash(modifier: i32, dice: &str, bonus: i32) -> crate::stat_block::AbilityEntry {
    ability(
        "smash",
        vec![fx(serde_json::json!({"attack": {"modifier": modifier, "reach": 5, "target_count": 1,
            "damage": [{"dice": dice, "type": "bludgeoning", "modifier": bonus}]}}))],
        None,
    )
}

/// A brute that attacks a PC; the PC starts in the given state.
fn brute_vs_pc(pc_hp: i32, attack: crate::stat_block::AbilityEntry, setup: impl FnOnce(&mut Combatant)) -> EncounterState {
    let mut brute = test_stat_block("brute", "Brute", 50, 10);
    brute.actions.push(attack);
    let mut pc = test_combatant("pc", "pc", pc_hp, "ally");
    setup(&mut pc);
    let mut state = test_encounter(vec![pc_block("pc", pc_hp), brute], vec![pc, test_combatant("brute", "brute", 50, "enemy")]);
    state.active_turn = Some("brute".into());
    state
}

fn act(state: &mut EncounterState, actor: &str, action: &str, targets: &[&str]) -> Result<Vec<EngineEvent>, EngineError> {
    let target_ids = targets.iter().map(|t| t.to_string()).collect();
    step_events(
        state,
        StepRequest::Action {
            actor_id: actor.into(),
            action_id: action.into(),
            target_ids,
            slot_level: None,
            extra: false,
            choice: None,
        },
    )
}

fn damage_dice(effect: &Effect) -> Vec<(String, i32)> {
    let list = match effect {
        Effect::Attack(a) => a.damage.clone(),
        Effect::SavingThrow(s) => s.damage.clone(),
        Effect::Damage(d) => vec![d.clone()],
        Effect::Area(a) => return damage_dice(&a.effect),
        _ => vec![],
    };
    list.into_iter().map(|d| (d.dice, d.modifier)).collect()
}

fn bound(spell: &str, slot: Option<u8>) -> Vec<Effect> {
    bound_cast_effects(&caster_block(1), &SpellBook::srd().unwrap(), &cast(spell, slot))
        .expect("bound")
        .0
}

fn slotted_caster(spell: &str, slot: Option<u8>) -> StatBlock {
    let mut block = caster_block(17);
    block.spell_slots = Some(vec![4, 3, 3, 3, 3, 2, 2, 1, 1]);
    block
        .actions
        .push(ability(spell, vec![Effect::Cast(cast(spell, slot))], None));
    block
}

fn ember_bolt() -> crate::spell::SpellEffect {
    crate::spell::SpellEffect::parse(serde_json::json!({
        "id": "ember-bolt", "name": "Ember Bolt", "source": "homebrew", "pasted_source": "Ember Bolt. 1st-level evocation...",
        "level": 1, "casting_time": "action", "concentration": false,
        "effects": [{"attack": {"modifier": 0, "target_count": 1, "damage": [{"dice": "1d6", "type": "fire"}]}}],
    }))
    .unwrap()
}

fn ember_duel(homebrew: Vec<crate::spell::SpellEffect>) -> Vec<EngineEvent> {
    let mut state = test_encounter(
        vec![slotted_caster("ember-bolt", Some(1)), test_stat_block("orc", "orc", 20, 10)],
        vec![test_combatant("mage", "mage", 30, "ally"), test_combatant("orc", "orc", 20, "enemy")],
    );
    state.homebrew_spells = homebrew;
    act(&mut state, "mage", "ember-bolt", &["orc"]).unwrap()
}

fn asking_caster(faces: Vec<u32>, engine_fills_rest: bool) -> EncounterState {
    let mut block = caster_block(1);
    block.actions.push(ability("mend", vec![fx(serde_json::json!({"heal": {"dice": "2d4", "modifier": 1}}))], None));
    block.bonus_actions.push(ability("ward", vec![fx(serde_json::json!({"temp_hp": {"dice": "1d6", "modifier": 2}}))], None));
    let mut ally = test_combatant("pc", "pc", 20, "ally");
    ally.hp = 5;
    let mut state = test_encounter(vec![block, pc_block("pc", 20)], vec![test_combatant("mage", "mage", 30, "ally"), ally]);
    state.settings.pc_dice = PcDice::Ask;
    state.player_dice.faces = faces.into();
    state.player_dice.engine_fills_rest = engine_fills_rest;
    state
}

fn three_way_encounter() -> EncounterState {
    let blocks = vec![test_stat_block("a", "A", 20, 10), test_stat_block("b", "B", 20, 10), test_stat_block("c", "C", 20, 10)];
    let mut state = test_encounter(blocks, vec![test_combatant("a", "a", 20, "ally"), test_combatant("b", "b", 20, "enemy"), test_combatant("c", "c", 20, "enemy")]);
    state.combatants[0].ranges.insert("b".into(), RangeBand::Engaged);
    state.combatants[1].ranges.insert("a".into(), RangeBand::Engaged);
    state.combatants[0].engagement.push("b".into());
    state.combatants[1].engagement.push("a".into());
    state.combatants[0].ranges.insert("c".into(), RangeBand::Near);
    state.combatants[2].ranges.insert("a".into(), RangeBand::Near);
    state
}

fn weapon(id: &str, modifier: i32, damage: i32, range: Option<(u32, u32)>, usage: Option<Usage>) -> crate::stat_block::AbilityEntry {
    crate::stat_block::AbilityEntry {
        id: id.into(),
        name: id.into(),
        desc: None,
        kind: crate::stat_block::AbilityKind::Modeled,
        effects: vec![Effect::Attack(Attack {
            modifier,
            reach: range.is_none().then_some(5),
            range,
            target_count: 1,
            damage: vec![Damage { dice: "1d4".into(), damage_type: DamageType::Slashing, modifier: damage, magical: false, if_target: None, if_target_from_actor: false }],
            on_hit: vec![],
        })],
        agent_clauses: vec![],
        default_resolution: None,
        usage,
        trigger: None,
    }
}

/// `a` (ally) is engaged with enemies `b` and `c`; each enemy has one sure-hit claw.
fn provoking_encounter(claw_damage: i32) -> EncounterState {
    let mut state = three_way_encounter();
    for id in ["b", "c"] {
        let snapshot = state.stat_blocks.iter_mut().find(|s| s.id == id).unwrap();
        snapshot.stat_block.actions.push(weapon("claw", 100, claw_damage, None, None));
    }
    state.combatants[0].ranges.insert("c".into(), RangeBand::Engaged);
    state.combatants[2].ranges.insert("a".into(), RangeBand::Engaged);
    state.combatants[0].engagement.push("c".into());
    state.combatants[2].engagement.push("a".into());
    state.initiative_order = vec!["a".into(), "b".into(), "c".into()];
    state.active_turn = Some("a".into());
    state
}

fn oa(reactor: &str, attack: Option<&str>) -> OpportunityAttack {
    OpportunityAttack { reactor_id: reactor.into(), attack_id: attack.map(Into::into) }
}

fn no_provoke_trait() -> crate::stat_block::AbilityEntry {
    crate::stat_block::AbilityEntry {
        id: "flyby".into(),
        name: "Flyby".into(),
        desc: None,
        kind: crate::stat_block::AbilityKind::Modeled,
        effects: vec![Effect::NoProvoke],
        agent_clauses: vec![],
        default_resolution: None,
        usage: None,
        trigger: None,
    }
}

fn nimble_escape() -> crate::stat_block::AbilityEntry {
    crate::stat_block::AbilityEntry {
        id: "nimble-escape".into(),
        name: "Nimble Escape".into(),
        effects: vec![Effect::Disengage],
        ..no_provoke_trait()
    }
}

fn blast(id: &str, damage: i32, usage: Option<Usage>) -> crate::stat_block::AbilityEntry {
    let damage = Damage { dice: "1d1".into(), damage_type: DamageType::Force, modifier: damage - 1, magical: false, if_target: None, if_target_from_actor: false };
    ability(id, vec![Effect::Damage(damage)], usage)
}

/// Initiative `pc`, `dragon`, `knight`. The dragon has two legendary uses.
fn legendary_encounter() -> EncounterState {
    let mut dragon = test_stat_block("dragon", "Dragon", 100, 18);
    dragon.legendary_uses_per_round = 2;
    dragon.legendary_actions = vec![
        blast("tail", 1, None),
        blast("wing", 1, Some(Usage::Recharge { dice: "6".into(), group: None })),
        blast("roar", 1, Some(Usage::PerDay { uses: 1, group: None })),
        blast("bite", 1, Some(Usage::CooldownUntilNextTurn)),
    ];
    test_encounter(
        vec![pc_block("pc", 200), dragon, pc_block("knight", 200)],
        vec![
            test_combatant("pc", "pc", 200, "ally"),
            test_combatant("dragon", "dragon", 100, "enemy"),
            test_combatant("knight", "knight", 200, "ally"),
        ],
    )
}

fn lu(holder: &str, action: &str, targets: &[&str]) -> LegendaryUse {
    LegendaryUse { holder_id: holder.into(), action_id: action.into(), target_ids: targets.iter().map(|t| t.to_string()).collect() }
}

fn end_turn_with(state: &mut EncounterState, legendary: Vec<LegendaryUse>) -> Result<Vec<EngineEvent>, EngineError> {
    step_events(state, StepRequest::EndTurn { legendary })
}

fn refused(state: &mut EncounterState, legendary: Vec<LegendaryUse>) -> String {
    let before = serde_json::to_value(&*state).unwrap();
    let err = end_turn_with(state, legendary).unwrap_err();
    assert_eq!(serde_json::to_value(&*state).unwrap(), before, "a refused end-turn changes nothing");
    err.to_string()
}

fn fixture_block(id: &str) -> StatBlock {
    serde_json::from_str(crate::embedded::fixture_json(id).unwrap()).unwrap()
}

fn lit(monster: StatBlock, lighting: crate::effect::Lighting) -> EncounterState {
    let id = monster.id.clone();
    let mut state = test_encounter(
        vec![monster, test_stat_block("fighter", "Fighter", 100, 10)],
        vec![test_combatant(&id, &id, 50, "enemy"), test_combatant("fighter", "fighter", 100, "ally")],
    );
    state.settings.lighting = lighting;
    state
}

fn attack_disposition(monster: &str, lighting: crate::effect::Lighting) -> RollDisposition {
    let state = lit(fixture_block(monster), lighting);
    disposition(&state, &state.combatants[0], &state.combatants[1], &sword())
}

fn dark(darkvision: bool) -> EncounterState {
    let mut state = lit(fixture_block("kobold-warrior"), crate::effect::Lighting::Darkness);
    state.stat_blocks[0].stat_block.senses.darkvision = darkvision.then_some(60);
    state
}

fn dex_save() -> crate::effect::SavingThrow {
    crate::effect::SavingThrow {
        ability: Ability::Dex,
        dc: 15,
        half_on_success: false,
        no_damage_on_success: false,
        repeat_save: None,
        two_stage: None,
        immunity_after_success: false,
        hp_gate: None,
        creature_type_gate: None,
        creature_type_exclude: None,
        damage: vec![],
        on_failure: vec![],
        repeat_damage: vec![],
        save_count: None,
    }
}

fn save_of(state: &mut EncounterState, saver: &str, seed: u64) -> (EngineEvent, RngState) {
    let mut stream = Stream::from_seed(seed);
    let mut events = vec![];
    resolve_save(state, &mut stream, "fighter", saver, &dex_save(), &mut events).unwrap();
    (events.into_iter().find(|e| e.kind == "save").unwrap(), stream.state())
}

fn save_trait(name: &str, disposition: &str) -> crate::stat_block::AbilityEntry {
    let mut entry = ability(name, vec![fx(serde_json::json!({"roll_modifier": {"lighting": "sunlight", "disposition": disposition, "target": {"saving_throws": {"ability": null}}}}))], None);
    entry.name = name.into();
    entry
}

fn party_block(id: &str) -> StatBlock {
    serde_json::from_str(crate::embedded::party_member_json(id).unwrap()).unwrap()
}

const CASTER: &str = "standard-caster-05";

/// `attacker` (a fixture) on its turn beside `defender`, with reaction windows on.
fn windowed(attacker: StatBlock, defender: StatBlock, defender_side: &str, seed: u64) -> EncounterState {
    let (a, d) = (attacker.id.clone(), defender.id.clone());
    let (a_hp, d_hp) = (attacker.hit_points.average, defender.hit_points.average);
    let mut state = test_encounter(
        vec![attacker, defender],
        vec![test_combatant(&a, &a, a_hp, "enemy"), test_combatant(&d, &d, d_hp, defender_side)],
    );
    state.settings.reaction_windows = true;
    state.rng = RngState::new(seed);
    state
}

fn answering(state: &EncounterState, answers: Vec<ReactionAnswer>) -> EncounterState {
    let mut state = state.clone();
    state.reactions.decider = crate::reaction::ReactionDecider::Queued(answers.into());
    state
}

fn attack_roll(events: &[EngineEvent]) -> (u32, i32) {
    let e = events.iter().find(|e| e.kind == "attack").expect("attack");
    (e.roll.unwrap(), e.total.unwrap())
}

/// The first seed whose ogre greatclub on the caster rolls a d20 that `keep` accepts.
fn ogre_on_caster(keep: impl Fn(u32, i32) -> bool) -> EncounterState {
    for seed in 1..2000 {
        let state = windowed(fixture_block("ogre"), party_block(CASTER), "ally", seed);
        let mut probe = state.clone();
        probe.settings.reaction_windows = false;
        let (roll, total) = attack_roll(&act(&mut probe, "ogre", "greatclub", &[CASTER]).unwrap());
        if keep(roll, total) {
            return state;
        }
    }
    panic!("no seed");
}

fn shieldable() -> EncounterState {
    ogre_on_caster(|roll, total| roll != 20 && (12..17).contains(&total))
}

fn knight_state(seed: u64) -> EncounterState {
    windowed(fixture_block("ogre"), fixture_block("knight"), "ally", seed)
}

/// `a` moves away from `b` and `c`, initiative a, b, c, with windows on.
fn windowed_move(claw_damage: i32) -> EncounterState {
    let mut state = provoking_encounter(claw_damage);
    state.settings.reaction_windows = true;
    answering(&state, vec![])
}

fn move_away(state: &mut EncounterState, opportunity: &[OpportunityAttack], declined: &[&str]) -> Vec<EngineEvent> {
    let declined: Vec<String> = declined.iter().map(|d| d.to_string()).collect();
    move_combatant(state, "a", None, RangeBand::Far, 35, opportunity, &declined).unwrap()
}

fn by_policy(state: &EncounterState) -> EncounterState {
    let mut state = state.clone();
    state.reactions.decider = crate::reaction::ReactionDecider::Policy(Default::default());
    state
}

fn reasons(events: &[EngineEvent]) -> Vec<&str> {
    events.iter().filter(|e| e.kind == "reaction_reason").map(|e| e.message.as_str()).collect()
}

/// `mover` (on its turn) engaged with `reactor`, both from blocks, windows on, the policy deciding.
fn stepping_out(mover: StatBlock, reactor: StatBlock) -> EncounterState {
    let (m, r) = (mover.id.clone(), reactor.id.clone());
    let mut state = windowed(mover, reactor, "ally", 3);
    set_band(&mut state, 0, &m, &r, RangeBand::Engaged).unwrap();
    state.active_turn = Some(m);
    by_policy(&state)
}

fn step_out(state: &mut EncounterState) -> Vec<EngineEvent> {
    let mover = state.combatants[0].id.clone();
    move_combatant(state, &mover, None, RangeBand::Near, 5, &[], &[]).unwrap()
}

fn borne(bearer: &str, source: &str, ability: Option<&str>, target: ModifierTarget, change: ModifierChange) -> ActiveModifier {
    ActiveModifier {
        target,
        change,
        remaining: Duration::Concentration,
        source: Some(source.into()),
        bearer: Some(bearer.into()),
        source_ability: ability.map(Into::into),
        ends_on_damage: false,
        on_end: vec![],
        started_round: 0,
        while_condition: None,
    }
}

fn sure_caster(id: &str, spell: &str) -> StatBlock {
    let mut block = slotted_caster(spell, Some(3));
    block.id = id.into();
    block.spellcasting.as_mut().unwrap().save_dc = 40;
    block
}

fn caster_and(ally: bool, spell: &str) -> EncounterState {
    let side = if ally { "ally" } else { "enemy" };
    test_encounter(
        vec![sure_caster("mage", spell), test_stat_block("other", "Other", 40, 12)],
        vec![test_combatant("mage", "mage", 30, "ally"), test_combatant("other", "other", 40, side)],
    )
}

fn speed_of(state: &EncounterState, id: &str) -> u32 {
    walk_speed(state, &state.combatants[index_of(state, id).unwrap()])
}

fn ac_of(state: &EncounterState, id: &str) -> i32 {
    ac_modifier(state, &state.combatants[index_of(state, id).unwrap()])
}

fn hasted(casters: &[&str]) -> EncounterState {
    let mut other = test_stat_block("other", "Other", 40, 12);
    other.actions.push(smash(4, "1d4", 0));
    other.actions.push(ability("flurry", vec![fx(serde_json::json!({"multiattack": {"steps": [{"action": {"action_id": "smash", "count": 2}}]}}))], None));
    other.actions.push(ability("bolt", vec![Effect::Cast(cast("fire-bolt", None))], None));
    other.actions.push(ability("sweep", vec![fx(serde_json::json!({"attack": {"modifier": 4, "reach": 5, "target_count": 2, "damage": [{"dice": "1d4", "type": "slashing"}]}}))], None));
    let mut blocks: Vec<StatBlock> = casters.iter().map(|id| sure_caster(id, "haste")).collect();
    blocks.extend([other, test_stat_block("foe", "Foe", 500, 1)]);
    let mut combatants: Vec<Combatant> = casters.iter().map(|id| test_combatant(id, id, 30, "ally")).collect();
    combatants.extend([test_combatant("other", "other", 40, "ally"), test_combatant("foe", "foe", 500, "enemy")]);
    let mut state = test_encounter(blocks, combatants);
    for id in casters {
        state.active_turn = Some(id.to_string());
        act(&mut state, id, "haste", &["other"]).unwrap();
    }
    state
}

fn extra(state: &mut EncounterState, actor: &str, action: &str, targets: &[&str]) -> Result<Vec<EngineEvent>, EngineError> {
    let target_ids = targets.iter().map(|t| t.to_string()).collect();
    step_events(state, StepRequest::Action { actor_id: actor.into(), action_id: action.into(), target_ids, slot_level: None, extra: true, choice: None })
}

fn refusal(result: Result<Vec<EngineEvent>, EngineError>) -> String {
    match result {
        Err(EngineError::Illegal(m)) => m,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

fn drop_concentration(state: &mut EncounterState, id: &str) -> Vec<EngineEvent> {
    let mut stream = Stream::from_state(state.rng.clone());
    let mut events = vec![];
    break_concentration(state, &mut stream, id, &mut events).unwrap();
    state.rng = stream.state();
    events
}

fn end_turn(state: &mut EncounterState) {
    step_events(state, StepRequest::end_turn()).unwrap();
}

fn incapacitated(state: &EncounterState, id: &str) -> bool {
    state.combatants[index_of(state, id).unwrap()].conditions.iter().any(|c| c.condition == Condition::Incapacitated)
}

/// `fighter` (ally) attacks `goblin` (enemy); neither is engaged unless `setup` engages them.
fn duel(setup: impl FnOnce(&mut Vec<StatBlock>, &mut Vec<Combatant>)) -> EncounterState {
    let mut blocks = vec![test_stat_block("fighter", "Fighter", 20, 16), test_stat_block("goblin", "Goblin", 7, 15)];
    let mut combatants = vec![test_combatant("fighter", "fighter", 20, "ally"), test_combatant("goblin", "goblin", 7, "enemy")];
    setup(&mut blocks, &mut combatants);
    test_encounter(blocks, combatants)
}

fn duel_disposition(setup: impl FnOnce(&mut Vec<StatBlock>, &mut Vec<Combatant>)) -> RollDisposition {
    let state = duel(setup);
    disposition(&state, &state.combatants[0], &state.combatants[1], &sword())
}

fn engage_duel(combatants: &mut [Combatant]) {
    combatants[0].engagement.push("goblin".into());
    combatants[1].engagement.push("fighter".into());
}

fn sourced(condition: Condition, source: Option<&str>) -> ConditionInstance {
    ConditionInstance { condition, duration: Duration::Permanent, source: source.map(Into::into), ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None }
}

fn sees_invisible_trait(block: &mut StatBlock) {
    block.traits.push(crate::stat_block::AbilityEntry { effects: vec![Effect::SeeInvisible], ..no_provoke_trait() });
}

fn see_invisibility(state: &mut EncounterState, bearer: &str) {
    state.active_modifiers.push(borne(bearer, bearer, Some("see-invisibility"), ModifierTarget::SeeInvisible, ModifierChange::None));
}

fn bare_attack(reach: Option<u32>, range: Option<(u32, u32)>) -> crate::effect::Attack {
    crate::effect::Attack { modifier: 0, reach, range, target_count: 1, damage: vec![], on_hit: vec![] }
}

fn bow() -> crate::effect::Attack {
    bare_attack(None, Some((80, 320)))
}

fn sword() -> crate::effect::Attack {
    bare_attack(Some(5), None)
}

/// The fighter shoots the goblin with `attack`.
fn shot_disposition(attack: &crate::effect::Attack, setup: impl FnOnce(&mut Vec<StatBlock>, &mut Vec<Combatant>)) -> RollDisposition {
    let state = duel(setup);
    disposition(&state, &state.combatants[0], &state.combatants[1], attack)
}

/// A one-damage bite (1d1) the goblin rolls against the fighter, on the first seed whose
/// natural d20 satisfies `natural`. Returns the state after it, the attack event and every event.
fn bite_on(state: &EncounterState, natural: impl Fn(u32) -> bool) -> (EncounterState, EngineEvent, Vec<EngineEvent>) {
    for seed in 1..5000 {
        let mut trial = state.clone();
        trial.rng = RngState::new(seed);
        let resp = step(&mut trial, StepRequest::Action { actor_id: "goblin".into(), action_id: "bite".into(), target_ids: vec!["fighter".into()], slot_level: None, extra: false, choice: None }).unwrap();
        let attack = resp.events.iter().find(|e| e.kind == "attack").expect("attack event").clone();
        if natural(attack.roll.unwrap()) {
            return (trial, attack, resp.events);
        }
    }
    panic!("no seed rolled the wanted natural d20");
}

fn one_damage_bite(setup: impl FnOnce(&mut StatBlock, &mut Combatant)) -> EncounterState {
    attack_state(vec![gated("1d1", 0, DamageType::Piercing, None, false)], vec![], setup)
}

fn disengage_bite(state: &mut EncounterState, band: RangeBand) {
    state.combatants[0].engagement.clear();
    state.combatants[1].engagement.clear();
    state.combatants[0].ranges.insert("goblin".into(), band);
    state.combatants[1].ranges.insert("fighter".into(), band);
}

fn fighter_of(state: &EncounterState) -> &Combatant {
    state.combatants.iter().find(|c| c.id == "fighter").unwrap()
}

fn save_on(ability: Ability) -> crate::effect::SavingThrow {
    crate::effect::SavingThrow { ability, ..dex_save() }
}

fn saver_with(conditions: &[Condition]) -> EncounterState {
    let mut state = lit(test_stat_block("saver", "Saver", 50, 10), crate::effect::Lighting::Unspecified);
    state.combatants[0].conditions.extend(conditions.iter().map(|c| sourced(*c, None)));
    state
}

/// The `saver` makes `save` against the fighter on `seed`: its save event, every event, and the stream after it.
fn save_by(state: &mut EncounterState, save: crate::effect::SavingThrow, seed: u64) -> (EngineEvent, Vec<EngineEvent>, RngState) {
    let mut stream = Stream::from_seed(seed);
    let mut events = vec![];
    resolve_save(state, &mut stream, "fighter", "saver", &save, &mut events).unwrap();
    (events.iter().find(|e| e.kind == "save").unwrap().clone(), events, stream.state())
}

/// A blinker engaged by a fighter and a paladin, with the fighter also engaged by a cleric.
fn blinker_state(effect: serde_json::Value) -> EncounterState {
    let mut blinker = test_stat_block("blinker", "Blinker", 30, 12);
    blinker.actions.push(ability("blink", vec![fx(effect)], None));
    let blocks = vec![blinker, test_stat_block("fighter", "Fighter", 30, 12), test_stat_block("paladin", "Paladin", 30, 12), test_stat_block("cleric", "Cleric", 30, 12)];
    let mut combatants = vec![
        test_combatant("blinker", "blinker", 30, "enemy"),
        test_combatant("fighter", "fighter", 30, "ally"),
        test_combatant("paladin", "paladin", 30, "ally"),
        test_combatant("cleric", "cleric", 30, "enemy"),
    ];
    for (a, b) in [(0, 1), (0, 2), (1, 3)] {
        let (x, y) = (combatants[a].id.clone(), combatants[b].id.clone());
        combatants[a].engagement.push(y);
        combatants[b].engagement.push(x);
    }
    let mut state = test_encounter(blocks, combatants);
    state.active_turn = Some("blinker".into());
    state
}

fn engaged_with(state: &EncounterState, id: &str) -> Vec<String> {
    let mut engaged = state.combatants.iter().find(|c| c.id == id).unwrap().engagement.clone();
    engaged.sort();
    engaged
}

const SELF_TELEPORT: &str = r#"{"teleport": {"range": 30, "destination": "unoccupied space you can see"}}"#;

fn ranged_blinker_state(effect: serde_json::Value, teleport_near: bool) -> EncounterState {
    let mut state = blinker_state(effect);
    state.settings.teleport_near = teleport_near;
    for (a, b, band) in [("blinker", "fighter", RangeBand::Engaged), ("blinker", "paladin", RangeBand::Engaged), ("fighter", "cleric", RangeBand::Engaged), ("blinker", "cleric", RangeBand::Far), ("paladin", "cleric", RangeBand::Far)] {
        state.combatants.iter_mut().find(|c| c.id == a).unwrap().ranges.insert(b.into(), band);
        state.combatants.iter_mut().find(|c| c.id == b).unwrap().ranges.insert(a.into(), band);
    }
    state
}

fn range(state: &EncounterState, a: &str, b: &str) -> RangeBand {
    state.combatants.iter().find(|c| c.id == a).unwrap().ranges[b]
}

fn counterer(id: &str, save_dc: i32) -> StatBlock {
    let mut block = slotted_caster("fireball", Some(3));
    block.id = id.into();
    block.spellcasting.as_mut().unwrap().save_dc = save_dc;
    let mut entry = ability("counterspell", vec![Effect::Cast(cast("counterspell", Some(3)))], None);
    entry.name = "Counterspell".into();
    entry.trigger = Some(ReactionTrigger::enemy_spell_cast());
    block.reactions.push(entry);
    block
}

fn counter_encounter(counter_dc: i32, gate: bool) -> EncounterState {
    let mut state = test_encounter(
        vec![slotted_caster("fireball", Some(3)), counterer("warlock", counter_dc), test_stat_block("other", "Other", 60, 12)],
        vec![test_combatant("mage", "mage", 30, "enemy"), test_combatant("warlock", "warlock", 30, "ally"), test_combatant("other", "other", 60, "ally")],
    );
    state.settings.spell_cast_windows = gate;
    state
}

fn kinds(events: &[EngineEvent]) -> Vec<&str> {
    events.iter().map(|e| e.kind.as_str()).collect()
}

fn warlock_reaction_distances(distances: &[Option<u32>], engaged: bool) -> EncounterState {
    let mut state = counter_encounter(40, true);
    let warlock = &mut state.stat_blocks[1].stat_block;
    let template = warlock.reactions.pop().unwrap();
    for (i, within_feet) in distances.iter().enumerate() {
        let mut entry = template.clone();
        entry.id = format!("option-{i}");
        entry.name = format!("Option {i}");
        entry.trigger = Some(ReactionTrigger::SpellCast { caster: SpellCaster::Enemy, within_feet: *within_feet });
        warlock.reactions.push(entry);
    }
    if engaged {
        state.combatants[1].engagement.push("mage".into());
    }
    answering(&state, vec![])
}

fn window_options(mut state: EncounterState) -> Option<Vec<String>> {
    act(&mut state, "mage", "fireball", &["other"]).unwrap();
    state.reactions.waiting.as_ref().map(|w| w.options.iter().map(|o| o.id.clone()).collect())
}

fn warlock_reaction_effects(effects: Vec<serde_json::Value>, engaged: bool) -> EncounterState {
    let mut state = counter_encounter(40, true);
    state.stat_blocks[1].stat_block.reactions[0].effects = effects.into_iter().map(fx).collect();
    if engaged {
        state.combatants[1].engagement.push("mage".into());
    }
    answering(&state, vec![])
}

fn melee_attack(reach: u32) -> serde_json::Value {
    serde_json::json!({"attack": {"modifier": 5, "reach": reach, "target_count": 1, "damage": []}})
}

fn reaction_window(effects: Vec<serde_json::Value>, engaged: bool) -> Option<Vec<String>> {
    window_options(warlock_reaction_effects(effects, engaged))
}

fn clause_bolt() -> crate::spell::SpellEffect {
    let mut spell = ember_bolt();
    spell.agent_clauses = vec!["The target smolders.".into(), "Light spreads.".into()];
    spell.upcast_clause = Some("One more target per slot level.".into());
    spell
}

fn clause_encounter(spell: crate::spell::SpellEffect, counter_dc: i32) -> EncounterState {
    let mut state = counter_encounter(counter_dc, true);
    let mut block = slotted_caster(&spell.id, Some(2));
    block.id = "mage".into();
    block.actions[0].effects = vec![Effect::Cast(crate::effect::Cast { spell_id: spell.id.clone(), slot_level: Some(2), upcast: true })];
    state.stat_blocks[0].stat_block = block;
    state.homebrew_spells = vec![spell];
    state
}

fn srd_clause_cast(counter_dc: i32, answer: ReactionAnswer) -> Vec<EngineEvent> {
    let mut state = counter_encounter(counter_dc, true);
    let mut block = slotted_caster("dominate-person", Some(6));
    block.id = "mage".into();
    state.stat_blocks[0].stat_block = block;
    let mut state = answering(&state, vec![answer]);
    act(&mut state, "mage", "dominate-person", &["other"]).unwrap()
}

fn dice(bearer: &str, ability: &str, target: ModifierTarget, change: ModifierChange) -> ActiveModifier {
    borne(bearer, "cleric", Some(ability), target, change)
}

fn bless_on(bearer: &str, target: ModifierTarget) -> ActiveModifier {
    dice(bearer, "bless", target, ModifierChange::AddDice("1d4".into()))
}

fn all_saves() -> ModifierTarget {
    ModifierTarget::SavingThrows { ability: None }
}

/// The face a die note such as ` (+1d4 bless: 3)` names after `label`.
fn face_after(message: &str, label: &str) -> i32 {
    let at = message.find(label).unwrap_or_else(|| panic!("{label} not in {message}")) + label.len();
    message[at..].split(')').next().unwrap().trim().parse().unwrap()
}

fn fighter_swings(state: &mut EncounterState, seed: u64) -> (EngineEvent, RngState) {
    let mut stream = Stream::from_seed(seed);
    let mut events = vec![];
    resolve_effect(state, &mut stream, "fighter", Effect::Attack(sword()), &["goblin".to_string()], &mut events).unwrap();
    (events.into_iter().find(|e| e.kind == "attack").unwrap(), stream.state())
}

/// The total and the stream afterwards of a concentration, repeat, death and spell save,
/// each a Constitution save the `saver` makes on `seed` under `modifiers`.
fn four_saves(flat: bool, modifiers: &[ActiveModifier], seed: u64) -> [(i32, RngState); 4] {
    let fresh = || {
        let mut state = saver_with(&[]);
        state.settings.flat_save_bonuses = flat;
        state.rng = Stream::from_seed(seed).state();
        state.active_modifiers = modifiers.to_vec();
        state
    };
    let total = |events: &[EngineEvent], kind: &str| {
        let event = events.iter().find(|e| e.kind == kind).unwrap();
        event.total.unwrap_or_else(|| event.roll.unwrap() as i32)
    };

    let concentration = {
        let mut state = fresh();
        state.combatants[0].concentration = Some("web".into());
        let mut stream = Stream::from_seed(seed);
        let mut events = vec![];
        apply_damage(&mut state, &mut stream, "saver", 5, Some("fighter"), false, false, &mut events).unwrap();
        (total(&events, "concentration_save"), stream.state())
    };
    let repeat = {
        let mut state = fresh();
        state.combatants[0].conditions.push(ConditionInstance { condition: Condition::Poisoned, duration: Duration::UntilSave { ability: Ability::Con, dc: None, concentration: false }, source: None, ends_on_damage: false, started_round: 1, source_ability: None, zone: None, escape: None });
        let mut events = vec![];
        process_repeat_saves(&mut state, "saver", &mut events).unwrap();
        (total(&events, "repeat_save"), state.rng)
    };
    let death = {
        let mut state = fresh();
        state.stat_blocks[0].stat_block.dying = true;
        state.combatants[0].hp = 0;
        state.combatants[0].end_state = EndState::Unconscious;
        let mut events = vec![];
        roll_death_saves(&mut state, "saver", &mut events).unwrap();
        (total(&events, "death_save"), state.rng)
    };
    let spell = {
        let mut state = fresh();
        let (event, _, after) = save_by(&mut state, save_on(Ability::Con), seed);
        (event.total.unwrap(), after)
    };
    [concentration, repeat, death, spell]
}

fn flat_on(ability: Option<Ability>, n: i32) -> ActiveModifier {
    dice("saver", "aura", ModifierTarget::SavingThrows { ability }, ModifierChange::Add(n))
}

fn repeater(on: bool) -> EncounterState {
    let mut state = saver_with(&[]);
    state.settings.repeat_saves = on;
    state
}

fn held(condition: Condition, ability: Ability, dc: Option<i32>, source_ability: Option<&str>) -> ConditionInstance {
    ConditionInstance { condition, duration: Duration::UntilSave { ability, dc, concentration: false }, source: Some("fighter".into()), ends_on_damage: false, started_round: 1, source_ability: source_ability.map(Into::into), zone: None, escape: None }
}

fn dragging(ability: Ability, dc: Option<i32>, source_ability: Option<&str>, on_end: Vec<Effect>) -> ActiveModifier {
    ActiveModifier { target: ModifierTarget::ArmorClass, change: ModifierChange::Add(-2), remaining: Duration::UntilSave { ability, dc, concentration: false }, source: Some("fighter".into()), bearer: Some("saver".into()), source_ability: source_ability.map(Into::into), ends_on_damage: false, on_end, started_round: 1, while_condition: None }
}

fn repeat(state: &mut EncounterState) -> Vec<EngineEvent> {
    let mut events = vec![];
    let ended = process_repeat_saves(state, "saver", &mut events).unwrap();
    fire_ended(state, ended, &mut events).unwrap();
    events
}

fn held_conditions(state: &EncounterState) -> Vec<Condition> {
    state.combatants[0].conditions.iter().map(|c| c.condition).collect()
}

fn after_d20s(seed: u64, count: usize) -> RngState {
    let mut probe = Stream::from_seed(seed);
    for _ in 0..count {
        probe.roll_die(20);
    }
    probe.state()
}

/// Casts an SRD spell at "other" until its save fails (or, with `landed` false, passes) under repeat saves at end of turn.
fn srd_cast_landing(spell: &str, level: u8, landed: impl Fn(&EncounterState) -> bool) -> EncounterState {
    for seed in 0..200u64 {
        let mut state = test_encounter(
            vec![slotted_caster(spell, Some(level)), test_stat_block("other", "Other", 400, 12)],
            vec![test_combatant("mage", "mage", 30, "enemy"), test_combatant("other", "other", 400, "ally")],
        );
        state.settings.repeat_saves = true;
        state.settings.end_of_turn_repeat_saves = true;
        state.rng = Stream::from_seed(seed).state();
        act(&mut state, "mage", spell, &["other"]).unwrap();
        if landed(&state) {
            return state;
        }
    }
    panic!("{spell} never landed in 200 seeds");
}

fn other_repeats(state: &mut EncounterState) -> Vec<EngineEvent> {
    let mut events = vec![];
    let ended = process_repeat_saves(state, "other", &mut events).unwrap();
    fire_ended(state, ended, &mut events).unwrap();
    events
}

fn other_holds(state: &EncounterState, condition: Condition) -> bool {
    state.combatants[1].conditions.iter().any(|c| c.condition == condition)
}

/// Makes every stored repeat-save DC 1, so the next end-of-turn save passes.
fn make_saves_pass(state: &mut EncounterState) {
    for c in &mut state.combatants[1].conditions {
        if let Duration::UntilSave { dc, .. } = &mut c.duration {
            *dc = Some(1);
        }
    }
    for m in &mut state.active_modifiers {
        if let Duration::UntilSave { dc, .. } = &mut m.remaining {
            *dc = Some(1);
        }
    }
}

fn downed_pc(modifier: Option<ActiveModifier>) -> (EngineEvent, RngState) {
    let mut state = brute_vs_pc(20, smash(30, "1d6", 0), |pc| {
        pc.hp = 0;
        pc.end_state = EndState::Unconscious;
    });
    state.active_modifiers.extend(modifier);
    let mut events = vec![];
    roll_death_saves(&mut state, "pc", &mut events).unwrap();
    (events.into_iter().find(|e| e.kind == "death_save").unwrap(), state.rng)
}

fn bane_state(slot: u8, passer: Option<&str>) -> EncounterState {
    let mut blocks = vec![sure_caster("mage", "bane")];
    blocks[0].actions[0].effects = vec![Effect::Cast(cast("bane", Some(slot)))];
    let mut combatants = vec![test_combatant("mage", "mage", 30, "ally")];
    for id in ["a", "b", "c", "d"] {
        let mut block = test_stat_block(id, id, 40, 12);
        if passer == Some(id) {
            block.saving_throws.insert(Ability::Cha, 100);
        }
        blocks.push(block);
        combatants.push(test_combatant(id, id, 40, "enemy"));
    }
    test_encounter(blocks, combatants)
}

fn dice_bearers(state: &EncounterState, ability: &str) -> Vec<String> {
    let mut ids: Vec<String> = state.active_modifiers.iter().filter(|m| m.source_ability.as_deref() == Some(ability)).filter_map(|m| m.bearer().map(str::to_string)).collect();
    ids.sort();
    ids.dedup();
    ids
}

fn bless_state(slot: u8, usage: Option<crate::effect::Usage>) -> EncounterState {
    let mut blocks = vec![sure_caster("mage", "bless")];
    blocks[0].actions[0].effects = vec![Effect::Cast(cast("bless", Some(slot)))];
    blocks[0].actions[0].usage = usage;
    let mut combatants = vec![test_combatant("mage", "mage", 30, "ally")];
    for id in ["a", "b", "c", "d", "e"] {
        blocks.push(test_stat_block(id, id, 40, 12));
        combatants.push(test_combatant(id, id, 40, "ally"));
    }
    test_encounter(blocks, combatants)
}

fn fly_state(slot: u8) -> EncounterState {
    let mut blocks = vec![sure_caster("mage", "fly")];
    blocks[0].actions[0].effects = vec![Effect::Cast(cast("fly", Some(slot)))];
    let mut combatants = vec![test_combatant("mage", "mage", 30, "ally")];
    for id in ["a", "b", "c"] {
        blocks.push(test_stat_block(id, id, 40, 12));
        combatants.push(test_combatant(id, id, 40, "ally"));
    }
    test_encounter(blocks, combatants)
}

fn long_state(long_durations: bool) -> EncounterState {
    let mut state = test_encounter(
        vec![test_stat_block("fighter", "Fighter", 20, 16), test_stat_block("goblin", "Goblin", 7, 15)],
        vec![test_combatant("fighter", "fighter", 20, "ally"), test_combatant("goblin", "goblin", 7, "enemy")],
    );
    state.settings.long_durations = long_durations;
    state
}

fn long_condition(state: &mut EncounterState, duration: Duration) {
    state.combatants[1].conditions.push(ConditionInstance { condition: Condition::Blinded, duration, source: None, ends_on_damage: false, started_round: state.round, source_ability: None, zone: None, escape: None });
}

fn long_modifier(state: &mut EncounterState, duration: Duration) {
    state.active_modifiers.push(ActiveModifier { target: ModifierTarget::ArmorClass, change: ModifierChange::Add(1), remaining: duration, source: Some("fighter".into()), bearer: Some("goblin".into()), source_ability: None, ends_on_damage: false, on_end: vec![], started_round: state.round, while_condition: None });
}

fn round_state(round_durations: bool) -> EncounterState {
    let mut state = test_encounter(
        vec![test_stat_block("fighter", "Fighter", 20, 16), test_stat_block("goblin", "Goblin", 7, 15), test_stat_block("ogre", "Ogre", 59, 11)],
        vec![test_combatant("fighter", "fighter", 20, "ally"), test_combatant("goblin", "goblin", 7, "enemy"), test_combatant("ogre", "ogre", 59, "enemy")],
    );
    state.settings.round_durations = round_durations;
    state
}

fn rounds_modifier(state: &mut EncounterState, rounds: u32, source: Option<&str>) {
    state.active_modifiers.push(ActiveModifier { target: ModifierTarget::ArmorClass, change: ModifierChange::Add(5), remaining: Duration::Rounds(rounds), source: source.map(Into::into), bearer: Some("ogre".into()), source_ability: Some("shield".into()), ends_on_damage: false, on_end: vec![], started_round: state.round, while_condition: None });
}

fn rounds_condition(state: &mut EncounterState, rounds: u32, source: Option<&str>) {
    state.combatants[1].conditions.push(ConditionInstance { condition: Condition::Blinded, duration: Duration::Rounds(rounds), source: source.map(Into::into), ends_on_damage: false, started_round: state.round, source_ability: None, zone: None, escape: None });
}

fn turn_ender() -> EncounterState {
    let mut state = repeater(true);
    state.settings.end_of_turn_repeat_saves = true;
    state
}

fn timed(condition: Condition, duration: Duration) -> ConditionInstance {
    ConditionInstance { duration, ..sourced(condition, Some("fighter")) }
}

fn lands(condition: &str) -> Vec<Effect> {
    vec![fx(serde_json::json!({"condition": {"condition": condition, "duration": "permanent"}}))]
}
