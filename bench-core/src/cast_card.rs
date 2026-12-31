//! The read-only cast card `bench spell` prints (ADR 0022).

use serde::Serialize;

use crate::spell::{DelayTrigger, DelayedEffect, RepeatCost};
use crate::effect::{Duration, Effect, MustSee, SavingThrow, TargetRequirement, TargetSight};
use crate::encounter::{Combatant, EncounterState, EndState};
use crate::engine::{self, block_of, sections, TargetCount};
use crate::rules_vintage::RulesVintage;
use crate::rules::{all_saves_skip, save_skip, SaveSkip, SaveSource};
use crate::spell::{CastingTime, SpellEffect};
use crate::stat_block::{AbilityEntry, IntakeFlag, StatBlock};

/// A live caster the card reads numbers from.
#[derive(Clone, Copy)]
pub struct CardCaster<'a> {
    pub combatant: &'a Combatant,
    pub block: &'a StatBlock,
}

impl<'a> CardCaster<'a> {
    /// The combatant `id` in `state` with its stat block.
    pub fn find(state: &'a EncounterState, id: &str) -> Option<Self> {
        let combatant = state.combatants.iter().find(|c| c.id == id)?;
        Some(Self { combatant, block: block_of(state, combatant)? })
    }
}

/// What a caster brings to the cast.
#[derive(Debug, Clone, Serialize)]
pub struct CasterNumbers {
    pub id: String,
    pub save_dc: Option<i32>,
    pub attack_bonus: Option<i32>,
    /// Spell slots left per level, for a caster with slots.
    pub slots: Vec<SlotsLeft>,
    /// Stat block actions that cast the spell, by id.
    pub actions: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SlotsLeft {
    pub level: u8,
    pub left: i32,
    pub of: u32,
}

/// The cast card: the entry as a cast at `cast_level` resolves it.
#[derive(Debug, Clone, Serialize)]
pub struct CastCard {
    pub spell_id: String,
    pub name: String,
    pub source: String,
    pub level: u8,
    pub cast_level: u8,
    pub casting_time: CastingTime,
    pub concentration: bool,
    /// `save`, `attack`, `save and attack` or `none`.
    pub rolls: &'static str,
    /// Effects at the cast level, with the caster's numbers bound in when a caster is given.
    pub effects: Vec<Effect>,
    /// Later effects at the cast level, each with its trigger and clock.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub delayed: Vec<DelayedEffect>,
    pub targets: TargetCount,
    /// What the caster's later repeat of these effects costs (ADR 0030), for a repeating spell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repeat: Option<RepeatCost>,
    /// What the caster's later move of the spell's zone costs (ADR 0025), for a granted move.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zone_move: Option<RepeatCost>,
    /// What the caster has to see to cast it, or nothing to say.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sight: Option<&'static str>,
    pub agent_clauses: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upcast_clause: Option<String>,
    /// Whether the cast level is above the spell's own, so the upcast clause applies.
    pub upcast: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caster: Option<CasterNumbers>,
    pub notes: Vec<String>,
    /// The creature types the cast reaches, when every effect is a save with a type gate; any other
    /// target is skipped with a `no_effect` event and takes no save.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub type_limit: Option<Vec<String>>,
    /// Combatants in the encounter the type limit rules out, filled by [`flag_gated_out`].
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub gated_out: Vec<GatedOut>,
    /// What a target must already have, when every effect is a save with a `target_has`: meeting
    /// any one is enough.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub requirements: Vec<TargetRequirement>,
    /// With a caster, the active combatants every save skips now, at least partly for lacking a
    /// condition, filled by [`flag_gated_out`].
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unmet: Vec<String>,
    /// What a target must see, when every effect is a save with a `target_sees`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub target_sees: Vec<TargetSight>,
    /// With a caster, the active combatants every save skips now, at least partly for what they
    /// can't see, filled by [`flag_gated_out`].
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unseeing: Vec<String>,
    /// The homebrew entry's intake flags, as stored.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub intake_flags: Vec<IntakeFlag>,
    /// The card as text, for the agent to show the user.
    pub text: String,
}

/// The card for `spell` cast at `slot`, or at the level the caster's stat block casts it, else its own level.
/// `vintage` is that of the encounter the card is read in, so it scales as a cast there does.
pub fn card(vintage: RulesVintage, spell: &SpellEffect, caster: Option<CardCaster>, slot: Option<u8>) -> Result<CastCard, String> {
    if let (Some(c), Some(_)) = (caster, slot) {
        if c.block.class.is_none() {
            return Err(format!("{} is a monster and casts at the slot level its stat block names, so --slot is for PCs only", c.combatant.id));
        }
    }
    let actions: Vec<&AbilityEntry> = caster.map(|c| sections(c.block).filter(|a| casts(a, &spell.id).is_some()).collect()).unwrap_or_default();
    let chosen = slot;
    let slot = slot.or_else(|| actions.iter().find_map(|a| casts(a, &spell.id)?.slot_level)).filter(|_| spell.level > 0);
    let cast = crate::effect::Cast { spell_id: spell.id.clone(), slot_level: slot, upcast: false };
    let cast_level = engine::cast_level(spell, &cast).map_err(|e| e.to_string())?;
    if chosen.is_some() {
        let refusals: Vec<String> = actions
            .iter()
            .filter_map(|a| engine::check_homebrew_upcast(&a.id, spell, casts(a, &spell.id)?, cast_level).err())
            .map(|e| e.to_string())
            .collect();
        if !actions.is_empty() && refusals.len() == actions.len() {
            return Err(refusals[0].clone());
        }
    }
    let resolved = engine::cast_effects(vintage, spell, cast_level, caster.map(|c| c.block)).map_err(|e| e.to_string())?;
    let delayed = engine::cast_delayed(vintage, spell, cast_level, caster.map(|c| c.block)).map_err(|e| e.to_string())?;
    let targets = TargetCount::for_cast(&resolved, &delayed);
    let effects = resolved.effects;
    let rolls = rolls(&effects);
    let caster = caster.map(|c| numbers(c, &actions));
    let type_limit = type_limit_of(&unwrapped(&effects));
    let requirements = requirements_of(&unwrapped(&effects));
    let target_sees = sights_of(&unwrapped(&effects));
    let mut notes = Vec::new();
    if let Some(cap) = resolved.target_cap {
        if let Some(n) = effects.iter().filter_map(|e| match e { Effect::Attack(a) => Some(a.target_count.max(1)), _ => None }).filter(|n| *n < cap).min() {
            notes.push(format!("`bench action` {targets}; the attack hits the first {n}."));
        }
    }
    if !spell.choice_ids().is_empty() {
        notes.push(format!("`bench action` needs `--choose` with one of: {}.", spell.choice_ids().join(", ")));
    }
    if caster.is_none() && rolls != "none" {
        notes.push("The save DC and attack bonus come from the caster's spellcasting block; pass --caster to see them.".to_string());
    }
    if caster.is_none() && spell.is_homebrew() && cast_level > spell.level {
        notes.push("`bench action` casts a homebrew spell above its own level only from a stat block cast with `upcast: true`.".to_string());
    }
    if caster.is_none() && spell.level == 0 && has_damage(&effects) {
        notes.push("A cantrip's damage dice multiply at caster levels 5, 11 and 17; pass --caster to see them.".to_string());
    }
    let mut card = CastCard {
        spell_id: spell.id.clone(),
        name: spell.name.clone(),
        source: spell.source.clone(),
        level: spell.level,
        cast_level,
        casting_time: spell.casting_time,
        concentration: spell.concentration,
        rolls,
        effects,
        delayed,
        targets,
        repeat: spell.repeat,
        zone_move: spell.effects.iter().find_map(|e| if let Effect::Zone(z) = e { crate::engine::move_cost(z) } else { None }),
        sight: sight_line(vintage, spell),
        agent_clauses: spell.agent_clauses.clone(),
        upcast_clause: spell.upcast_clause.clone(),
        upcast: cast_level > spell.level,
        caster,
        notes,
        type_limit,
        gated_out: Vec::new(),
        requirements,
        unmet: Vec::new(),
        target_sees,
        unseeing: Vec::new(),
        intake_flags: spell.intake_flags.clone(),
        text: String::new(),
    };
    card.text = render(&card);
    Ok(card)
}

/// The must-see rule as the engine reads it for this entry (ADR 0017).
fn sight_line(vintage: RulesVintage, spell: &SpellEffect) -> Option<&'static str> {
    if vintage < RulesVintage::SightTargeting {
        return None;
    }
    match spell.must_see {
        Some(MustSee::Target) => Some("Sight: the caster must see every creature it targets. Naming itself, it only has to be able to see."),
        Some(MustSee::Point) => Some("Sight: the caster must be able to see: not Blinded without Blindsight, or in darkness without a sense for it."),
        _ => spell.effects.iter().any(Effect::holds_sight_teleport).then_some("Sight: the teleport needs a caster that can see."),
    }
}

/// A combatant the cast's creature-type limit rules out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GatedOut {
    pub id: String,
    pub creature_type: String,
}

fn cost_word(cost: RepeatCost) -> &'static str {
    match cost {
        RepeatCost::Action => "Action",
        RepeatCost::BonusAction => "Bonus Action",
    }
}

/// `effects` with each area and zone replaced by the effect it holds.
fn unwrapped(effects: &[Effect]) -> Vec<Effect> {
    effects
        .iter()
        .map(|effect| match effect {
            Effect::Area(a) => (*a.effect).clone(),
            Effect::Zone(z) => (*z.effect).clone(),
            e => e.clone(),
        })
        .collect()
}

fn type_limit_of(effects: &[Effect]) -> Option<Vec<String>> {
    let mut types: Vec<String> = Vec::new();
    for effect in effects {
        match effect {
            Effect::SavingThrow(save) => {
                for t in save.creature_type_gate.as_ref()? {
                    let t = t.to_lowercase();
                    if !types.contains(&t) {
                        types.push(t);
                    }
                }
            }
            _ => return None,
        }
    }
    (!types.is_empty()).then_some(types)
}

fn requirements_of(effects: &[Effect]) -> Vec<TargetRequirement> {
    let mut requirements: Vec<TargetRequirement> = Vec::new();
    for effect in effects {
        let Effect::SavingThrow(SavingThrow { target_has: Some(requirement), .. }) = effect else { return Vec::new() };
        if !requirements.contains(requirement) {
            requirements.push(requirement.clone());
        }
    }
    requirements
}

fn sights_of(effects: &[Effect]) -> Vec<TargetSight> {
    let mut sights: Vec<TargetSight> = Vec::new();
    for effect in effects {
        let Effect::SavingThrow(SavingThrow { target_sees: Some(sight), .. }) = effect else { return Vec::new() };
        if !sights.contains(sight) {
            sights.push(*sight);
        }
    }
    sights
}

/// Lists the active combatants of `state`, the caster aside, that every save of the card skips: by
/// its creature type, or else, with a caster, at least partly for what it can't see or for lacking a
/// condition. Redraws the card's text with them.
pub fn flag_gated_out(card: &mut CastCard, state: &EncounterState) {
    let caster = card.caster.as_ref().map(|c| c.id.as_str());
    let effects = unwrapped(&card.effects);
    let mut gated_out = Vec::new();
    let mut unmet = Vec::new();
    let mut unseeing = Vec::new();
    for c in state.combatants.iter().filter(|c| c.end_state == EndState::Active && Some(c.id.as_str()) != caster) {
        let Some(block) = block_of(state, c) else { continue };
        let creature_type = &block.creature_type;
        if all_saves_skip(&effects, None, c, creature_type) {
            gated_out.push(GatedOut { id: c.id.clone(), creature_type: creature_type.clone() });
        } else if let Some(source) = caster.map(|id| SaveSource::new(state, id, None)) {
            if !all_saves_skip(&effects, Some(source), c, creature_type) {
                continue;
            }
            let unseen = effects.iter().any(|e| matches!(e, Effect::SavingThrow(save) if matches!(save_skip(save, source, c, creature_type), Some(SaveSkip::Unseen(_)))));
            if unseen { &mut unseeing } else { &mut unmet }.push(c.id.clone());
        }
    }
    if gated_out.is_empty() && unmet.is_empty() && unseeing.is_empty() {
        return;
    }
    card.gated_out = gated_out;
    card.unmet = unmet;
    card.unseeing = unseeing;
    card.text = render(card);
}


fn casts<'a>(action: &'a AbilityEntry, spell_id: &str) -> Option<&'a crate::effect::Cast> {
    action.effects.iter().find_map(|e| match e {
        Effect::Cast(c) if c.spell_id == spell_id => Some(c),
        _ => None,
    })
}

fn numbers(c: CardCaster, actions: &[&AbilityEntry]) -> CasterNumbers {
    let sc = c.block.spellcasting.as_ref();
    let slots = c.block.spell_slots.iter().flatten().zip(1u8..).filter(|(of, _)| **of > 0).map(|(of, level)| {
        let used = c.combatant.resources.get(&format!("{}:slot:{level}", c.combatant.id)).copied().unwrap_or(0);
        SlotsLeft { level, left: *of as i32 - used, of: *of }
    });
    CasterNumbers {
        id: c.combatant.id.clone(),
        save_dc: sc.map(|s| s.save_dc),
        attack_bonus: sc.map(|s| s.attack_bonus),
        slots: slots.collect(),
        actions: actions.iter().map(|a| a.id.clone()).collect(),
    }
}

fn rolls(effects: &[Effect]) -> &'static str {
    fn walk(effect: &Effect, save: &mut bool, attack: &mut bool) {
        match effect {
            Effect::Attack(_) => *attack = true,
            Effect::SavingThrow(_) => *save = true,
            Effect::Area(a) => walk(&a.effect, save, attack),
            Effect::Zone(z) => walk(&z.effect, save, attack),
            Effect::HitPointBands(_) | Effect::ChooseOne(_) => effect.children().for_each(|c| walk(c, save, attack)),
            _ => {}
        }
    }
    let (mut save, mut attack) = (false, false);
    effects.iter().for_each(|e| walk(e, &mut save, &mut attack));
    match (save, attack) {
        (true, true) => "save and attack",
        (true, false) => "save",
        (false, true) => "attack",
        (false, false) => "none",
    }
}

fn has_damage(effects: &[Effect]) -> bool {
    effects.iter().any(|e| match e {
        Effect::Attack(a) => !a.damage.is_empty(),
        Effect::SavingThrow(s) => !s.damage.is_empty(),
        Effect::Damage(_) => true,
        Effect::Area(a) => has_damage(std::slice::from_ref(&a.effect)),
        Effect::Zone(z) => has_damage(std::slice::from_ref(&z.effect)),
        Effect::HitPointBands(_) | Effect::ChooseOne(_) => e.children().any(|c| has_damage(std::slice::from_ref(c))),
        _ => false,
    })
}

fn delayed_line(entry: &DelayedEffect) -> String {
    let word = |value: serde_json::Result<serde_json::Value>| value.ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default();
    let dice = |d: &crate::effect::Damage| {
        let modifier = if d.modifier == 0 { String::new() } else { format!("{:+}", d.modifier) };
        format!("{}{modifier} {}", d.dice, word(serde_json::to_value(d.damage_type)))
    };
    let inner = |effect: &Effect| match effect {
        Effect::Damage(d) => d.entries().map(dice).collect::<Vec<_>>().join(" and "),
        Effect::SavingThrow(save) => {
            let damage: Vec<String> = save.damage.iter().map(dice).collect();
            format!("{} on a failed {} save", damage.join(" and "), word(serde_json::to_value(save.ability)))
        }
        other => serde_json::to_string(other).unwrap_or_default(),
    };
    let what = match &entry.effect {
        Effect::Area(area) => format!("{} for the target and each creature within 5 feet of it", inner(&area.effect)),
        other => inner(other),
    };
    let clock = match entry.delay {
        Duration::Instant => "right after the cast".to_string(),
        Duration::Rounds(n) => format!("when the caster starts their turn number {n} after the cast"),
        Duration::UntilEndOfSourceNextTurn => "at the end of the caster's next turn".to_string(),
        Duration::UntilEndOfSourceTurn => "at the end of the caster's turn".to_string(),
        _ => "at the end of the target's next turn".to_string(),
    };
    let trigger = match entry.trigger {
        Some(DelayTrigger::Hit) => "on a hit",
        Some(DelayTrigger::FailedSave) => "on a failed save",
        _ => "whatever the roll",
    };
    format!("- then {what} {clock}, {trigger}")
}

fn render(card: &CastCard) -> String {
    let mut lines = vec![format!("{} ({}, {}), level {} cast at level {}", card.name, card.spell_id, card.source, card.level, card.cast_level)];
    lines.push(format!(
        "Casting time: {}. Concentration: {}. Rolls: {}.",
        card.casting_time.as_str(),
        if card.concentration { "yes" } else { "no" },
        card.rolls
    ));
    if let Some(c) = &card.caster {
        let mut line = format!("Caster {}:", c.id);
        match (c.save_dc, c.attack_bonus) {
            (Some(dc), Some(bonus)) => line.push_str(&format!(" save DC {dc}, attack {bonus:+}.")),
            _ => line.push_str(" no spellcasting block."),
        }
        if !c.slots.is_empty() {
            let slots: Vec<String> = c.slots.iter().map(|s| format!("level {} {}/{}", s.level, s.left, s.of)).collect();
            line.push_str(&format!(" Slots left: {}.", slots.join(", ")));
        }
        lines.push(line);
    }
    lines.push(format!("Effects at level {}:", card.cast_level));
    lines.extend(card.effects.iter().map(|e| format!("- {}", serde_json::to_string(e).unwrap_or_default())));
    lines.extend(card.delayed.iter().map(delayed_line));
    let command = match &card.caster {
        Some(c) if !c.actions.is_empty() => format!("`bench action {} {}`", c.id, c.actions.join("|")),
        _ => "`bench action`".to_string(),
    };
    lines.push(format!("Targets: {command} {}.", card.targets));
    lines.extend(card.sight.map(str::to_string));
    if let Some(cost) = card.repeat {
        let cost = cost_word(cost);
        let caster = card.caster.as_ref().map_or("<caster>", |c| c.id.as_str());
        lines.push(format!(
            "Repeat: {cost}. On later turns, while concentration lasts, `bench action {caster} repeat <target-id>...` repeats these effects at level {} and spends no slot.",
            card.cast_level
        ));
    }
    if let Some(cost) = card.zone_move {
        lines.push(format!(
            "Zone move: {}. On later turns, while concentration lasts, `bench zone move {} <creature-id>...` sets the zone's new roster; name the creature it rams first.",
            cost_word(cost),
            card.spell_id
        ));
    }
    if let Some(types) = &card.type_limit {
        lines.push(format!(
            "Reaches only {} creatures: a target of another type is skipped with a `no_effect` event and takes no save.",
            types.join(" or ")
        ));
    }
    if !card.requirements.is_empty() {
        let needed: Vec<String> = card
            .requirements
            .iter()
            .map(|r| format!("{}{}", r.conditions(), if r.from_actor { " because of the caster" } else { "" }))
            .collect();
        lines.push(format!("Reaches only creatures that are {}.", needed.join(", or ")));
    }
    if !card.target_sees.is_empty() {
        let seen: Vec<&str> = card
            .target_sees
            .iter()
            .map(|sight| match sight {
                TargetSight::User => "the caster",
                TargetSight::Effect => "the effect",
            })
            .collect();
        lines.push(format!("Reaches only creatures that can see {}.", seen.join(", or ")));
    }
    if !card.unseeing.is_empty() {
        lines.push(format!("Warning: {} would be skipped now for not seeing it; pick another target.", card.unseeing.join(", ")));
    }
    if !card.unmet.is_empty() {
        lines.push(format!("Warning: {} would be skipped now for lacking a needed condition; pick another target.", card.unmet.join(", ")));
    }
    if !card.gated_out.is_empty() {
        let list: Vec<String> = card.gated_out.iter().map(|g| format!("{} ({})", g.id, g.creature_type)).collect();
        lines.push(format!("Warning: {} would be skipped, not hit; pick another target.", list.join(", ")));
    }
    if !card.agent_clauses.is_empty() {
        lines.push("Agent clauses:".into());
        lines.extend(card.agent_clauses.iter().map(|c| format!("- {c}")));
    }
    if let Some(clause) = &card.upcast_clause {
        let when = if card.upcast { "applies at this level" } else { "applies above its own level" };
        lines.push(format!("Upcast clause ({when}): {clause}"));
    }
    lines.extend(card.notes.iter().map(|n| format!("Note: {n}")));
    lines.extend(card.intake_flags.iter().map(|f| format!("Flag: {}: {}", f.path, f.note)));
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn caster_block(rel: &str) -> StatBlock {
        serde_json::from_str(crate::embedded::data_json(rel).unwrap()).unwrap()
    }

    fn combatant(id: &str, block: &StatBlock) -> Combatant {
        serde_json::from_value(serde_json::json!({
            "id": id, "stat_block_id": block.id, "name": id, "side_id": "party", "hp": 10, "temp_hp": 0, "max_hp": 10,
            "conditions": [], "concentration": null, "resources": {}, "action_economy": {
                "action_used": false, "bonus_action_used": false, "reaction_used": false, "movement_used_feet": 0, "disengaged": false, "extra_action_used": false
            }, "engagement": [], "ranges": {}, "end_state": "active",
        }))
        .unwrap()
    }

    fn cinder_wave() -> SpellEffect {
        SpellEffect::parse(serde_json::json!({
            "id": "cinder-wave", "name": "Cinder Wave", "source": "homebrew", "pasted_source": "Cinder Wave, as pasted",
            "level": 2, "casting_time": "action", "concentration": false,
            "effects": [{"saving_throw": {"ability": "dex", "dc": 0, "half_on_success": true, "no_damage_on_success": false, "damage": [{"dice": "3d6", "type": "fire"}]}}],
            "scaling": [{"effect_index": 0, "per_slot": {"extra_dice": {"dice": "1d6"}}}],
            "agent_clauses": ["Unattended flammable objects in the line ignite."],
            "upcast_clause": "At level 4 or higher the line is 10 feet wide.",
        }))
        .unwrap()
    }

    fn save_dice(card: &CastCard) -> String {
        match &card.effects[0] {
            Effect::SavingThrow(s) => s.damage[0].dice.clone(),
            other => panic!("not a save: {other:?}"),
        }
    }

    #[test]
    fn a_homebrew_save_spell_at_its_level_prints_every_clause() {
        let card = card(RulesVintage::CURRENT, &cinder_wave(), None, None).unwrap();
        assert_eq!((card.level, card.cast_level, card.rolls), (2, 2, "save"));
        assert_eq!(save_dice(&card), "3d6");
        assert!(!card.upcast);
        assert!(card.text.contains("Unattended flammable objects in the line ignite."), "{}", card.text);
        assert!(card.text.contains("At level 4 or higher the line is 10 feet wide."), "{}", card.text);
        assert!(card.text.contains("takes 1 or more target ids"), "{}", card.text);
    }

    #[test]
    fn a_repeating_spell_prints_what_its_later_turns_cost() {
        let mut spell = cinder_wave();
        assert!(!card(RulesVintage::CURRENT, &spell, None, None).unwrap().text.contains("Repeat:"));
        spell.concentration = true;
        for (cost, cost_name) in [(RepeatCost::Action, "Action"), (RepeatCost::BonusAction, "Bonus Action")] {
            spell.repeat = Some(cost);
            let card = card(RulesVintage::CURRENT, &spell, None, Some(3)).unwrap();
            assert_eq!(card.repeat, Some(cost));
            let line = format!("Repeat: {cost_name}. On later turns, while concentration lasts, `bench action <caster> repeat <target-id>...` repeats these effects at level 3 and spends no slot.");
            assert!(card.text.lines().any(|l| l == line), "{}", card.text);
        }
    }

    #[test]
    fn a_saves_own_advantage_prints_with_its_effect() {
        let mut spell = cinder_wave();
        assert!(!card(RulesVintage::CURRENT, &spell, None, None).unwrap().text.contains("fighting"));
        let Effect::SavingThrow(save) = &mut spell.effects[0] else { panic!("a save") };
        save.advantage = Some(crate::effect::SaveAdvantage::Fighting);
        let text = card(RulesVintage::CURRENT, &spell, None, None).unwrap().text;
        assert!(text.contains("\"advantage\":\"fighting\""), "{text}");
    }

    #[test]
    fn each_intake_flag_prints_after_the_engine_notes() {
        let mut spell = cinder_wave();
        assert!(!card(RulesVintage::CURRENT, &spell, None, None).unwrap().text.contains("Flag:"));
        spell.intake_flags = [("level", "inferred from the dice"), ("effects.0.saving_throw.ability", "inferred Dexterity")]
            .map(|(path, note)| crate::stat_block::IntakeFlag { path: path.into(), note: note.into() })
            .into();
        let card = card(RulesVintage::CURRENT, &spell, None, None).unwrap();
        assert!(!card.notes.is_empty());
        let lines: Vec<&str> = card.text.lines().collect();
        assert_eq!(
            lines[lines.len() - 2..],
            ["Flag: level: inferred from the dice", "Flag: effects.0.saving_throw.ability: inferred Dexterity"],
            "{}",
            card.text
        );
        assert!(lines[lines.len() - 3].starts_with("Note: "), "{}", card.text);
        assert_eq!(card.intake_flags.len(), 2);
    }

    #[test]
    fn fly_card_shows_its_cap_rising_with_the_slot() {
        let fly = crate::spell::SpellBook::srd().unwrap().get("fly").unwrap().clone();
        let at = |slot: u8| card(RulesVintage::CURRENT, &fly, None, Some(slot)).unwrap().targets;
        assert_eq!((at(3), at(4)), (TargetCount { min: 1, max: Some(1) }, TargetCount { min: 1, max: Some(2) }));
        assert!(card(RulesVintage::CURRENT, &fly, None, Some(4)).unwrap().text.contains("takes 1 to 2 target ids"));
    }

    #[test]
    fn an_upcast_scales_the_dice_as_the_engine_does() {
        let card = card(RulesVintage::CURRENT, &cinder_wave(), None, Some(4)).unwrap();
        assert_eq!((card.cast_level, card.upcast), (4, true));
        assert_eq!(save_dice(&card), "5d6");
        assert!(card.text.contains("applies at this level"), "{}", card.text);
    }

    #[test]
    fn a_homebrew_upcast_follows_the_casts_upcast_flag_as_bench_action_does() {
        assert!(card(RulesVintage::CURRENT, &cinder_wave(), None, Some(3)).unwrap().notes.iter().any(|n| n.contains("upcast: true")));
        let mut block = caster_block("party/standard/standard-caster-05.json");
        let entry = |upcast: bool| -> AbilityEntry {
            serde_json::from_value(serde_json::json!({
                "id": "cinder-wave", "name": "Cinder Wave", "desc": "Cast Cinder Wave.", "kind": "modeled", "usage": "at_will",
                "effects": [{"cast": {"slot_level": 2, "spell_id": "cinder-wave", "upcast": upcast}}]
            }))
            .unwrap()
        };
        block.actions.push(entry(false));
        let c = combatant("standard-caster-05", &block);
        let err = card(RulesVintage::CURRENT, &cinder_wave(), Some(CardCaster { combatant: &c, block: &block }), Some(3)).unwrap_err();
        assert!(err.contains("has upcast false"), "{err}");
        block.actions.pop();
        block.actions.push(entry(true));
        let up = card(RulesVintage::CURRENT, &cinder_wave(), Some(CardCaster { combatant: &c, block: &block }), Some(3)).unwrap();
        assert_eq!(save_dice(&up), "4d6");
        assert!(up.notes.is_empty(), "{:?}", up.notes);
    }

    #[test]
    fn a_type_gated_spell_says_which_creature_types_it_reaches() {
        let hold = crate::spell::SpellBook::srd().unwrap().get("hold-person").unwrap().clone();
        let card = card(RulesVintage::CURRENT, &hold, None, None).unwrap();
        assert_eq!(card.type_limit.as_deref(), Some(&["humanoid".to_string()][..]));
        assert!(card.text.contains("Reaches only humanoid creatures") && card.text.contains("`no_effect`"), "{}", card.text);
        let fire_bolt = crate::spell::SpellBook::srd().unwrap().get("fire-bolt").unwrap();
        let plain = self::card(RulesVintage::CURRENT, fire_bolt, None, None).unwrap();
        assert!(plain.type_limit.is_none() && !plain.text.contains("Reaches only"), "{}", plain.text);
    }

    #[test]
    fn all_saves_skip_needs_every_effect_to_be_a_save_that_leaves_the_target_out() {
        let hold = crate::spell::SpellBook::srd().unwrap().get("hold-person").unwrap().clone();
        let effects = card(RulesVintage::CURRENT, &hold, None, None).unwrap().effects;
        let target = combatant("free", &caster_block("party/standard/standard-caster-05.json"));
        let skips = |effects: &[Effect], creature_type| crate::rules::all_saves_skip(effects, None, &target, creature_type);
        assert!(skips(&effects, "undead") && !skips(&effects, "Humanoid"));
        assert!(!skips(&[], "undead"));
        let fire_bolt = crate::spell::SpellBook::srd().unwrap().get("fire-bolt").unwrap();
        assert!(!skips(&card(RulesVintage::CURRENT, fire_bolt, None, None).unwrap().effects, "undead"));
    }

    #[test]
    fn a_target_requirement_has_its_line_and_warns_about_who_lacks_it() {
        let mut spell = cinder_wave();
        spell.effects = serde_json::from_value(serde_json::json!([{"saving_throw": {"ability": "wis", "dc": 0, "half_on_success": false,
            "no_damage_on_success": true, "target_has": {"any_of": ["frightened", "grappled"], "from_actor": true}, "damage": [], "on_failure": ["drop_to_zero"]}}]))
        .unwrap();
        let block = caster_block("party/standard/standard-caster-05.json");
        let mage = combatant("mage", &block);
        let mut card = card(RulesVintage::CURRENT, &spell, Some(CardCaster { combatant: &mage, block: &block }), None).unwrap();
        assert!(card.text.contains("Reaches only creatures that are Frightened or Grappled because of the caster."), "{}", card.text);
        let mut held = combatant("held", &block);
        held.conditions.push(crate::encounter::ConditionInstance {
            condition: crate::stat_block::Condition::Grappled, duration: Duration::Permanent, source: Some("mage".into()),
            ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None, magic: Default::default(),
            grapple: None,
        });
        let free = combatant("free", &block);
        let state = crate::testing::test_encounter(vec![block.clone()], vec![mage.clone(), held, free]);
        flag_gated_out(&mut card, &state);
        assert_eq!(card.unmet, ["free"]);
        assert!(card.text.contains("Warning: free would be skipped"), "{}", card.text);
    }

    fn flagged(effects: serde_json::Value) -> (CastCard, bool) {
        let mut spell = cinder_wave();
        spell.effects = serde_json::from_value(effects).unwrap();
        let block = caster_block("party/standard/standard-caster-05.json");
        let mage = combatant("mage", &block);
        let free = combatant("free", &block);
        let mut card = card(RulesVintage::CURRENT, &spell, Some(CardCaster { combatant: &mage, block: &block }), None).unwrap();
        let creature_type = block.creature_type.clone();
        let state = crate::testing::test_encounter(vec![block.clone()], vec![mage.clone(), free.clone()]);
        let barred = crate::rules::all_saves_skip(&unwrapped(&card.effects), Some(crate::rules::SaveSource::new(&state, "mage", None)), &free, &creature_type);
        flag_gated_out(&mut card, &state);
        (card, barred)
    }

    fn save(extra: serde_json::Value) -> serde_json::Value {
        let mut save = serde_json::json!({"ability": "wis", "dc": 0, "half_on_success": false, "no_damage_on_success": true,
            "damage": [], "on_failure": ["drop_to_zero"]});
        for (k, v) in extra.as_object().unwrap() {
            save[k] = v.clone();
        }
        serde_json::json!({"saving_throw": save})
    }

    #[test]
    fn a_creature_each_save_skips_for_its_own_reason_is_warned_about() {
        let (card, barred) = flagged(serde_json::json!([
            save(serde_json::json!({"creature_type_gate": ["undead"]})),
            save(serde_json::json!({"target_has": {"any_of": ["frightened"]}})),
        ]));
        assert!(barred);
        assert_eq!(card.unmet, ["free"]);
        assert!(card.text.contains("Warning: free would be skipped"), "{}", card.text);
    }

    #[test]
    fn a_save_inside_an_area_or_zone_still_names_its_limits() {
        let needs = save(serde_json::json!({"target_has": {"any_of": ["frightened"]}}));
        let typed = save(serde_json::json!({"creature_type_gate": ["undead"]}));
        for wrap in [
            |e: &serde_json::Value| serde_json::json!({"area": {"area": {"sphere": {"radius": 20}}, "origin": "target_point", "effect": e}}),
            |e: &serde_json::Value| serde_json::json!({"zone": {"area": {"sphere": {"radius": 20}}, "origin": "target_point", "on": ["enter"], "effect": e}}),
        ] {
            let (card, _) = flagged(serde_json::json!([wrap(&needs)]));
            assert_eq!((card.requirements.len(), &card.unmet[..]), (1, &["free".to_string()][..]), "{}", card.text);
            let (card, _) = flagged(serde_json::json!([wrap(&typed)]));
            assert_eq!(card.type_limit.as_deref(), Some(&["undead".to_string()][..]));
            assert_eq!(card.gated_out.len(), 1, "{}", card.text);
        }
    }

    #[test]
    fn a_slot_below_the_spell_level_is_refused() {
        assert!(card(RulesVintage::CURRENT, &cinder_wave(), None, Some(1)).unwrap_err().contains("level 2 spell"));
    }

    #[test]
    fn a_cantrip_scales_at_the_casters_level() {
        let fire_bolt = crate::spell::SpellBook::srd().unwrap().get("fire-bolt").unwrap();
        let block = caster_block("party/standard/standard-caster-05.json");
        let c = combatant("standard-caster-05", &block);
        let card = card(RulesVintage::CURRENT, fire_bolt, Some(CardCaster { combatant: &c, block: &block }), None).unwrap();
        let Effect::Attack(a) = &card.effects[0] else { panic!("fire bolt is an attack") };
        assert_eq!(a.damage[0].dice, "2d10");
        assert_eq!(a.modifier, 7);
        let bare = super::card(RulesVintage::CURRENT, fire_bolt, None, None).unwrap();
        let Effect::Attack(a) = &bare.effects[0] else { panic!("fire bolt is an attack") };
        assert_eq!(a.damage[0].dice, "1d10");
        assert!(bare.notes.iter().any(|n| n.contains("caster levels 5, 11 and 17")));
    }

    #[test]
    fn caster_numbers_come_from_the_stat_block_and_spent_slots() {
        let block = caster_block("party/standard/standard-caster-05.json");
        let mut c = combatant("standard-caster-05", &block);
        c.resources.insert("standard-caster-05:slot:1".into(), 1);
        let magic_missile = crate::spell::SpellBook::srd().unwrap().get("magic-missile").unwrap();
        let card = card(RulesVintage::CURRENT, magic_missile, Some(CardCaster { combatant: &c, block: &block }), None).unwrap();
        let numbers = card.caster.as_ref().unwrap();
        assert_eq!((numbers.save_dc, numbers.attack_bonus), (Some(15), Some(7)));
        assert_eq!(numbers.slots.iter().map(|s| (s.level, s.left, s.of)).collect::<Vec<_>>(), vec![(1, 3, 4), (2, 3, 3), (3, 2, 2)]);
        assert_eq!(numbers.actions, vec!["magic-missile"]);
        assert!(card.text.contains("Caster standard-caster-05: save DC 15, attack +7. Slots left: level 1 3/4"), "{}", card.text);
        assert!(card.text.contains("`bench action standard-caster-05 magic-missile` takes 1 target id"), "{}", card.text);
    }

    #[test]
    fn a_monster_caster_takes_no_slot() {
        let block = caster_block("fixtures/goblin-warrior.json");
        let c = combatant("goblin-warrior", &block);
        let err = card(RulesVintage::CURRENT, &cinder_wave(), Some(CardCaster { combatant: &c, block: &block }), Some(3)).unwrap_err();
        assert!(err.contains("--slot is for PCs only"), "{err}");
    }

    fn targets_line(card: &CastCard) -> &str {
        card.text.lines().find(|l| l.starts_with("Targets: ")).unwrap()
    }

    #[test]
    fn a_capped_spell_takes_one_to_its_cap_at_the_cast_level() {
        let srd = crate::spell::SpellBook::srd().unwrap();
        let read = |id: &str, slot: Option<u8>| targets_line(&card(RulesVintage::CURRENT, srd.get(id).unwrap(), None, slot).unwrap()).to_string();
        assert_eq!(read("bless", None), "Targets: `bench action` takes 1 to 3 target ids.");
        assert_eq!(read("bless", Some(2)), "Targets: `bench action` takes 1 to 4 target ids.");
        assert_eq!(read("cure-wounds", None), "Targets: `bench action` takes 1 target id.");
        assert_eq!(read("aid", None), "Targets: `bench action` takes 1 to 3 target ids.");
    }

    #[test]
    fn a_capped_mixed_entry_says_how_many_the_attack_hits() {
        let spell = SpellEffect::parse(serde_json::json!({
            "id": "thorn-lash", "name": "Thorn Lash", "source": "homebrew", "pasted_source": "Thorn Lash, as pasted",
            "level": 1, "casting_time": "action", "concentration": false, "target_count": 3,
            "effects": [{"attack": {"modifier": 0, "target_count": 1, "damage": []}}, {"saving_throw": {"ability": "str", "dc": 0, "half_on_success": false, "no_damage_on_success": true, "damage": []}}],
        }))
        .unwrap();
        let card = card(RulesVintage::CURRENT, &spell, None, None).unwrap();
        assert!(card.text.contains("takes 1 to 3 target ids; the attack hits the first 1."), "{}", card.text);
    }

    #[test]
    fn target_counts_read_the_effects() {
        let fx = |v: serde_json::Value| engine::ResolvedCast { effects: serde_json::from_value(v).unwrap(), target_cap: None };
        let single = fx(serde_json::json!([{"attack": {"modifier": 0, "target_count": 1, "damage": []}}]));
        assert_eq!(TargetCount::of(&single).to_string(), "takes 1 target id");
        let triple = fx(serde_json::json!([{"attack": {"modifier": 0, "target_count": 3, "damage": []}}]));
        assert_eq!(TargetCount::of(&triple).to_string(), "takes 1 to 3 target ids");
        assert!(!TargetCount::of(&triple).accepts(4) && !TargetCount::of(&triple).accepts(0));
        let none = fx(serde_json::json!([{"timed_modifier": {"bearer": "self", "change": {"add": 5}, "duration": {"rounds": 1}, "target": {"armor_class": null}}}]));
        let count = TargetCount::of(&none);
        assert_eq!(count.to_string(), "takes no target ids");
        assert!(count.accepts(0) && !count.accepts(1));
    }

    #[test]
    fn a_zone_reads_through_to_its_inner_effect_and_takes_its_roster_by_origin() {
        let fx = |v: serde_json::Value| engine::ResolvedCast { effects: serde_json::from_value(v).unwrap(), target_cap: None };
        let zone = |origin: &str| {
            fx(serde_json::json!([{"zone": {"area": {"cube": {"size": 20}}, "origin": origin, "on": ["enter"],
                "effect": {"saving_throw": {"ability": "str", "dc": 15, "half_on_success": false, "no_damage_on_success": false,
                    "damage": [{"dice": "3d6", "type": "bludgeoning"}], "on_failure": []}}}}]))
        };
        let placed = zone("target_point");
        assert!(TargetCount::of(&placed).accepts(1) && TargetCount::of(&placed).accepts(4));
        assert!(TargetCount::of(&zone("self_")).accepts(0));
        assert_eq!(rolls(&placed.effects), "save");
        assert!(has_damage(&placed.effects));
    }

    #[test]
    fn top_level_hit_point_bands_take_target_ids() {
        let bands = engine::ResolvedCast { effects: serde_json::from_value(serde_json::json!([{"hit_point_bands": {"bands": [{"max": 20, "effects": ["dies"]}]}}])).unwrap(), target_cap: None };
        assert_eq!(TargetCount::of(&bands).to_string(), "takes 1 or more target ids");
    }

    #[test]
    fn the_card_prints_each_delayed_effect_with_its_trigger_and_clock() {
        let book = crate::spell::SpellBook::srd().unwrap();
        let text = card(RulesVintage::CURRENT, book.get("acid-arrow").unwrap(), None, None).unwrap().text;
        assert!(text.contains("- then 2d4 acid at the end of the target's next turn, on a hit"), "{text}");
    }

    #[test]
    fn a_delayed_damage_line_names_every_type() {
        let entry: DelayedEffect = serde_json::from_value(serde_json::json!({
            "trigger": "hit", "effect_index": 0, "delay": "until_end_of_next_turn",
            "effect": {"damage": {"dice": "2d4", "type": "acid", "plus": [{"dice": "1d6", "type": "fire"}]}}
        }))
        .unwrap();
        let line = delayed_line(&entry);
        assert!(line.contains("2d4 acid and 1d6 fire"), "{line}");
    }
}
