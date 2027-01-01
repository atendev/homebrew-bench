//! Action entry: `resolve_action`, its caps and refusals, usage spending, escapes and extra actions.

use super::*;
use crate::rules_vintage::RulesVintage;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ActionSection {
    Action,
    Bonus,
    Reaction,
}

pub(super) fn resolve_action(
    state: &mut EncounterState,
    actor_id: &str,
    action_id: &str,
    target_ids: &[String],
    slot_level: Option<u8>,
    extra: bool,
    choice: Option<&str>,
) -> Result<Vec<EngineEvent>, EngineError> {
    let actor_index = index_of(state, actor_id)?;
    if !can_act(&state.combatants[actor_index]) {
        return Err(EngineError::Illegal(format!("{actor_id} cannot act")));
    }
    let built_in = match hooks::intercept_action(state, actor_id, action_id, target_ids, extra)? {
        Some(events) => Some(events),
        None if is_built_in_dodge(state, actor_index, actor_id, action_id)? => Some(dodge(state, actor_id, extra)?),
        None => None,
    };
    if let Some(events) = built_in {
        crate::choice::Reach::default().pick(action_id, choice).map_err(EngineError::Illegal)?;
        return Ok(events);
    }
    let (action, section, granted) = find_action(state, actor_id, actor_index, action_id)?;
    if section != ActionSection::Reaction {
        behavior::refuse(state, actor_id, behavior::Doing::Ability { action: &action, section, targets: target_ids })?;
    }
    refuse_out_of_turn(state, actor_id, section)?;
    let casting = if granted { hooks::on_granted_action(state, actor_index, actor_id, action_id, target_ids)? } else { None };
    refuse_spent_action(state, actor_index, actor_id, action_id, &action, section, extra)?;
    let effects = match slot_level {
        Some(level) if !granted => with_slot(state, actor_index, &action, level)?,
        _ => action.effects.clone(),
    };
    let reached = crate::choice::reach(stat_block(state, &state.combatants[actor_index])?, &book_of(state)?, &effects);
    let picked = reached.pick(action_id, choice).map_err(EngineError::Illegal)?.map(str::to_string);
    let effects = match &picked {
        Some(id) => crate::effect::splice(&effects, id),
        None => effects,
    };
    action_refusal(state, actor_index, &effects, target_ids)?;
    let assumption = charm::refusal(state, actor_index, &effects, picked.as_deref(), target_ids)?;
    if section != ActionSection::Reaction {
        sight::refuse_unseen(state, actor_index, &action, &effects, picked.as_deref(), target_ids)?;
    }
    if let Some(usage) = &action.usage {
        spend_usage(state, actor_index, action_id, usage)?;
    }
    let mut events = run_action_effects(state, actor_id, action_id, &action, effects, picked, &casting, extra, section, target_ids)?;
    events.splice(0..0, assumption);
    let economy = &mut state.combatants[actor_index].action_economy;
    match section {
        _ if extra => economy.extra_action_used = true,
        ActionSection::Action => economy.action_used = true,
        ActionSection::Bonus => economy.bonus_action_used = true,
        ActionSection::Reaction => economy.reaction_used = true,
    }
    Ok(events)
}

/// Whether `action_id` means the built-in Dodge: the actor has no ability of its own by that id.
fn is_built_in_dodge(state: &EncounterState, actor_index: usize, actor_id: &str, action_id: &str) -> Result<bool, EngineError> {
    if action_id != "dodge" || state.settings.rules_vintage < RulesVintage::Dodge {
        return Ok(false);
    }
    match find_action(state, actor_id, actor_index, action_id) {
        Ok(_) => Ok(false),
        Err(EngineError::NotFound(_)) => Ok(true),
        Err(e) => Err(e),
    }
}

/// The action `action_id` names on the actor's stat block, or one a feature grants, with the section it sits in.
fn find_action(
    state: &EncounterState,
    actor_id: &str,
    actor_index: usize,
    action_id: &str,
) -> Result<(crate::stat_block::AbilityEntry, ActionSection, bool), EngineError> {
    let grant = hooks::granted_action(state, actor_id, action_id);
    let granted = grant.is_some();
    let (action, section) = if let Some(found) = grant {
        found
    } else {
        let block = stat_block(state, &state.combatants[actor_index])?;
        block.actions.iter().find(|a| a.id == action_id).map(|a| (a.clone(), ActionSection::Action))
            .or_else(|| block.bonus_actions.iter().find(|a| a.id == action_id).map(|a| (a.clone(), ActionSection::Bonus)))
            .or_else(|| block.reactions.iter().find(|a| a.id == action_id).map(|a| (a.clone(), ActionSection::Reaction)))
            .ok_or_else(|| EngineError::NotFound(format!("action {action_id} not found")))?
    };
    Ok((action, section, granted))
}

/// A non-reaction action is refused outside the actor's own turn, or when it has no actions.
fn refuse_out_of_turn(state: &EncounterState, actor_id: &str, section: ActionSection) -> Result<(), EngineError> {
if section != ActionSection::Reaction {
    refuse_no_actions(state, actor_id)?;
    if section == ActionSection::Bonus {
        refuse_no_bonus_actions(state, actor_id)?;
    }
    if let Some(active) = &state.active_turn {
        if active != actor_id {
            return Err(EngineError::Illegal(format!("{actor_id} is not the active combatant")));
        }
    }
}
    Ok(())
}

/// Spend the Action or Bonus Action `cost` names on a granted action that is not in the stat block, refusing it as
/// `repeat` refuses its own (ADR 0025, 0030).
pub(super) fn spend_granted(state: &mut EncounterState, actor_id: &str, cost: crate::spell::RepeatCost, armed: bool) -> Result<(), EngineError> {
    let i = index_of(state, actor_id)?;
    if !can_act(&state.combatants[i]) {
        return Err(EngineError::Illegal(format!("{actor_id} cannot act")));
    }
    refuse_uncommanded(&state.combatants[i])?;
    behavior::refuse(state, actor_id, behavior::Doing::Other)?;
    let bonus = cost == crate::spell::RepeatCost::BonusAction;
    refuse_out_of_turn(state, actor_id, if bonus { ActionSection::Bonus } else { ActionSection::Action })?;
    if !armed {
        return Err(EngineError::Illegal(format!("{actor_id}'s repeat starts on a later turn")));
    }
    let economy = &mut state.combatants[i].action_economy;
    if bonus {
        if economy.bonus_action_used {
            return Err(EngineError::Illegal("bonus action already used".into()));
        }
        economy.bonus_action_used = true;
    } else {
        if economy.action_used {
            return Err(spent_action(economy, actor_id));
        }
        economy.action_used = true;
    }
    Ok(())
}

/// The refusal for an Action that is already gone, saying so when the creature is Dodging.
pub(super) fn spent_action(economy: &ActionEconomy, actor_id: &str) -> EngineError {
    EngineError::Illegal(if economy.dodging { format!("action already used: {actor_id} is Dodging") } else { "action already used".into() })
}

/// The action is refused when the extra action cannot take it or its section's economy is spent.
fn refuse_spent_action(
    state: &EncounterState,
    actor_index: usize,
    actor_id: &str,
    action_id: &str,
    action: &crate::stat_block::AbilityEntry,
    section: ActionSection,
    extra: bool,
) -> Result<(), EngineError> {
if extra {
    if section != ActionSection::Action {
        return Err(EngineError::Illegal(format!("{actor_id}'s extra action can't take {action_id}, which is not an action")));
    }
    let uses = extra_action_left(state, actor_id)?;
    if !extra_action_allows(&uses, action) {
        return Err(extra_action_refused(actor_id, &uses));
    }
} else {
    let economy = &state.combatants[actor_index].action_economy;
    let (used, label) = match section {
        ActionSection::Action => (economy.action_used, "action"),
        ActionSection::Bonus => (economy.bonus_action_used, "bonus action"),
        ActionSection::Reaction => (economy.reaction_used, "reaction"),
    };
    if used && section == ActionSection::Action {
        return Err(spent_action(economy, actor_id));
    }
    if used {
        return Err(EngineError::Illegal(format!("{label} already used")));
    }
}
    Ok(())
}

/// Resolves the chosen effects in order inside the action's own frame (choice, origin, spell, reacting),
/// restored whether they succeed or fail.
#[allow(clippy::too_many_arguments)]
fn run_action_effects(
    state: &mut EncounterState,
    actor_id: &str,
    action_id: &str,
    action: &crate::stat_block::AbilityEntry,
    effects: Vec<Effect>,
    picked: Option<String>,
    casting: &Option<String>,
    extra: bool,
    section: ActionSection,
    target_ids: &[String],
) -> Result<Vec<EngineEvent>, EngineError> {
    let mut events = Vec::new();
    on_stream_ok(state, |state, stream| {
        hooks::on_action_begin(actor_id, casting, &mut events);
        if extra {
            events.push(event("extra_action", format!("{actor_id} uses its extra action"), actor_id, actor_id));
        }
        if let Some(id) = &picked {
            events.push(event("choice", format!("{actor_id} chooses {id}"), actor_id, actor_id));
        }
        let was_choice = std::mem::replace(&mut state.choice, picked);
        let unseen = sight::unseen_targets(state, index_of(state, actor_id)?, target_ids);
        let was_unseen = std::mem::replace(&mut state.unseen_at_start, unseen);
        let was_reacting = state.reactions.reacting;
        let was_origin = state.reactions.origin.replace(action_id.to_string());
        state.reactions.reacting |= section == ActionSection::Reaction;
        in_ability(state, actor_id, action_id, Magic::of(action), |state| in_resolution(state, casting.is_some(), casting.as_deref(), |state| -> Result<(), EngineError> {
            for effect in effects {
                if matches!(effect, Effect::Disengage) {
                    events.push(set_disengaged(state, actor_id, Some(&action.name))?);
                    continue;
                }
                let resolved = resolve_effect(state, stream, actor_id, effect, target_ids, &mut events);
                if resolved.is_err() {
                    state.reactions.reacting = was_reacting;
                    state.reactions.origin = was_origin.clone();
                    state.choice = was_choice.clone();
                    state.unseen_at_start = was_unseen.clone();
                }
                resolved?;
                if state.pending.is_some() {
                    break;
                }
            }
            Ok(())
        }))?;
        state.reactions.reacting = was_reacting;
        state.reactions.origin = was_origin;
        state.choice = was_choice;
        state.unseen_at_start = was_unseen;
        Ok(())
    })?;
    Ok(events)
}

/// The action's effects with every leveled Cast set to the chosen slot level. Refused
/// for a monster, which casts at its stat block's slot level (ADR 0022), and unless the
/// caster has spell slots, the action casts a leveled spell no higher than the slot, and
/// a slot of that level is left. A homebrew spell takes a higher slot only on a cast
/// marked `upcast`.
pub(super) fn with_slot(
    state: &EncounterState,
    actor_index: usize,
    action: &crate::stat_block::AbilityEntry,
    level: u8,
) -> Result<Vec<Effect>, EngineError> {
    let actor = &state.combatants[actor_index];
    let block = stat_block(state, actor)?;
    if block.class.is_none() {
        return Err(EngineError::Invalid(format!(
            "{} is a monster and casts at the slot level its stat block names, so --slot is for PCs only",
            actor.id
        )));
    }
    if block.spell_slots.is_none() {
        return Err(EngineError::Invalid(format!(
            "{} has no spell slots to choose from",
            actor.id
        )));
    }
    let spells = book_of(state)?;
    let mut effects = action.effects.clone();
    let mut leveled = false;
    for effect in &mut effects {
        let Effect::Cast(cast) = effect else { continue };
        let Some(spell) = spells.get(&cast.spell_id).filter(|s| s.level > 0) else {
            continue;
        };
        check_homebrew_upcast(&action.id, spell, cast, level)?;
        cast.slot_level = Some(level);
        cast_level(spell, cast)?;
        leveled = true;
    }
    if !leveled {
        return Err(EngineError::Invalid(format!(
            "{} casts no leveled spell, so a slot level does not apply",
            action.id
        )));
    }
    spend_slot(actor, block, level)?;
    Ok(effects)
}

/// A homebrew spell takes a slot above its own level only on a cast marked `upcast` (ADR 0022).
pub fn check_homebrew_upcast(action_id: &str, spell: &crate::spell::SpellEffect, cast: &crate::effect::Cast, level: u8) -> Result<(), EngineError> {
    if spell.is_undeclared_upcast(cast, level) {
        return Err(EngineError::Invalid(format!(
            "{action_id}'s cast of homebrew spell {} has upcast false, so a level {level} slot does nothing more than a level {} slot; pass --slot {} or set upcast true on the cast",
            spell.id, spell.level, spell.level
        )));
    }
    Ok(())
}

/// The Disengage action. The flag lasts until the actor's turn ends.
pub(super) fn disengage(state: &mut EncounterState, actor_id: &str, extra: bool) -> Result<Vec<EngineEvent>, EngineError> {
    let i = index_of(state, actor_id)?;
    if !can_act(&state.combatants[i]) {
        return Err(EngineError::Illegal(format!("{actor_id} cannot act")));
    }
    refuse_uncommanded(&state.combatants[i])?;
    behavior::refuse(state, actor_id, behavior::Doing::Other)?;
    refuse_no_actions(state, actor_id)?;
    if state.active_turn.as_deref().is_some_and(|active| active != actor_id) {
        return Err(EngineError::Illegal(format!("{actor_id} is not the active combatant")));
    }
    if extra {
        let uses = extra_action_left(state, actor_id)?;
        if !(uses.is_empty() || uses.contains(&ExtraActionUse::Disengage)) {
            return Err(extra_action_refused(actor_id, &uses));
        }
        let economy = &mut state.combatants[i].action_economy;
        economy.extra_action_used = true;
        economy.disengaged = true;
        return Ok(vec![
            event("extra_action", format!("{actor_id} uses its extra action"), actor_id, actor_id),
            event("disengage", format!("{actor_id} takes the Disengage action"), actor_id, actor_id),
        ]);
    }
    let economy = &mut state.combatants[i].action_economy;
    if economy.action_used {
        return Err(spent_action(economy, actor_id));
    }
    economy.action_used = true;
    economy.disengaged = true;
    Ok(vec![event("disengage", format!("{actor_id} takes the Disengage action"), actor_id, actor_id)])
}

/// The Dodge action. Its benefit lasts until the actor's next turn starts.
pub(super) fn dodge(state: &mut EncounterState, actor_id: &str, extra: bool) -> Result<Vec<EngineEvent>, EngineError> {
    let i = index_of(state, actor_id)?;
    behavior::refuse(state, actor_id, behavior::Doing::Other)?;
    refuse_out_of_turn(state, actor_id, ActionSection::Action)?;
    let mut events = vec![];
    if extra {
        let uses = extra_action_left(state, actor_id)?;
        if !uses.is_empty() {
            return Err(extra_action_refused(actor_id, &uses));
        }
        state.combatants[i].action_economy.extra_action_used = true;
        events.push(event("extra_action", format!("{actor_id} uses its extra action"), actor_id, actor_id));
    } else {
        let economy = &mut state.combatants[i].action_economy;
        if economy.action_used {
            return Err(spent_action(economy, actor_id));
        }
        economy.action_used = true;
    }
    state.combatants[i].action_economy.dodging = true;
    let note = if rolls::speed_is_zero(state, &state.combatants[i]) { " (no effect while its Speed is 0)" } else { "" };
    events.push(event("dodge", format!("{actor_id} takes the Dodge action{note}"), actor_id, actor_id));
    Ok(events)
}

/// The modifier of an escape check for `combatant`: the stat block's `skills` entry (`athletics`,
/// `acrobatics`, matched ignoring case) if it has one, else the raw ability modifier; `best` takes
/// the higher of the two.
pub(crate) fn escape_modifier(block: &StatBlock, check: EscapeCheck) -> i32 {
    let skill = |name: &str, ability: Ability| {
        block.skills.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map_or_else(|| block.ability_scores.modifier(ability), |(_, v)| *v)
    };
    let athletics = || skill("athletics", Ability::Str);
    let acrobatics = || skill("acrobatics", Ability::Dex);
    match check {
        EscapeCheck::IntelligenceInvestigation => skill("investigation", Ability::Int),
        EscapeCheck::StrengthAthletics => athletics(),
        EscapeCheck::DexterityAcrobatics => acrobatics(),
        EscapeCheck::Best => athletics().max(acrobatics()),
    }
}

/// The index of the condition an escape on `condition` would try: the first escapable instance
/// of that condition, or of any.
pub(crate) fn escapable_condition(combatant: &Combatant, condition: Option<Condition>) -> Option<usize> {
    combatant.conditions.iter().position(|c| c.escape.is_some() && condition.map_or(true, |wanted| c.condition == wanted))
}

/// The index in `active_modifiers` of the modifier an escape on `ability` would try: the first
/// escapable one `bearer` has from that ability, or from any.
fn escapable_modifier(state: &EncounterState, bearer: &str, ability: Option<&str>) -> Option<usize> {
    state.active_modifiers.iter().position(|m| {
        // An override can write an escape with no ability to name it by; there is nothing to end then.
        let named = m.source_ability.as_deref();
        m.bearer() == Some(bearer) && m.escape.is_some() && named.is_some() && ability.map_or(true, |wanted| named == Some(wanted))
    })
}

/// The DC an instance's escape rolls against. An escape still holding `spell` never took a DC and
/// reads DC 10, as an unbound repeat save does.
pub(crate) fn escape_dc(escape: &crate::effect::Escape) -> i32 {
    match escape.dc {
        EscapeDc::Fixed(dc) => dc,
        EscapeDc::Spell => 10,
    }
}

/// An uncommanded `bonus_action` summon may only Dodge: Disengage and Escape are refused like any other action.
pub(super) fn refuse_uncommanded(c: &Combatant) -> Result<(), EngineError> {
    match &c.summon {
        Some(l) if l.is_uncommanded() => Err(EngineError::Illegal(format!("{} was not commanded: command first or Dodge", c.id))),
        _ => Ok(()),
    }
}

pub(super) fn escape(state: &mut EncounterState, actor_id: &str, target: Option<EscapeTarget>) -> Result<Vec<EngineEvent>, EngineError> {
    let i = index_of(state, actor_id)?;
    refuse_uncommanded(&state.combatants[i])?;
    behavior::refuse(state, actor_id, behavior::Doing::Other)?;
    refuse_no_actions(state, actor_id)?;
    if !can_act(&state.combatants[i]) {
        return Err(EngineError::Illegal(format!("{actor_id} cannot act")));
    }
    if state.active_turn.as_deref().is_some_and(|active| active != actor_id) {
        return Err(EngineError::Illegal(format!("{actor_id} is not the active combatant")));
    }
    if state.combatants[i].action_economy.action_used {
        return Err(spent_action(&state.combatants[i].action_economy, actor_id));
    }
    let nothing = |what: String| Err(EngineError::Illegal(format!("{actor_id} has {what} it can escape")));
    match target {
        Some(EscapeTarget::Condition(c)) => match escapable_condition(&state.combatants[i], Some(c)) {
            Some(index) => escape_condition(state, i, index),
            None => nothing(format!("no {}", format!("{c:?}").to_lowercase())),
        },
        Some(EscapeTarget::Ability(wanted)) => match escapable_modifier(state, actor_id, Some(&wanted)) {
            Some(index) => escape_hold(state, i, index),
            None => nothing(format!("no modifier from {wanted}")),
        },
        None => {
            if let Some(index) = escapable_condition(&state.combatants[i], None) {
                return escape_condition(state, i, index);
            }
            match escapable_modifier(state, actor_id, None) {
                Some(index) => escape_hold(state, i, index),
                None => nothing("nothing".into()),
            }
        }
    }
}

/// Spends the action on `escape`'s check. Returns its event and whether it met the DC.
fn escape_check(state: &mut EncounterState, i: usize, escape: crate::effect::Escape, name: &str) -> Result<(EngineEvent, bool), EngineError> {
    let actor_id = state.combatants[i].id.clone();
    let combatant = &state.combatants[i];
    let check = escape_roll(state, combatant, stat_block(state, combatant)?, &escape);
    let EscapeRoll { modifier, dc, disposition, .. } = check;
    let roll = on_stream_ok(state, |state, stream| {
        let drawn = stream.roll_die(20);
        let first = player_roll(state, &actor_id, 20, drawn);
        if disposition == RollDisposition::Normal {
            return Ok(first);
        }
        let drawn = stream.roll_die(20);
        let second = player_roll_in(state, &actor_id, 20, drawn, false);
        Ok(if disposition == RollDisposition::Advantage { first.max(second) } else { first.min(second) })
    })?;
    let total = roll as i32 + modifier;
    let success = total >= dc;
    state.combatants[i].action_economy.action_used = true;
    let marked = state.player_dice.all_entered_since(&actor_id);
    let message = format!("{actor_id} {} to escape {name} (check {total} against DC {dc}){}", if success { "succeeds" } else { "fails" }, check.note());
    Ok((EngineEvent { roll: Some(roll), total: Some(total), player_dice: marked, ..event("escape", message, &actor_id, &actor_id) }, success))
}

fn escape_condition(state: &mut EncounterState, i: usize, index: usize) -> Result<Vec<EngineEvent>, EngineError> {
    let actor_id = state.combatants[i].id.clone();
    let instance = state.combatants[i].conditions[index].clone();
    let escape = instance.escape.expect("escapable_condition picks an instance with an escape");
    let name = format!("{:?}", instance.condition).to_lowercase();
    let (check, success) = escape_check(state, i, escape, &name)?;
    let mut events = vec![check];
    if success {
        match instance.grapple {
            Some(mark) => state.combatants[i].conditions.retain(|c| c.grapple.as_ref() != Some(&mark)),
            None => {
                state.combatants[i].conditions.remove(index);
            }
        }
        events.push(event("condition_end", format!("{actor_id} is no longer {name}"), &actor_id, &actor_id));
    }
    Ok(events)
}

/// A success ends every modifier and condition on the bearer from the same source and ability, and
/// the source's concentration when it then holds nothing else.
fn escape_hold(state: &mut EncounterState, i: usize, index: usize) -> Result<Vec<EngineEvent>, EngineError> {
    let actor_id = state.combatants[i].id.clone();
    let held = &state.active_modifiers[index];
    let (source, ability, remaining, started) = (held.source.clone(), held.source_ability.clone(), held.remaining.clone(), held.started_round);
    let escape = held.escape.expect("escapable_modifier picks a modifier with an escape");
    let name = ability.clone().expect("escapable_modifier picks a named modifier");
    let (check, success) = escape_check(state, i, escape, &name)?;
    let mut events = vec![check];
    if !success {
        return Ok(events);
    }
    // Before this vintage a condition records no `source_ability`, so the cast that made the
    // modifier is told by the round it started and the duration it shares. A sibling with another
    // duration stays, and an unrelated condition with both in common ends with it.
    let unrecorded = state.settings.rules_vintage < RulesVintage::RepeatSaves;
    let same_cast = |c: &ConditionInstance| {
        c.started_round == started && (c.duration == remaining || (c.duration.held_by_concentration() && remaining.held_by_concentration()))
    };
    let (gone, kept) = std::mem::take(&mut state.combatants[i].conditions).into_iter().partition::<Vec<_>, _>(|c| {
        c.source == source && if unrecorded && c.source_ability.is_none() { same_cast(c) } else { c.source_ability == ability }
    });
    state.combatants[i].conditions = kept;
    let mut concentration = gone.iter().any(|c| c.duration.held_by_concentration());
    for condition in gone {
        let message = format!("{actor_id} is no longer {}", format!("{:?}", condition.condition).to_lowercase());
        events.push(event("condition_end", message, &actor_id, &actor_id));
    }
    let ended = take_modifiers(state, |m| m.bearer() == Some(actor_id.as_str()) && m.source == source && m.source_ability == ability);
    concentration |= ended.iter().any(|m| m.remaining.held_by_concentration());
    events.push(event("modifier_expire", format!("{name} ends on {actor_id}"), &actor_id, &actor_id));
    drop_unheld_modifiers(state);
    on_stream_ok(state, |state, stream| {
        fire_on_end(state, stream, ended, &mut events)?;
        match &source {
            Some(source) if concentration && !holds_anything_by_concentration(state, source) => break_concentration(state, stream, source, &mut events),
            _ => Ok(()),
        }
    })?;
    Ok(events)
}

pub(super) fn set_disengaged(state: &mut EncounterState, actor_id: &str, by: Option<&str>) -> Result<EngineEvent, EngineError> {
    let i = index_of(state, actor_id)?;
    state.combatants[i].action_economy.disengaged = true;
    let message = match by {
        Some(name) => format!("{actor_id} uses {name} to Disengage"),
        None => format!("{actor_id} disengages"),
    };
    Ok(event("disengage", message, actor_id, actor_id))
}

/// Drops the `while` modifiers whose condition has ended, so they don't pile up unseen.
pub(super) fn drop_unheld_modifiers(state: &mut EncounterState) {
    release_control(state);
    let held: Vec<bool> = state.active_modifiers.iter().map(|m| m.is_held(state)).collect();
    let mut held = held.into_iter();
    state.active_modifiers.retain(|_| held.next().unwrap_or(true));
}

/// Drops each `controlled` modifier whose condition has ended. A creature no older control still
/// holds leaves its engagements with its own side (ADR 0038).
pub(crate) fn release_control(state: &mut EncounterState) {
    let over = |m: &ActiveModifier, state: &EncounterState| m.target == ModifierTarget::Controlled && !m.is_held(state);
    let freed: Vec<String> = state.active_modifiers.iter().filter(|m| over(m, state)).filter_map(|m| m.bearer().map(str::to_string)).collect();
    if freed.is_empty() {
        return;
    }
    let keep: Vec<bool> = state.active_modifiers.iter().map(|m| !over(m, state)).collect();
    let mut keep = keep.into_iter();
    state.active_modifiers.retain(|_| keep.next().unwrap_or(true));
    for bearer in freed {
        let Some(i) = state.combatants.iter().position(|c| c.id == bearer) else { continue };
        if state.control_of(&bearer).is_some() {
            continue;
        }
        let side = state.combatants[i].side_id.clone();
        let own: Vec<String> = state.combatants.iter().filter(|c| c.side_id == side && c.id != bearer).map(|c| c.id.clone()).collect();
        state.combatants[i].engagement.retain(|id| !own.contains(id));
        for other in state.combatants.iter_mut().filter(|c| own.contains(&c.id)) {
            other.engagement.retain(|id| *id != bearer);
        }
    }
}

/// Whether an `actions` `none` modifier stops `actor_id` taking actions, bonus actions and the
/// extra action. Reactions, movement and concentration are untouched.
pub fn no_actions(state: &EncounterState, actor_id: &str) -> bool {
    state.modifiers_on(actor_id).any(|m| m.target == ModifierTarget::Actions)
}

pub(super) fn refuse_no_actions(state: &EncounterState, actor_id: &str) -> Result<(), EngineError> {
    if no_actions(state, actor_id) {
        return Err(EngineError::Illegal(format!("{actor_id} can't take actions or bonus actions")));
    }
    Ok(())
}

/// Whether a `bonus_actions` modifier stops `actor_id` taking Bonus Actions.
pub fn no_bonus_actions(state: &EncounterState, actor_id: &str) -> bool {
    state.modifiers_on(actor_id).any(|m| m.target == ModifierTarget::BonusActions)
}

pub(super) fn refuse_no_bonus_actions(state: &EncounterState, actor_id: &str) -> Result<(), EngineError> {
    if no_bonus_actions(state, actor_id) {
        return Err(EngineError::Illegal(format!("{actor_id} can't take bonus actions")));
    }
    Ok(())
}

pub(super) fn extra_action_grant(state: &EncounterState, actor_id: &str) -> Option<Vec<ExtraActionUse>> {
    if no_actions(state, actor_id) || behavior::takes_actions_away(state, actor_id) {
        return None;
    }
    let mut uses = Vec::new();
    let mut granted = false;
    let mut any = false;
    for m in state.modifiers_on(actor_id) {
        let ModifierTarget::ExtraAction { only } = &m.target else { continue };
        granted = true;
        any |= only.is_empty();
        for u in only {
            if !uses.contains(u) {
                uses.push(*u);
            }
        }
    }
    granted.then(|| if any { vec![] } else { uses })
}

pub(super) fn extra_action_left(state: &EncounterState, actor_id: &str) -> Result<Vec<ExtraActionUse>, EngineError> {
    let uses = extra_action_grant(state, actor_id).ok_or_else(|| EngineError::Illegal(format!("{actor_id} has no extra action")))?;
    if state.combatants[index_of(state, actor_id)?].action_economy.extra_action_used {
        return Err(EngineError::Illegal("extra action already used".into()));
    }
    Ok(uses)
}

pub(super) fn extra_action_refused(actor_id: &str, uses: &[ExtraActionUse]) -> EngineError {
    let uses: Vec<&str> = uses.iter().map(|u| u.as_str()).collect();
    EngineError::Illegal(format!("{actor_id}'s extra action allows only {}", uses.join(", ")))
}

/// The uses of the extra action `actor_id` can take now, or `None` when it has none: no
/// `extra_action` modifier applies to it, it spent the extra action this turn, or it can't act.
/// An empty list allows any action. Several applying modifiers give one extra action whose uses
/// join, and any empty list among them allows any action.
pub fn extra_action_uses(state: &EncounterState, actor_id: &str) -> Option<Vec<ExtraActionUse>> {
    let c = state.combatants.iter().find(|c| c.id == actor_id)?;
    if !can_act(c) || c.action_economy.extra_action_used {
        return None;
    }
    extra_action_grant(state, actor_id)
}

/// Whether an extra action limited to `uses` may take `action` from the stat block's actions.
/// `one_attack` allows an action whose effects are exactly one Attack with one target; an
/// empty list allows any action. Disengage is the `disengage` use and not an action entry.
pub fn extra_action_allows(uses: &[ExtraActionUse], action: &crate::stat_block::AbilityEntry) -> bool {
    uses.is_empty()
        || (action.id != REPEAT_ABILITY_ID && uses.contains(&ExtraActionUse::OneAttack) && matches!(action.effects.as_slice(), [Effect::Attack(a)] if a.target_count == 1))
}

/// The resource a usage draws on: its group's pool when it names one, else the ability's own.
pub(super) fn usage_key(actor_id: &str, ability_id: &str, usage: &Usage) -> String {
    match usage {
        Usage::Recharge { group: Some(group), .. } | Usage::PerDay { group: Some(group), .. } => format!("{actor_id}:{group}"),
        _ => format!("{actor_id}:{ability_id}"),
    }
}

pub(super) fn can_spend(state: &EncounterState, actor_index: usize, action_id: &str, usage: &Usage) -> Result<(), EngineError> {
    let actor = &state.combatants[actor_index];
    let key = usage_key(&actor.id, action_id, usage);
    let resources = &actor.resources;
    match usage {
        Usage::AtWill => {}
        Usage::Recharge { .. } => {
            if resources.get(&key).copied().unwrap_or(1) <= 0 {
                return Err(EngineError::Illegal(format!("{action_id} is not recharged")));
            }
        }
        Usage::PerDay { uses, .. } | Usage::PerRest { uses, .. } => {
            if resources.get(&key).copied().unwrap_or(0) >= *uses as i32 {
                return Err(EngineError::Illegal(format!("{action_id} has no uses remaining")));
            }
        }
        Usage::CooldownUntilNextTurn => {
            if resources.get(&key).copied().unwrap_or(1) <= 0 {
                return Err(EngineError::Illegal(format!("{action_id} is on cooldown")));
            }
        }
    }
    Ok(())
}

pub(super) fn spend_usage(state: &mut EncounterState, actor_index: usize, action_id: &str, usage: &Usage) -> Result<(), EngineError> {
    can_spend(state, actor_index, action_id, usage)?;
    let key = usage_key(&state.combatants[actor_index].id, action_id, usage);
    let resources = &mut state.combatants[actor_index].resources;
    match usage {
        Usage::AtWill => {}
        Usage::Recharge { .. } => {
            let remaining = resources.get(&key).copied().unwrap_or(1);
            resources.insert(key, remaining - 1);
        }
        Usage::PerDay { .. } | Usage::PerRest { .. } => {
            let used = resources.get(&key).copied().unwrap_or(0);
            resources.insert(key, used + 1);
        }
        Usage::CooldownUntilNextTurn => {
            resources.insert(key, 0);
        }
    }
    Ok(())
}

/// The move-then-attacks one action runs, through its multiattack slots and nested actions.
#[derive(Default)]
pub(super) struct Moves {
    count: u32,
    feet: u32,
}

/// Holds every cast the action will run to its cap before anything resolves, following
/// multiattack steps and picks in the order `resolve_multiattack_steps` takes them.
pub(super) fn check_action_caps(
    state: &EncounterState,
    actor_index: usize,
    effects: &[Effect],
    picks: &mut std::collections::VecDeque<Vec<usize>>,
    given: Option<usize>,
    moves: &mut Moves,
) -> Result<(), EngineError> {
    for effect in effects {
        match effect {
            Effect::Cast(cast) => {
                let Some(given) = given else { continue };
                let book = book_of(state)?;
                let Some(spell) = book.get(&cast.spell_id) else { continue };
                check_target_cap(state.settings.rules_vintage, &state.combatants[actor_index].id, spell, cast_level(spell, cast)?, given)?;
            }
            Effect::Multiattack(multi) => check_step_caps(state, actor_index, &multi.steps, picks, given, moves)?,
            Effect::MoveThenAttack(m) => {
                moves.count += 1;
                moves.feet += m.move_feet;
            }
            Effect::UseAction(u) => {
                let block = stat_block(state, &state.combatants[actor_index])?;
                let Some(action) = block.actions.iter().find(|a| a.id == u.action_id) else { continue };
                check_action_caps(state, actor_index, &action.effects, picks, given, moves)?;
            }
            _ => {}
        }
    }
    Ok(())
}

pub(super) fn check_step_caps(
    state: &EncounterState,
    actor_index: usize,
    steps: &[crate::effect::MultiattackStep],
    picks: &mut std::collections::VecDeque<Vec<usize>>,
    given: Option<usize>,
    moves: &mut Moves,
) -> Result<(), EngineError> {
    use crate::effect::MultiattackStep;
    let slot = |action_id: &str, cast: Option<&crate::effect::Cast>, picks: &mut std::collections::VecDeque<Vec<usize>>, moves: &mut Moves| -> Result<(), EngineError> {
        if let Some(cast) = cast {
            return check_action_caps(state, actor_index, &[Effect::Cast(cast.clone())], picks, given, moves);
        }
        let block = stat_block(state, &state.combatants[actor_index])?;
        let Some(action) = block.actions.iter().find(|a| a.id == action_id) else { return Ok(()) };
        check_action_caps(state, actor_index, &action.effects, picks, given, moves)
    };
    for step in steps {
        match step {
            MultiattackStep::Action { action_id, count, cast } => {
                for _ in 0..*count {
                    slot(action_id, cast.as_ref(), picks, moves)?;
                }
            }
            MultiattackStep::Choice { options, pick } => {
                for opt in sight::chosen_options(picks, options.len(), *pick).into_iter().map(|i| &options[i]) {
                    for _ in 0..opt.count {
                        slot(&opt.action_id, opt.cast.as_ref(), picks, moves)?;
                    }
                }
            }
            MultiattackStep::Alternatives { sets } => {
                if let Some(set) = sets.get(sight::chosen_set(picks)) {
                    check_step_caps(state, actor_index, set, picks, given, moves)?;
                }
            }
        }
    }
    Ok(())
}

/// Whether the ability can be used right now: its usage allows it and any spell slot is left.
pub fn ability_ready(state: &EncounterState, actor_id: &str, ability: &crate::stat_block::AbilityEntry) -> bool {
    let Ok(i) = index_of(state, actor_id) else { return false };
    let actor = &state.combatants[i];
    let Ok(block) = stat_block(state, actor) else { return false };
    let left = |usage: &Usage, unspent: i32| actor.resources.get(&usage_key(actor_id, &ability.id, usage)).copied().unwrap_or(unspent);
    let ready = match &ability.usage {
        None | Some(Usage::AtWill) => true,
        Some(usage @ (Usage::Recharge { .. } | Usage::CooldownUntilNextTurn)) => left(usage, 1) > 0,
        Some(usage @ (Usage::PerDay { uses, .. } | Usage::PerRest { uses, .. })) => left(usage, 0) < *uses as i32,
    };
    ready
        && ability.effects.iter().all(|e| match e {
            Effect::Cast(c) => book_of(state)
                .and_then(|book| cast_level_of(&book, c))
                .and_then(|level| spend_slot(actor, block, level))
                .is_ok(),
            _ => true,
        })
}

pub(super) const MOVEMENT_UNAFFORDABLE: &str = "movement is unaffordable";

pub(super) fn movement_affordable(state: &EncounterState, actor_index: usize, feet: u32) -> bool {
    feet <= walk_speed(state, &state.combatants[actor_index]).saturating_sub(state.combatants[actor_index].action_economy.movement_used_feet)
}

/// What stops `actor_index` taking an action of `effects` on `given` targets before any effect
/// rolls: it cannot act, a cast's target cap rejects the count, or a move-then-attack costs more
/// movement than it has left or closes on a source of its fear. `resolve_action` raises this refusal, and the batch policy (v10,
/// ADR 0019) calls it too, so the policy never takes a reaction the engine would refuse.
pub(super) fn action_refusal(state: &EncounterState, actor_index: usize, effects: &[Effect], target_ids: &[String]) -> Result<(), EngineError> {
    let actor = &state.combatants[actor_index];
    if !can_act(actor) {
        return Err(EngineError::Illegal(format!("{} cannot act", actor.id)));
    }
    let mut moves = Moves::default();
    check_action_caps(state, actor_index, effects, &mut state.player_dice.picks.clone(), Some(target_ids.len()), &mut moves)?;
    refuse_moves(state, actor_index, &moves, target_ids)
}

fn refuse_moves(state: &EncounterState, actor_index: usize, moves: &Moves, target_ids: &[String]) -> Result<(), EngineError> {
    if moves.count == 0 {
        return Ok(());
    }
    if !movement_affordable(state, actor_index, moves.feet) {
        return Err(EngineError::Illegal(MOVEMENT_UNAFFORDABLE.into()));
    }
    fear_approach(state, actor_index, target_ids.iter().map(String::as_str), RangeBand::Engaged)?;
    Ok(())
}

/// Whether the moves in `effects`, run with `picks`, rule `target_id` out after a planned
/// approach of `spent_feet`. `stepped_out` says the plan first leaves melee, so any move back
/// closes on a feared target. The batch planner asks this so it never plans a move-then-attack
/// `action_refusal` would refuse.
pub(crate) fn moves_refused(
    state: &EncounterState,
    actor_id: &str,
    effects: &[Effect],
    picks: &[Vec<usize>],
    target_id: &str,
    spent_feet: u32,
    stepped_out: bool,
) -> bool {
    let Ok(actor_index) = index_of(state, actor_id) else { return false };
    let mut moves = Moves::default();
    let walked = check_action_caps(state, actor_index, effects, &mut picks.iter().cloned().collect(), None, &mut moves);
    if walked.is_err() || moves.count == 0 {
        return false;
    }
    moves.feet += spent_feet;
    (stepped_out && fears(state, &state.combatants[actor_index], target_id))
        || refuse_moves(state, actor_index, &moves, &[target_id.to_string()]).is_err()
}
