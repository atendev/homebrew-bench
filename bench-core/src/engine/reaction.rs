use super::*;
use crate::rules_vintage::RulesVintage;

/// Hold a leveled cast by `caster` for each enemy's spell-cast window, in initiative order
/// (ADR 0019), and say whether a counter cancelled it. A taken counter that fails its save
/// leaves the cast live and the later reactors are still asked. A window that waits ends the
/// run, which the caller discards.
pub(super) fn spell_cast_countered(
    state: &mut EncounterState,
    stream: &mut Stream,
    caster: usize,
    spell_id: &str,
    level: u8,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<bool, EngineError> {
    let caster_id = state.combatants[caster].id.clone();
    let origin = state.reactions.origin.clone();
    for window in spell_cast_windows(state, caster, spell_id, level, target_ids, origin) {
        let reactor_id = window.reactor_id.clone();
        let id = match ask(state, window.clone(), events) {
            Some(ReactionAnswer::Take(id)) => id,
            Some(ReactionAnswer::Pass) => continue,
            None => return Ok(true),
        };
        let cast = HeldCast { spell_id: spell_id.into(), level, target_ids: target_ids.to_vec(), origin: state.reactions.origin.clone() };
        let name = take_reaction(state, stream, &window, &id, &caster_id, "cast", Some(cast), events)?;
        if !state.player_dice.missing.is_empty() {
            // The counter's save waits on a player's die: hold the cast like a waiting window.
            return Ok(true);
        }
        let countered = std::mem::take(&mut state.reactions.countered);
        push_agent_clauses(state, &reactor_id, &id, &name, &caster_id, events)?;
        if countered {
            return Ok(true);
        }
    }
    Ok(false)
}

/// A landed attack opens a hit window for its target (ADR 0019). A reaction taken may change the
/// target's AC, so the hit is rolled against it again.
pub(super) fn reconsider_hit(state: &mut EncounterState, stream: &mut Stream, ctx: &HitCtx, hit: &mut bool, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    if state.settings.rules_vintage < RulesVintage::ReactionWindows {
        return Ok(());
    }
    let (actor, target) = (ctx.actor, ctx.target);
    let (actor_id, target_id) = (actor.id.as_str(), target.id.as_str());
    let trigger = WindowTrigger::Hit { attacker_id: actor_id.into(), total: ctx.total, ac: ctx.ac, critical: ctx.critical };
    let Some(window) = hit_window(state, ctx.target_index, ctx.attack, trigger) else { return Ok(()) };
    let Some(ReactionAnswer::Take(id)) = ask(state, window.clone(), events) else { return Ok(()) };
    let name = take_reaction(state, stream, &window, &id, actor_id, "hit", None, events)?;
    let ac = ctx.base_ac + ac_modifier(state, &state.combatants[ctx.target_index]);
    let natural_20 = ctx.natural == 20;
    *hit = natural_20 || (ctx.natural != 1 && ctx.total >= ac);
    events.push(EngineEvent {
        kind: "attack_rechecked".into(),
        message: format!("{} attacks {}: {} vs AC {} ({}) after {name}", actor.name, target.name, ctx.total, ac, if *hit { "hit" } else { "miss" }),
        actor_id: Some(actor_id.into()),
        target_id: Some(target_id.into()),
        roll: None,
        total: Some(ctx.total),
        damage: None,
        player_dice: false,
        ..Default::default()
    });
    push_agent_clauses(state, target_id, &id, &name, actor_id, events)
}

/// The `counter_spell` effect: each target's save, and a failed one marks the held cast countered.
pub(super) fn resolve_counter_spell(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    counter: crate::effect::CounterSpell,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    for target_id in target_ids {
        let stakes = |state: &EncounterState| SaveStakes::Counter(state.reactions.casting.clone());
        if !save_succeeds(state, stream, actor_id, target_id, Ability::Con, counter.dc, &[], stakes, None, events)? {
            let spell = state.reactions.casting.as_ref().map_or_else(|| "the spell".into(), |cast| cast.spell_id.clone());
            events.push(event("spell_countered", format!("{target_id}'s {spell} is countered by {actor_id} (slot not expended)"), actor_id, target_id));
            state.reactions.countered = true;
        }
    }
    Ok(())
}

/// The reactor takes option `id` of `window` against `source_id`: logs it, runs the action on the
/// encounter stream, blames a failed action on the reactor, and resyncs `stream`. `what` names the
/// trigger ("cast" or "hit"). A `casting` spell is held in `state.reactions` while the action runs
/// and its `countered` flag is cleared first. Returns the option's name.
pub(super) fn take_reaction(
    state: &mut EncounterState,
    stream: &mut Stream,
    window: &ReactionWindow,
    id: &str,
    source_id: &str,
    what: &str,
    casting: Option<HeldCast>,
    events: &mut Vec<EngineEvent>,
) -> Result<String, EngineError> {
    let reactor_id = &window.reactor_id;
    let name = window.option(id).ok_or_else(|| EngineError::Invalid(format!("{reactor_id} has no reaction {id} for this {what}")))?.name.clone();
    events.push(event("reaction", format!("REACTION {reactor_id}: {name} ({what} by {source_id})"), reactor_id, source_id));
    state.rng = stream.state();
    let casts = casting.is_some();
    if casts {
        state.reactions.casting = casting;
        state.reactions.countered = false;
    }
    let resolved = resolve_action(state, reactor_id, id, &[source_id.to_string()], None, false, None);
    if casts {
        state.reactions.casting = None;
    }
    events.extend(blame_reaction(state, reactor_id, id, resolved)?);
    *stream = Stream::from_state(state.rng.clone());
    Ok(name)
}

pub(super) fn push_agent_clauses(state: &EncounterState, reactor_id: &str, id: &str, name: &str, source_id: &str, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    let clauses = stat_block(state, &state.combatants[index_of(state, reactor_id)?])?.reactions.iter().find(|a| a.id == id).map(|a| a.agent_clauses.clone()).unwrap_or_default();
    for clause in clauses {
        events.push(event("agent_clause", format!("{reactor_id} {name}, agent clause: {clause}"), reactor_id, source_id));
    }
    Ok(())
}

/// Whether a cast by `caster` meets a spell-cast trigger's `within_feet` for `reactor` (ADR 0017,
/// ADR 0019). Absent or longer than 5 feet reads as anywhere; 5 or less needs the two engaged.
pub(super) fn spell_cast_in_range(caster: &Combatant, reactor: &Combatant, within_feet: Option<u32>) -> bool {
    within_feet.map_or(true, |n| n > 5 || within_5_feet(caster, reactor))
}

/// Whether a reaction makes a melee attack on a caster the reactor is not engaged with (ADR 0017,
/// ADR 0019). A melee attack is an `attack` effect with no range, among the entry's top-level
/// effects or those of a spell its `cast` binds. Any reach counts as engagement only, and a mixed
/// option is refused whole. Thrown attacks and `move_then_attack` are never refused, and riders
/// nested under `on_hit` are not read.
pub(super) fn reaction_melee_cannot_reach(state: &EncounterState, caster: &Combatant, reactor: &Combatant, block: &StatBlock, entry: &crate::stat_block::AbilityEntry) -> bool {
    let melee = |e: &Effect| matches!(e, Effect::Attack(a) if a.range.is_none());
    let makes_melee = || {
        entry.effects.iter().any(|e| match e {
            Effect::Cast(c) => book_of(state).ok().and_then(|book| bound_cast_effects(block, &book, c)).is_some_and(|(fx, _)| fx.iter().any(melee)),
            e => melee(e),
        })
    };
    !within_5_feet(caster, reactor) && makes_melee()
}

/// The windows a leveled cast opens: one per enemy of the caster that can react and has a
/// ready reaction with a spell-cast trigger whose `within_feet` the caster meets and whose melee
/// attack, if any, can reach the caster, in initiative order. Distance and engagement are read
/// once, when the cast is held, and so is what the reactor must see (ADR 0019).
pub(super) fn spell_cast_windows(state: &EncounterState, caster: usize, spell_id: &str, level: u8, target_ids: &[String], origin: Option<String>) -> Vec<ReactionWindow> {
    let caster = &state.combatants[caster];
    let mut windows: Vec<ReactionWindow> = state
        .combatants
        .iter()
        .filter(|r| r.side_id != state.acting_side(caster) && can_react(state, r).is_ok())
        .filter_map(|r| {
            let block = stat_block(state, r).ok()?;
            let options: Vec<ReactionOption> = block
                .reactions
                .iter()
                .filter(|a| match a.trigger {
                    Some(ReactionTrigger::SpellCast { caster: SpellCaster::Enemy, within_feet }) => spell_cast_in_range(caster, r, within_feet),
                    _ => false,
                })
                .filter(|a| !reaction_melee_cannot_reach(state, caster, r, block, a))
                .filter(|a| !sight::reaction_unseen(state, r, block, a, &caster.id))
                .filter(|a| ability_ready(state, &r.id, a))
                .filter(|a| {
                    index_of(state, &r.id).is_ok_and(|i| charm::refusal(state, i, &a.effects, None, std::slice::from_ref(&caster.id)).is_ok())
                })
                .map(|a| ReactionOption { id: a.id.clone(), name: a.name.clone() })
                .collect();
            (!options.is_empty()).then(|| ReactionWindow {
                reactor_id: r.id.clone(),
                trigger: WindowTrigger::SpellCast { caster_id: caster.id.clone(), spell_id: spell_id.to_string(), level, target_ids: target_ids.to_vec(), origin: origin.clone() },
                options,
            })
        })
        .collect();
    windows.sort_by_key(|w| state.initiative_rank(&w.reactor_id));
    windows
}

/// Name the reaction behind a failed resolution on `state.reactions.fault`; the innermost one wins.
pub(super) fn blame_reaction<T>(state: &mut EncounterState, reactor_id: &str, ability_id: &str, result: Result<T, EngineError>) -> Result<T, EngineError> {
    if result.is_err() && state.reactions.fault.is_none() {
        state.reactions.fault = Some(crate::engine::ReactionFault { reactor_id: reactor_id.into(), ability_id: ability_id.into() });
    }
    result
}

/// Why a creature may not make an Opportunity Attack against a mover.
pub(super) enum Ineligible {
    Rule(String),
    /// The rule needs a creature the reactor can see; the engine reads sight
    /// through ADR 0017's one rule, which assumes line of sight otherwise.
    Unseen(String),
}

impl Ineligible {
    pub(super) fn reason(&self) -> String {
        match self {
            Ineligible::Rule(why) => why.clone(),
            Ineligible::Unseen(why) => format!("{why} (assumption)"),
        }
    }
}

/// The one eligibility rule behind both the `opportunity_attack` notice and
/// the resolver, so the notice never names a reactor the resolver would refuse.
/// A mover that took Disengage this turn, or has a no-provoke trait (Flyby,
/// Agile), provokes nothing. Flyby is not limited to flying out of reach.
pub(super) fn opportunity_eligibility(state: &EncounterState, reactor: usize, mover: usize) -> Result<(), Ineligible> {
    let r = &state.combatants[reactor];
    let m = &state.combatants[mover];
    // Control turns a creature on its own side, so neither end of one is refused for its side.
    if r.side_id == m.side_id && state.control_of(&r.id).is_none() && state.control_of(&m.id).is_none() {
        return Err(Ineligible::Rule(format!("{} is on {}'s side", r.id, m.id)));
    }
    can_react(state, r).map_err(Ineligible::Rule)?;
    if charm::bars(state, &r.id, &m.id) {
        return Err(Ineligible::Rule(format!("{} is Charmed by {}", r.id, m.id)));
    }
    if m.action_economy.disengaged {
        return Err(Ineligible::Rule(format!("{} has disengaged", m.id)));
    }
    if let Some(block) = state.stat_blocks.iter().find(|s| s.id == m.stat_block_id) {
        if let Some(t) = block.stat_block.no_provoke_ability() {
            return Err(Ineligible::Rule(format!("{} does not provoke ({})", m.id, t.name)));
        }
    }
    match unseen_reason(state, r, m) {
        Some(why) => Err(Ineligible::Unseen(why)),
        None => Ok(()),
    }
}

/// The checks every reaction shares: the reactor can act, nothing forbids it
/// reactions, and its reaction is unspent.
pub(super) fn can_react(state: &EncounterState, r: &Combatant) -> Result<(), String> {
    if !can_act(r) {
        return Err(format!("{} cannot act", r.id));
    }
    if state.modifiers_on(&r.id).any(|x| x.target == ModifierTarget::Reactions) {
        return Err(format!("{} cannot take reactions", r.id));
    }
    if r.action_economy.reaction_used {
        return Err(format!("{} has already used its reaction", r.id));
    }
    Ok(())
}

/// The Opportunity Attack windows a move opens: one per reactor in `reactors`
/// that passes [`opportunity_eligibility`] and has a melee attack to make, in
/// initiative order. The default attack is offered first, then every other
/// ready single melee attack in stat-block order.
pub(super) fn opportunity_windows(state: &EncounterState, mover: usize, reactors: &[String]) -> Vec<ReactionWindow> {
    let mover_id = &state.combatants[mover].id;
    let mut windows: Vec<ReactionWindow> = reactors
        .iter()
        .filter_map(|reactor_id| {
            let r = index_of(state, reactor_id).ok()?;
            opportunity_eligibility(state, r, mover).ok()?;
            let block = stat_block(state, &state.combatants[r]).ok()?;
            let first = opportunity_attack_action(block, None).ok();
            let others = block.actions.iter().filter(|a| {
                is_melee_attack(a) && !matches!(&first, Some(f) if f.id == a.id) && ability_ready(state, reactor_id, a)
            });
            let options: Vec<ReactionOption> = first.iter().chain(others).map(|a| ReactionOption { id: a.id.clone(), name: a.name.clone() }).collect();
            (!options.is_empty()).then(|| ReactionWindow {
                reactor_id: reactor_id.clone(),
                trigger: WindowTrigger::Opportunity { mover_id: mover_id.clone() },
                options,
            })
        })
        .collect();
    windows.sort_by_key(|w| state.initiative_rank(&w.reactor_id));
    windows
}

/// The window a hit opens for the creature hit: its ready reactions whose hit
/// trigger matches the attack, if it can react at all. A critical hit opens it too.
pub(super) fn hit_window(state: &EncounterState, target: usize, attack: &crate::effect::Attack, trigger: WindowTrigger) -> Option<ReactionWindow> {
    let reactor = &state.combatants[target];
    can_react(state, reactor).ok()?;
    let WindowTrigger::Hit { attacker_id, .. } = &trigger else { return None };
    if *attacker_id == reactor.id {
        return None;
    }
    let block = stat_block(state, reactor).ok()?;
    let options: Vec<ReactionOption> = block
        .reactions
        .iter()
        .filter(|a| matches!(a.trigger, Some(ReactionTrigger::HitByAttackRoll { attack: filter }) if filter.matches(attack)))
        .filter(|a| !sight::reaction_unseen(state, reactor, block, a, attacker_id))
        .filter(|a| ability_ready(state, &reactor.id, a))
        .filter(|a| charm::refusal(state, target, &a.effects, None, std::slice::from_ref(attacker_id)).is_ok())
        .map(|a| ReactionOption { id: a.id.clone(), name: a.name.clone() })
        .collect();
    (!options.is_empty()).then(|| ReactionWindow { reactor_id: reactor.id.clone(), trigger, options })
}

/// Ask the encounter's decider about one window. `None` means the window waits
/// for an answer; the engine records it, and the caller throws the run away and
/// prompts. Once a prompt is owed, by an earlier window or a missing PC die,
/// every later window passes unasked. A decider's reason becomes a
/// `reaction_reason` event.
pub(super) fn ask(state: &mut EncounterState, window: ReactionWindow, events: &mut Vec<EngineEvent>) -> Option<ReactionAnswer> {
    ask_with(state, window, events, |decider, state, window| decider.decide(state, window))
}

/// [`ask`] for a resistance window, whose decider also reads what the failure would cost.
pub(super) fn ask_resistance(state: &mut EncounterState, window: ReactionWindow, stakes: &SaveStakes, events: &mut Vec<EngineEvent>) -> Option<ReactionAnswer> {
    ask_with(state, window, events, |decider, state, window| decider.decide_resistance(state, window, stakes))
}

fn ask_with(
    state: &mut EncounterState,
    window: ReactionWindow,
    events: &mut Vec<EngineEvent>,
    decide: impl FnOnce(&mut dyn crate::engine::ReactionDecider, &EncounterState, &ReactionWindow) -> crate::engine::Decision,
) -> Option<ReactionAnswer> {
    if state.reactions.waiting.is_some() {
        return None;
    }
    if !state.player_dice.missing.is_empty() {
        return Some(ReactionAnswer::Pass);
    }
    let mut decider = std::mem::take(&mut state.reactions.decider);
    let decision = decide(decider.as_mut(), state, &window);
    state.reactions.decider = decider;
    match decision {
        crate::engine::Decision::Answer { answer, reason } => {
            if let Some(reason) = reason {
                events.push(event("reaction_reason", reason, &window.reactor_id, &window.reactor_id));
            }
            Some(answer)
        }
        crate::engine::Decision::Wait => {
            state.reactions.waiting = Some(window);
            None
        }
    }
}

/// One melee attack: an action whose only effect is an Attack with no range.
pub(super) fn is_melee_attack(action: &crate::stat_block::AbilityEntry) -> bool {
    matches!(action.effects.as_slice(), [Effect::Attack(a)] if a.range.is_none())
}

/// The attack a reactor uses. A named action may be limited-use; the default is
/// the first at-will melee attack in stat-block order, reading Multiattack steps
/// in place (first Choice option first) and skipping steps that cast.
pub(super) fn opportunity_attack_action(
    block: &StatBlock,
    attack_id: Option<&str>,
) -> Result<crate::stat_block::AbilityEntry, String> {
    if let Some(id) = attack_id {
        let action = block.actions.iter().find(|a| a.id == id).ok_or_else(|| format!("action {id} not found"))?;
        if !is_melee_attack(action) {
            return Err(format!("{id} is not a single melee attack"));
        }
        return Ok(action.clone());
    }
    opportunity_attack_candidates(block)
        .into_iter()
        .next()
        .cloned()
        .ok_or_else(|| "it has no at-will melee attack".to_string())
}

/// Every at-will single melee attack a reactor could make as its Opportunity
/// Attack, in the order [`opportunity_attack_action`] reads them: each action
/// in stat-block order, then the leaves of its Multiattack steps (first Choice
/// option first), skipping steps that cast. The first is the default attack.
pub(crate) fn opportunity_attack_candidates(block: &StatBlock) -> Vec<&crate::stat_block::AbilityEntry> {
    let at_will = |id: &str| {
        block
            .actions
            .iter()
            .find(|a| a.id == id && is_melee_attack(a) && matches!(a.usage, None | Some(Usage::AtWill)))
    };
    fn leaves<'a>(steps: &'a [crate::effect::MultiattackStep], out: &mut Vec<&'a str>) {
        use crate::effect::MultiattackStep;
        for step in steps {
            match step {
                MultiattackStep::Action { action_id, cast: None, .. } => out.push(action_id),
                MultiattackStep::Action { .. } => {}
                MultiattackStep::Choice { options, .. } => {
                    out.extend(options.iter().filter(|o| o.cast.is_none()).map(|o| o.action_id.as_str()))
                }
                MultiattackStep::Alternatives { sets } => sets.iter().for_each(|set| leaves(set, out)),
            }
        }
    }
    let mut found: Vec<&crate::stat_block::AbilityEntry> = Vec::new();
    for action in &block.actions {
        let mut ids = vec![action.id.as_str()];
        for effect in &action.effects {
            if let Effect::Multiattack(multi) = effect {
                leaves(&multi.steps, &mut ids);
            }
        }
        for attack in ids.into_iter().filter_map(at_will) {
            if !found.iter().any(|f| f.id == attack.id) {
                found.push(attack);
            }
        }
    }
    found
}
