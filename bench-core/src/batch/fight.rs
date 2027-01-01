//! The fight loop: plays fights of a batch, one seeded fight at a time, and hands back `FightResult`s.

use std::collections::BTreeMap;

use super::assumptions::prepare;
use super::log::Log;
use super::{BatchError, BatchSpec, FightResult, Outcome, MONSTER_SIDE};
use crate::baseline;
use crate::encounter::{self, BatchMode, EncounterSettings, EncounterState, EndState, Entrant, RangeBand, StartSpec, SummonLink, PARTY_SIDE};
use crate::engine::{self, EngineEvent, StepRequest};
use crate::effect::Behavior;
use crate::pre_cast;
use crate::rng::derive_fight_seed;
use crate::tactics::{self, PolicyConstants, Section};

/// Play every fight without building a report or logs.
pub fn run_fights(spec: &BatchSpec) -> Result<Vec<FightResult>, BatchError> {
    let (constants, _) = prepare(spec)?;
    play(spec, &templates(spec, &spec.levels, &constants)?, &constants, 1)
}

/// One party level's fights, played a range at a time. Each fight keeps the index it has in a run of
/// `spec.fights`, so ranges of one run give the results of the whole run.
pub struct FightChunks<'a> {
    spec: &'a BatchSpec,
    level: u8,
    templates: Templates,
    constants: PolicyConstants,
}

impl<'a> FightChunks<'a> {
    pub fn new(spec: &'a BatchSpec) -> Result<Self, BatchError> {
        let (constants, _) = prepare(spec)?;
        let level = *spec.levels.first().ok_or_else(|| BatchError::Invalid("a chunked run needs a party level".into()))?;
        Ok(Self { spec, level, templates: templates(spec, &[level], &constants)?, constants })
    }

    pub fn run(&self, fights: std::ops::Range<u32>) -> Result<Vec<FightResult>, BatchError> {
        fights.map(|i| fight(self.spec, &self.templates, &self.constants, self.level, fight_index(self.level, i, self.spec.fights), false)).collect()
    }
}

pub(super) fn play(spec: &BatchSpec, templates: &Templates, constants: &PolicyConstants, threads: usize) -> Result<Vec<FightResult>, BatchError> {
    let jobs: Vec<(u8, u64)> = spec
        .levels
        .iter()
        .flat_map(|&level| (0..spec.fights).map(move |i| (level, fight_index(level, i, spec.fights))))
        .collect();
    baseline::run_parallel(&jobs, threads, |_| "", |&(level, index)| fight(spec, templates, constants, level, index, false), &|_, _, _| {})
}

/// Replay one fight by its global index, with its full log.
pub fn replay_fight(spec: &BatchSpec, index: u64) -> Result<FightResult, BatchError> {
    let (constants, _) = prepare(spec)?;
    let level = level_of(index, spec.fights);
    if !spec.party.contains_key(&level) || index >= 20 * u64::from(spec.fights) {
        return Err(BatchError::NotFound(format!("fight {index} is outside levels 1-20 at {} fights per level", spec.fights)));
    }
    fight(spec, &templates(spec, &[level], &constants)?, &constants, level, index, true)
}

pub fn fight_index(level: u8, i: u32, fights: u32) -> u64 {
    u64::from(level - 1) * u64::from(fights) + u64::from(i)
}

pub fn level_of(index: u64, fights: u32) -> u8 {
    (index / u64::from(fights.max(1)) + 1).min(255) as u8
}

/// The fight's encounter at a party level; the id and seed are filled in per fight.
pub(super) fn start_spec(spec: &BatchSpec, constants: &PolicyConstants, level: u8) -> StartSpec {
    let mut entrants: Vec<Entrant> = (0..spec.monster_copies)
        .map(|_| Entrant { stat_block: spec.monster.clone(), side: MONSTER_SIDE.into(), band: RangeBand::Near })
        .collect();
    for pc in &spec.party[&level] {
        entrants.push(Entrant { stat_block: pc.clone(), side: PARTY_SIDE.into(), band: RangeBand::Near });
    }
    StartSpec {
        id: String::new(),
        origin_directory: String::new(),
        entrants,
        seed: 0,
        surprised: vec![],
        individual_initiative: true,
        settings: EncounterSettings { lighting: spec.lighting, ..EncounterSettings::current() },
        homebrew_spells: spec.homebrew_spells.clone(),
        pre_casts: vec![],
        batch: Some(BatchMode { decider: Box::new(constants.clone()) }),
    }
}

pub(super) type Templates = BTreeMap<u8, encounter::Template>;

/// One encounter per party level, built once for every fight of that level.
pub(super) fn templates(spec: &BatchSpec, levels: &[u8], constants: &PolicyConstants) -> Result<Templates, BatchError> {
    levels
        .iter()
        .map(|&level| {
            let template = encounter::prepare(&start_spec(spec, constants, level))
            .map_err(|e| BatchError::Invalid(e.to_string()))?;
            Ok((level, template))
        })
        .collect()
}

pub(super) fn fight(spec: &BatchSpec, templates: &Templates, constants: &PolicyConstants, level: u8, index: u64, with_log: bool) -> Result<FightResult, BatchError> {
    let seed = derive_fight_seed(spec.master_seed, index);
    let id = format!("{}-level-{level}-fight-{index}", spec.monster.id);
    let mut state = templates[&level].start(id, seed).map_err(|e| BatchError::Invalid(e.to_string()))?;
    let mut log = Log::new(with_log);
    log.header(spec, constants, level, index, seed);
    let mut monster_damage = 0;
    if let Some(p) = &spec.pre_cast {
        let invalid = |e: engine::EngineError| BatchError::Invalid(e.to_string());
        let caster = state
            .combatants
            .iter()
            .find(|c| c.side_id == PARTY_SIDE && c.stat_block_id == p.caster_block)
            .map(|c| c.id.clone())
            .ok_or_else(|| BatchError::Invalid(format!("the pre-cast of {} has no caster `{}` in the party", p.spell_id, p.caster_block)))?;
        log.line_with(|| format!("PRE-CAST {caster}: {}", p.spell_id));
        let before = engine::initiative_dispositions(&state, &[]);
        let mut events = pre_cast::cast(&mut state, &caster, &p.spell_id, p.slot_level, constants).map_err(invalid)?;
        events.extend(engine::reroll_initiative(&mut state, &before, &[]).map_err(invalid)?);
        log.events(&state, &events, &mut monster_damage);
        // Everyone is at full health, so a heal's rolled total restored nothing.
        if let Some(tally) = log.casts.get_mut(&p.spell_id) {
            tally.healing = 0;
        }
    }
    log.line_with(|| format!("INITIATIVE {}", state.initiative_order.join(", ")));
    if spec.pre_cast.is_some() {
        let events = engine::open_first_turn(&mut state).map_err(|e| BatchError::Invalid(e.to_string()))?;
        log.events(&state, &events, &mut monster_damage);
    }
    let mut printed_round = 0;
    let outcome = loop {
        if let Some(outcome) = decided(&state) {
            break outcome;
        }
        if state.round > spec.max_rounds {
            break Outcome::Stalemate;
        }
        if state.round != printed_round {
            printed_round = state.round;
            log.line_with(|| format!("ROUND {}", state.round));
        }
        let actor = state.active_turn.clone().ok_or_else(|| BatchError::Invalid("fight has no active turn".into()))?;
        take_turn(&mut state, &actor, constants, &mut log, &mut monster_damage);
        end_turn(&mut state, constants, &mut log, &mut monster_damage)?;
    };
    let rounds = state.round.min(spec.max_rounds).max(1);
    let pc_deaths = state
        .combatants
        .iter()
        .filter(|c| c.side_id == PARTY_SIDE)
        .filter(|c| c.end_state == EndState::Dead || (outcome == Outcome::MonsterWin && c.end_state == EndState::Unconscious))
        .count() as u32;
    log.result(outcome, rounds, monster_damage, pc_deaths, spec);
    let plan_failures = std::mem::take(&mut log.failures);
    let party_casts = std::mem::take(&mut log.casts);
    Ok(FightResult { level, index, seed, outcome, rounds, monster_damage, pc_deaths, log: log.finish(), plan_failures, party_casts })
}

pub(super) fn decided(state: &EncounterState) -> Option<Outcome> {
    let standing = |side_is_party: bool| {
        state
            .combatants
            .iter()
            .filter(|c| (c.side_id == PARTY_SIDE) == side_is_party)
            .any(|c| c.end_state == EndState::Active && c.summon.is_none())
    };
    match (standing(true), standing(false)) {
        (true, false) => Some(Outcome::PartyWin),
        (false, _) => Some(Outcome::MonsterWin),
        _ => None,
    }
}

/// Start of the caster's turn, before its action: each movable zone it holds re-runs the cast's area pick (ADR 0025).
pub(super) fn move_zones(state: &mut EncounterState, actor: &str, constants: &PolicyConstants, log: &mut Log, damage: &mut i32) {
    for zone_id in engine::movable_zones(state, actor) {
        let Some(picked) = tactics::zone_repick(state, &zone_id, constants) else { continue };
        if let Ok(events) = engine::repick_zone(state, &zone_id, &picked, None) {
            log.events(state, &events, damage);
        }
    }
}

fn acting_side(state: &EncounterState, actor: &str) -> Option<String> {
    state.combatants.iter().find(|c| c.id == actor).map(|c| state.acting_side(c).to_string())
}

/// A summon that waits on its summoner's command and has not had it (ADR 0026): its only legal action is Dodge.
pub(super) fn uncommanded_summon(state: &EncounterState, actor: &str) -> bool {
    state.combatants.iter().find(|c| c.id == actor).and_then(|c| c.summon.as_ref()).is_some_and(SummonLink::is_uncommanded)
}

/// Play out a rolled behavior that leaves the creature no choice of its own turn. False when
/// the turn is its to plan.
fn follow_behavior(state: &mut EncounterState, actor: &str, constants: &PolicyConstants, log: &mut Log, damage: &mut i32) -> bool {
    let Some(behavior) = engine::turn_behavior(state, actor).and_then(|t| t.row).map(|r| r.behavior) else { return false };
    let result = match behavior {
        Behavior::Normal => return false,
        Behavior::Nothing => Ok(vec![]),
        Behavior::MoveAway if engine::must_leave(state, actor) => engine::step_events(
            state,
            StepRequest::Move { actor_id: actor.into(), target_id: None, band: RangeBand::Near, feet: u32::MAX, opportunity: vec![], declined: vec![] },
        ),
        Behavior::MoveAway => Ok(vec![]),
        Behavior::AttackRandom => match tactics::choose_behavior_attack(state, actor, constants) {
            Some(plan) => {
                log.line_with(|| format!("  {}", plan.log_line()));
                execute(state, &plan).map_err(|failure| failure.error)
            }
            None => Ok(vec![]),
        },
    };
    match result {
        Ok(events) => log.events(state, &events, damage),
        Err(e) => log.line_with(|| format!("  behavior failed ({e})")),
    }
    true
}

pub(super) fn take_turn(state: &mut EncounterState, actor: &str, constants: &PolicyConstants, log: &mut Log, damage: &mut i32) {
    let left = engine::step_out_of_walls(state, actor);
    log.events(state, &left, damage);
    if follow_behavior(state, actor, constants, log, damage) {
        return;
    }
    // A controlled creature's zones stay its own side's.
    if state.control_of(actor).is_none() {
        move_zones(state, actor, constants, log, damage);
    }
    let side = acting_side(state, actor);
    let order = if tactics::bonus_marks_first(state, actor, constants) { [Section::Bonus, Section::Action, Section::Extra] } else { [Section::Action, Section::Bonus, Section::Extra] };
    for section in order {
        // A control that ends mid-turn turns the creature back, and the rest of its turn is dropped.
        if decided(state).is_some() || acting_side(state, actor) != side {
            return;
        }
        let during = match section {
            Section::Action => "action",
            Section::Bonus => "bonus action",
            _ => "extra action",
        };
        let first_failure = log.failures.len();
        let mut ran = false;
        let mut attempts = 0;
        loop {
            attempts += 1;
            let plan = tactics::choose(state, actor, section, constants);
            if section == Section::Action && attempts == 1 {
                if let Some(escape) = tactics::choose_escape(state, actor, plan.as_ref(), constants) {
                    log.line_with(|| format!("  {}", escape.log_line()));
                    match engine::step_events(state, StepRequest::Escape { actor_id: actor.into(), target: Some(escape.target.clone()) }) {
                        Ok(events) => {
                            log.events(state, &events, damage);
                            ran = true;
                        }
                        Err(e) => log.line_with(|| format!("  escape failed ({e}); no action taken")),
                    }
                    break;
                }
            }
            match plan {
                Some(plan) => {
                    log.line_with(|| format!("  {}", plan.log_line()));
                    match execute(state, &plan) {
                        Ok(events) => {
                            log.plan_ids = Some((plan.actor_id.clone(), plan.targets.len().max(1) as u32));
                            log.events(state, &events, damage);
                            log.plan_ids = None;
                            ran = true;
                            break;
                        }
                        Err(failure) if attempts < 2 => {
                            log.events(state, &failure.spent, damage);
                            log.plan_failed(state, &plan, &failure, during);
                            log.line_with(|| format!("  plan failed ({}); recomputing from the updated state", failure.error));
                        }
                        Err(failure) => {
                            log.events(state, &failure.spent, damage);
                            log.plan_failed(state, &plan, &failure, during);
                            log.line_with(|| format!("  plan failed again ({}); no action taken", failure.error));
                            break;
                        }
                    }
                }
                None if section == Section::Action && uncommanded_summon(state, actor) => {
                    log.line("  Dodges: not commanded this round (a summon bound to the bonus action command)".to_string());
                    let request = StepRequest::Action { actor_id: actor.into(), action_id: "dodge".into(), target_ids: vec![], slot_level: None, extra: false, choice: None };
                    match engine::step_events(state, request) {
                        Ok(events) => log.events(state, &events, damage),
                        Err(e) => log.line_with(|| format!("  dodge failed ({e}); no action taken")),
                    }
                    break;
                }
                None if section == Section::Action => {
                    let fallback = tactics::fallback(state, actor, constants);
                    log.line_with(|| format!("  {}", fallback.log_line()));
                    for m in &fallback.movement {
                        let request = StepRequest::Move { actor_id: actor.into(), target_id: Some(m.target_id.clone()), band: m.band, feet: m.feet, opportunity: vec![], declined: vec![] };
                        if let Ok(events) = engine::step_events(state, request) {
                            log.events(state, &events, damage);
                        }
                    }
                    break;
                }
                None => break,
            }
        }
        if !ran {
            log.failures[first_failure..].iter_mut().for_each(|f| f.lost = true);
        }
    }
}

/// A plan the engine refused: the error, the events of a Disengage the plan already spent so the
/// log shows them, and the reaction the error came from when a reaction's ability raised it.
#[derive(Debug)]
pub(super) struct PlanError {
    pub(super) spent: Vec<EngineEvent>,
    pub(super) error: engine::EngineError,
    pub(super) fault: Option<engine::ReactionFault>,
}

/// Run a plan.
pub(super) fn execute(state: &mut EncounterState, plan: &tactics::Plan) -> Result<Vec<EngineEvent>, PlanError> {
    state.reactions.fault = None;
    let mut spent = Vec::new();
    if let Some(by) = &plan.disengage {
        let actor_id = plan.actor_id.clone();
        let request = match by {
            tactics::DisengageBy::Bonus(id) => StepRequest::Action { actor_id, action_id: id.clone(), target_ids: vec![], slot_level: None, extra: false, choice: None },
            tactics::DisengageBy::Extra => StepRequest::Disengage { actor_id, extra: true },
        };
        spent = engine::step_events(state, request).map_err(|error| PlanError { spent: vec![], error, fault: state.reactions.fault.take() })?;
    }
    let mut events = spent.clone();
    if let Err(error) = execute_steps(state, plan, &mut events) {
        return Err(PlanError { spent, error, fault: state.reactions.fault.take() });
    }
    Ok(events)
}

pub(super) fn execute_steps(state: &mut EncounterState, plan: &tactics::Plan, events: &mut Vec<EngineEvent>) -> Result<(), engine::EngineError> {
    let side = acting_side(state, &plan.actor_id);
    for m in &plan.movement {
        let left = m.feet;
        events.extend(engine::step_events(
            state,
            StepRequest::Move { actor_id: plan.actor_id.clone(), target_id: Some(m.target_id.clone()), band: m.band, feet: left, opportunity: vec![], declined: vec![] },
        )?);
    }
    if plan.kind == tactics::PlanKind::ZoneMove {
        let rosters: Vec<engine::ZoneRoster> = plan.zone_moves.iter().map(|(zone_id, members)| engine::ZoneRoster { zone_id: zone_id.clone(), members: members.clone(), ram: None }).collect();
        events.extend(engine::move_granted(state, &rosters)?);
        return Ok(());
    }
    if acting_side(state, &plan.actor_id) != side {
        return Ok(());
    }
    state.player_dice.picks = plan.picks.iter().cloned().collect();
    let result = match plan.section {
        Section::Legendary => engine::use_legendary_action(state, &plan.actor_id, &plan.action_id, &plan.targets),
        _ => engine::step_events(
            state,
            StepRequest::Action {
                actor_id: plan.actor_id.clone(),
                action_id: plan.action_id.clone(),
                target_ids: plan.targets.clone(),
                slot_level: None,
                extra: plan.section == Section::Extra,
                choice: plan.choice.clone(),
            },
        ),
    };
    state.player_dice.picks.clear();
    events.extend(result?);
    Ok(())
}

/// Finish the active turn, open the legendary window, then start the next
/// turn, so legendary actions resolve before start-of-turn resets and rolls.
pub(super) fn end_turn(state: &mut EncounterState, constants: &PolicyConstants, log: &mut Log, damage: &mut i32) -> Result<(), BatchError> {
    let invalid = |e: engine::EngineError| BatchError::Invalid(e.to_string());
    let events = engine::finish_turn(state).map_err(invalid)?;
    log.events(state, &events, damage);
    if decided(state).is_none() {
        legendary_window(state, constants, log, damage);
    }
    let events = engine::start_next_turn(state).map_err(invalid)?;
    log.events(state, &events, damage);
    Ok(())
}

/// Each creature that may take a legendary action spends one use when a plan
/// scores. Unused uses lapse when its own turn starts.
pub(super) fn legendary_window(state: &mut EncounterState, constants: &PolicyConstants, log: &mut Log, damage: &mut i32) {
    let holders: Vec<String> = engine::legendary_holders(state).into_iter().map(|h| h.id).collect();
    for id in holders {
        if decided(state).is_some() || engine::legendary_uses_left(state, &id).is_err() {
            continue;
        }
        if let Some(plan) = tactics::choose(state, &id, Section::Legendary, constants) {
            log.line_with(|| format!("  {}", plan.log_line()));
            match execute(state, &plan) {
                Ok(events) => log.events(state, &events, damage),
                Err(failure) => {
                    log.plan_failed(state, &plan, &failure, "legendary action");
                    if let Some(f) = log.failures.last_mut() {
                        f.lost = true;
                    }
                    log.line_with(|| format!("  legendary action failed ({})", failure.error));
                }
            }
        }
    }
}

#[cfg(test)]
mod charm_tests {
    use super::*;
    use crate::rules_vintage::RulesVintage;
    use crate::stat_block::{AbilityEntry, Condition};
    use crate::testing::{test_combatant, test_encounter, test_stat_block};
    use serde_json::json;

    /// An ogre and a fighter in melee, each with a bite, Charmed by the other where `charmed` says.
    fn rounds_to_end(charmed: [bool; 2]) -> u32 {
        let bite: AbilityEntry = serde_json::from_value(json!({"id": "bite", "name": "Bite", "effects": [
            {"attack": {"modifier": 20, "reach": 5, "target_count": 1, "damage": [{"dice": "1d4", "modifier": 8, "type": "piercing"}]}}
        ]}))
        .unwrap();
        let ids = ["fighter", "ogre"];
        let blocks = ids
            .map(|id| {
                let mut block = test_stat_block(id, id, 30, 10);
                block.actions = vec![bite.clone()];
                block
            })
            .to_vec();
        let mut state = test_encounter(blocks, vec![test_combatant("fighter", "fighter", 30, PARTY_SIDE), test_combatant("ogre", "ogre", 30, "monsters")]);
        state.settings.rules_vintage = RulesVintage::CURRENT;
        for i in 0..2 {
            state.combatants[i].engagement = vec![ids[1 - i].to_string()];
            if charmed[i] {
                state.combatants[i].conditions.push(serde_json::from_value(json!({"condition": Condition::Charmed, "source": ids[1 - i], "started_round": 1,
                    "duration": {"until_save": {"ability": "wis", "dc": 10}}})).unwrap());
            }
        }
        let constants = PolicyConstants::default();
        let (mut log, mut damage) = (Log::new(false), 0);
        while decided(&state).is_none() {
            assert!(state.round <= crate::batch::DEFAULT_MAX_ROUNDS, "the fight reached the round cap");
            let actor = state.active_turn.clone().unwrap();
            take_turn(&mut state, &actor, &constants, &mut log, &mut damage);
            end_turn(&mut state, &constants, &mut log, &mut damage).unwrap();
        }
        state.round
    }

    #[test]
    fn a_lone_charmed_monster_and_two_creatures_charming_each_other_both_end_before_the_cap() {
        assert!(rounds_to_end([false, true]) > 0);
        assert!(rounds_to_end([true, true]) > 0);
    }
}
