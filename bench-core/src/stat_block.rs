//! Canonical stat block model shared by monsters, SRD fixtures, and the standard party.

use serde::{Deserialize, Deserializer, Serialize};
use std::collections::HashMap;

use crate::effect::{Effect, Lighting, ReactionTrigger, Usage};
use crate::FastMap;

/// Ability score names.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Ability {
    Str,
    Dex,
    Con,
    Int,
    Wis,
    Cha,
}

impl Ability {
    /// Modifier for a raw ability score.
    pub fn modifier(score: i32) -> i32 {
        (score - 10).div_euclid(2)
    }
}

/// Creature size categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Size {
    Tiny,
    Small,
    Medium,
    Large,
    Huge,
    Gargantuan,
}

/// The fifteen conditions in the 2024 rules.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Condition {
    Blinded,
    Charmed,
    Deafened,
    Exhaustion,
    Frightened,
    Grappled,
    Incapacitated,
    Invisible,
    Paralyzed,
    Petrified,
    Poisoned,
    Prone,
    Restrained,
    Stunned,
    Unconscious,
}

/// Damage types.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum DamageType {
    Acid,
    Bludgeoning,
    Cold,
    Fire,
    Force,
    Lightning,
    Necrotic,
    Piercing,
    Poison,
    Psychic,
    Radiant,
    Slashing,
    Thunder,
}

/// How an unmodeled ability is resolved by default for SRD imports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DefaultResolution {
    /// No combat effect.
    Neutral,
    /// Keeps a shape-changer in its stat-block form.
    BaseForm,
    /// Skipped; report warns that numbers may change.
    Skipped,
}

/// Ability classification.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AbilityKind {
    /// Fully modeled; engine runs all effects.
    Modeled,
    /// Engine runs `effects` plus `agent_clauses` the agent resolves.
    PartlyModeled,
    /// No combat effect; text kept for reference.
    Inert,
    /// No effects; text only.
    #[default]
    Unmodeled,
}

/// Armor class entry. A creature may have several AC sources; the first is the
/// effective one unless an effect changes it.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ArmorClass {
    pub value: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

/// Hit points with average and underlying dice expression.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct HitPoints {
    pub average: i32,
    pub dice: String,
}

/// Speed value for one movement mode, such as walk or fly.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SpeedValue {
    pub feet: u32,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hover: bool,
}

/// The six ability scores.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct AbilityScores {
    pub strength: i32,
    pub dexterity: i32,
    pub constitution: i32,
    pub intelligence: i32,
    pub wisdom: i32,
    pub charisma: i32,
}

impl AbilityScores {
    pub fn score(&self, ability: Ability) -> i32 {
        match ability {
            Ability::Str => self.strength,
            Ability::Dex => self.dexterity,
            Ability::Con => self.constitution,
            Ability::Int => self.intelligence,
            Ability::Wis => self.wisdom,
            Ability::Cha => self.charisma,
        }
    }

    pub fn modifier(&self, ability: Ability) -> i32 {
        Ability::modifier(self.score(ability))
    }
}

/// Senses block.
#[derive(Debug, Clone, Default, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Senses {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub darkvision: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blindsight: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tremorsense: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub truesight: Option<u32>,
    pub passive_perception: i32,
}

/// Death save tally for a PC.
#[derive(Debug, Clone, Default, Serialize, Deserialize, schemars::JsonSchema)]
pub struct DeathSaves {
    pub successes: u8,
    pub failures: u8,
}

/// Spellcasting ability and derived numbers for a PC. Spell effects in
/// `data/spells/effects.json` carry no save DC or attack modifier of their own;
/// the caster's block supplies them.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Spellcasting {
    pub ability: Ability,
    pub save_dc: i32,
    pub attack_bonus: i32,
}

/// Intake flag for ambiguous wording or data problems.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct IntakeFlag {
    pub path: String,
    pub note: String,
}

/// One ability on a stat block: trait, action, bonus action, reaction, or
/// legendary action.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct AbilityEntry {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desc: Option<String>,
    #[serde(default)]
    pub kind: AbilityKind,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub effects: Vec<Effect>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub agent_clauses: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_resolution: Option<DefaultResolution>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<Usage>,
    /// The ability or aura is a magical effect that is not a spell, so Magic Resistance applies
    /// to its saves. Set only where the text says so.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub magical_effect: bool,
    /// On a reaction, the trigger that opens a reaction window for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trigger: Option<ReactionTrigger>,
}

impl AbilityEntry {
    /// The engine can't play all of it: it is `unmodeled` or it carries agent clauses.
    pub(crate) fn needs_resolution(&self) -> bool {
        self.kind == AbilityKind::Unmodeled || !self.agent_clauses.is_empty()
    }

    /// Flyby and Agile: the creature never provokes an Opportunity Attack by moving.
    pub fn is_no_provoke(&self) -> bool {
        self.effects.iter().any(|e| matches!(e, crate::effect::Effect::NoProvoke))
    }
}

/// A complete stat block. Monsters, SRD fixtures, and the standard party share
/// this schema.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct StatBlock {
    pub id: String,
    pub name: String,
    pub source: String,
    pub schema_version: String,
    pub size: Size,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub size_choice: Vec<Size>,
    #[serde(rename = "type")]
    pub creature_type: String,
    pub alignment: String,
    pub armor_class: Vec<ArmorClass>,
    pub hit_points: HitPoints,
    pub speeds: FastMap<String, SpeedValue>,
    pub ability_scores: AbilityScores,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub saving_throws: FastMap<Ability, i32>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub skills: HashMap<String, i32>,
    pub initiative: i32,
    pub proficiency_bonus: i32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub damage_vulnerabilities: Vec<DamageType>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub damage_resistances: Vec<DamageType>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub damage_immunities: Vec<DamageType>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub condition_immunities: Vec<Condition>,
    pub senses: Senses,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub languages: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub challenge_rating: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub xp: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lair_xp: Option<u64>,
    /// Standing traits; the only place a `roll_modifier` may appear, and only as a top-level effect.
    #[serde(default, skip_serializing_if = "Vec::is_empty", deserialize_with = "trait_entries")]
    pub traits: Vec<AbilityEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty", deserialize_with = "action_entries")]
    pub actions: Vec<AbilityEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty", deserialize_with = "action_entries")]
    pub bonus_actions: Vec<AbilityEntry>,
    /// The only list a `trigger` may appear in.
    #[serde(default, skip_serializing_if = "Vec::is_empty", deserialize_with = "reaction_entries")]
    pub reactions: Vec<AbilityEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty", deserialize_with = "action_entries")]
    pub legendary_actions: Vec<AbilityEntry>,
    #[serde(default)]
    pub legendary_uses_per_round: u32,
    // PC-only fields
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<u8>,
    /// Spell slot maxima by slot level; index 0 is 1st level.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spell_slots: Option<Vec<u32>>,
    #[serde(default)]
    pub dying: bool,
    #[serde(default)]
    pub death_saves: DeathSaves,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gear: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spellcasting: Option<Spellcasting>,
    /// Designer notes with no combat effect, such as the class a standard
    /// party archetype approximates.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pasted_source: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub intake_flags: Vec<IntakeFlag>,
}

fn trait_entries<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<AbilityEntry>, D::Error> {
    let entries = Vec::<AbilityEntry>::deserialize(deserializer)?;
    let mut resists_magic = false;
    let mut resists_failure = false;
    for entry in &entries {
        check_trigger(entry, false)?;
        for effect in &entry.effects {
            match effect {
                Effect::RollModifier(m) if m.lighting == Lighting::Unspecified => {
                    return Err(serde::de::Error::custom(format!("{}: a roll modifier can't be keyed to unspecified lighting", entry.id)));
                }
                Effect::RollModifier(m) if m.target == crate::effect::ModifierTarget::TurnStart => {
                    return Err(serde::de::Error::custom(format!("{}: a roll modifier can't target turn_start", entry.id)));
                }
                Effect::RollModifier(_) => {}
                Effect::LegendaryResistance(_) => {
                    if !matches!(entry.usage, Some(Usage::PerDay { uses: 1.., .. } | Usage::PerRest { uses: 1.., .. })) {
                        return Err(serde::de::Error::custom(format!("{}: legendary_resistance needs a per_day or per_rest usage of at least 1", entry.id)));
                    }
                    if std::mem::replace(&mut resists_failure, true) {
                        return Err(serde::de::Error::custom(format!("{}: legendary_resistance appears once per stat block", entry.id)));
                    }
                }
                Effect::MagicResistance(_) => {
                    if entry.usage.is_some() {
                        return Err(serde::de::Error::custom(format!("{}: magic_resistance takes no usage", entry.id)));
                    }
                    if std::mem::replace(&mut resists_magic, true) {
                        return Err(serde::de::Error::custom(format!("{}: magic_resistance appears once per stat block", entry.id)));
                    }
                }
                Effect::Zone(zone) => check_aura(entry, effect, zone).map_err(|e| serde::de::Error::custom(format!("{}: {e}", entry.id)))?,
                nested => {
                    nested.check_immunity(false).map_err(|e| serde::de::Error::custom(format!("{}: {e}", entry.id)))?;
                    refuse_roll_modifier(entry, nested)?;
                }
            }
        }
    }
    Ok(entries)
}

/// The rules of a zone on a trait: an always-on aura, which nothing casts (ADR 0025).
fn check_aura(entry: &AbilityEntry, effect: &Effect, zone: &crate::effect::ZoneEffect) -> Result<(), String> {
    use crate::effect::{ZoneMoment, ZoneOrigin};
    if zone.origin != ZoneOrigin::Self_ {
        return Err("a trait aura needs origin self_".into());
    }
    if zone.duration.is_some() || !zone.turns.is_empty() || zone.move_.is_some() || zone.hold.is_some() {
        return Err("a trait aura takes no duration, turns, move or hold".into());
    }
    if zone.on.contains(&ZoneMoment::Appear) {
        return Err("a trait aura has no appear moment".into());
    }
    if entry.usage.is_some() {
        return Err("a trait with an aura takes no usage".into());
    }
    if effect.holds_roll_modifier() {
        return Err("a roll modifier is a trait effect of its own".into());
    }
    if zone.effect.holds_summon() {
        return Err("a summon may not sit inside a zone".into());
    }
    if let Some(name) = effect.held_resistance() {
        return Err(format!("{name} is a trait effect of its own").into());
    }
    effect.check_zones(true)?;
    effect.check_dice()?;
    effect.check_repeat_dc()?;
    effect.check_breaks(false)?;
    effect.check_bands(false)?;
    effect.check_choices_at(Some("a zone"), &mut 0)?;
    zone.effect.check_immunity(true)
}

fn action_entries<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<AbilityEntry>, D::Error> {
    checked_entries(deserializer, false)
}

fn reaction_entries<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<AbilityEntry>, D::Error> {
    checked_entries(deserializer, true)
}

fn checked_entries<'de, D: Deserializer<'de>>(deserializer: D, reactions: bool) -> Result<Vec<AbilityEntry>, D::Error> {
    let entries = Vec::<AbilityEntry>::deserialize(deserializer)?;
    for entry in &entries {
        check_trigger(entry, reactions)?;
        let named = |e: String| <D::Error as serde::de::Error>::custom(format!("{}: {e}", entry.id));
        crate::effect::check_choices(&entry.effects).map_err(named)?;
        Effect::check_ability_immunity(&entry.effects).map_err(named)?;
        for effect in &crate::effect::variants(&entry.effects).concat() {
            refuse_roll_modifier(entry, effect)?;
        }
        refuse_cast_below_spell_level(entry)?;
    }
    Ok(entries)
}

/// Refuses a cast whose slot is below its spell's level, or a cantrip cast that names a slot:
/// the policy would never pick it. Spells the book lacks are left to the missing-spell warning.
/// An entry with no cast never opens the book: a summon template loads while the book is parsed.
fn refuse_cast_below_spell_level<E: serde::de::Error>(entry: &AbilityEntry) -> Result<(), E> {
    if casts_of(entry).is_empty() {
        return Ok(());
    }
    let Ok(book) = crate::spell::SpellBook::srd() else { return Ok(()) };
    check_cast_levels(entry, &book).map_err(E::custom)
}

/// [`check_cast_levels`] and the effect-choice rules over every ability a stat block lists.
pub fn check_block_casts(block: &StatBlock, book: &crate::spell::SpellBook) -> Result<(), String> {
    sections(block).try_for_each(|(_, entry)| check_cast_levels(entry, book))?;
    crate::choice::check_block(block, book)
}

/// Each ability with the stat block section it sits in, as the section is named in the file.
pub(crate) fn sections(block: &StatBlock) -> impl Iterator<Item = (&'static str, &AbilityEntry)> {
    [
        ("traits", &block.traits),
        ("actions", &block.actions),
        ("bonus_actions", &block.bonus_actions),
        ("reactions", &block.reactions),
        ("legendary_actions", &block.legendary_actions),
    ]
    .into_iter()
    .flat_map(|(name, list)| list.iter().map(move |entry| (name, entry)))
}

pub(crate) fn casts_of(entry: &AbilityEntry) -> Vec<crate::effect::Cast> {
    crate::effect::casts_in(&entry.effects)
}

/// The live start rules for homebrew casts (ADR 0022), on top of [`check_block_casts`]: a homebrew
/// cast sits in the section its `casting_time` names, never in `traits` or `legendary_actions`,
/// is not a `long` spell, and a leveled save or attack spell needs a `spellcasting` block.
pub fn check_live_casts(block: &StatBlock, book: &crate::spell::SpellBook) -> Result<(), String> {
    check_block_casts(block, book)?;
    for (section, entry) in sections(block) {
        for cast in casts_of(entry) {
            let Some(spell) = book.get(&cast.spell_id).filter(|s| s.is_homebrew()) else { continue };
            let time = spell.casting_time.as_str();
            let Some(home) = spell.casting_time.section() else {
                return Err(format!(
                    "{}: {} in {section} casts homebrew spell {}, whose casting time is long; a spell of a minute or more can't be cast in a fight, so remove the action and pass --pre-cast <caster>:{} to `bench start`",
                    block.id, entry.id, spell.id, spell.id
                ));
            };
            if section != home {
                return Err(format!(
                    "{}: {} in {section} casts homebrew spell {}, whose casting time is {time}; move it to {home}",
                    block.id, entry.id, spell.id
                ));
            }
            if spell.level > 0 && spell.rolls_against_targets() && block.spellcasting.is_none() {
                return Err(format!(
                    "{}: {} in {section} casts homebrew spell {}, a level {} spell with an attack or save (casting time {time}), and the stat block has no spellcasting block for its save DC and attack bonus",
                    block.id, entry.id, spell.id, spell.level
                ));
            }
        }
    }
    Ok(())
}

/// Each ability and spell id it casts that `book` lacks, as `(ability id, spell id)`.
pub fn unknown_casts(block: &StatBlock, book: &crate::spell::SpellBook) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = Vec::new();
    for (_, entry) in sections(block) {
        for cast in casts_of(entry) {
            let pair = (entry.id.clone(), cast.spell_id);
            if !book.contains(&pair.1) && !found.contains(&pair) {
                found.push(pair);
            }
        }
    }
    found
}

/// The cast-level check against `book`, so homebrew spells a `--spell` file supplies are held to it too.
pub fn check_cast_levels(entry: &AbilityEntry, book: &crate::spell::SpellBook) -> Result<(), String> {
    for cast in casts_of(entry) {
        let (Some(slot), Some(spell)) = (cast.slot_level, book.get(&cast.spell_id)) else { continue };
        if spell.level == 0 {
            return Err(format!(
                "{}: a cantrip's cast names a slot level ({} is a cantrip and takes no spell slot)",
                entry.id, cast.spell_id
            ));
        }
        if slot < spell.level {
            return Err(format!(
                "{}: a cast's slot level is below the spell's level ({} is level {}, cast with a level {slot} slot)",
                entry.id, cast.spell_id, spell.level
            ));
        }
        if spell.is_undeclared_upcast(&cast, slot) {
            return Err(format!(
                "{}: a homebrew cast's slot level is above the spell's level with upcast false ({} is level {}, cast with a level {slot} slot); set slot_level to {} or null, or set upcast true on the cast",
                entry.id, cast.spell_id, spell.level, spell.level
            ));
        }
    }
    Ok(())
}

fn check_trigger<E: serde::de::Error>(entry: &AbilityEntry, reaction: bool) -> Result<(), E> {
    if entry.trigger.is_some() && !reaction {
        return Err(E::custom(format!("{}: a trigger belongs on a reaction", entry.id)));
    }
    if matches!(entry.trigger, Some(ReactionTrigger::SpellCast { within_feet: Some(0), .. })) {
        return Err(E::custom(format!("{}: within_feet must be a positive number of feet; leave the key out when the text names no distance", entry.id)));
    }
    let hit_trigger = matches!(entry.trigger, Some(ReactionTrigger::HitByAttackRoll { .. }));
    if !hit_trigger && entry.effects.iter().any(Effect::holds_triggering_attack) {
        return Err(E::custom(format!("{}: a triggering_attack duration needs a hit trigger", entry.id)));
    }
    Ok(())
}

fn refuse_roll_modifier<E: serde::de::Error>(entry: &AbilityEntry, effect: &Effect) -> Result<(), E> {
    if effect.holds_roll_modifier() {
        return Err(E::custom(format!("{}: a roll modifier is a trait effect", entry.id)));
    }
    if let Some(name) = effect.held_resistance() {
        return Err(E::custom(format!("{}: {name} is a trait effect of its own", entry.id)));
    }
    effect.check_summons(None).and_then(|()| effect.check_dice()).and_then(|()| effect.check_repeat_dc()).and_then(|()| effect.check_zones(false)).and_then(|()| effect.check_breaks(false)).and_then(|()| effect.check_bands(false)).map_err(|e| E::custom(format!("{}: {e}", entry.id)))
}

impl StatBlock {
    /// Every cast in the stat block's abilities, at any depth.
    pub fn casts(&self) -> Vec<crate::effect::Cast> {
        sections(self).flat_map(|(_, entry)| casts_of(entry)).collect()
    }

    /// Every ability in every list: traits, actions, bonus actions, reactions, then legendary actions.
    pub fn abilities(&self) -> impl Iterator<Item = &AbilityEntry> {
        self.traits.iter().chain(&self.actions).chain(&self.bonus_actions).chain(&self.reactions).chain(&self.legendary_actions)
    }

    /// The first ability, in any list, that stops this creature provoking
    /// Opportunity Attacks.
    pub fn no_provoke_ability(&self) -> Option<&AbilityEntry> {
        self.abilities().find(|a| a.is_no_provoke())
    }

    /// The trait that gives Legendary Resistance, if any.
    pub fn legendary_resistance(&self) -> Option<&AbilityEntry> {
        self.traits.iter().find(|t| t.effects.iter().any(|e| matches!(e, crate::effect::Effect::LegendaryResistance(_))))
    }

    /// The Magic Resistance one of its traits gives, if any.
    pub fn magic_resistance(&self) -> Option<crate::effect::MagicResistance> {
        self.traits.iter().flat_map(|t| &t.effects).find_map(|e| match e {
            crate::effect::Effect::MagicResistance(m) => Some(*m),
            _ => None,
        })
    }

    /// Whether a save against magic succeeds with no roll.
    pub fn succeeds_against_magic(&self) -> bool {
        self.magic_resistance().is_some_and(|m| m.saves == crate::effect::MagicResistanceSaves::Succeed)
    }

    /// Whether an attack roll carrying `magic` misses the creature whatever it rolls.
    pub fn turns_aside(&self, magic: crate::effect::Magic) -> bool {
        magic == crate::effect::Magic::Spell && self.magic_resistance().is_some_and(|m| m.spell_attacks_miss)
    }

    /// Whether an ability, in any list, lets this creature see Invisible creatures.
    pub fn has_see_invisible(&self) -> bool {
        self.abilities().any(|a| a.effects.iter().any(|e| matches!(e, crate::effect::Effect::SeeInvisible)))
    }
}

/// Warnings for stat block JSON whose top-level timed modifiers name no `bearer`. Since engine
/// 0.1.6 such a modifier lands on the ability's target, so a self-buff written before then
/// (a reaction's AC bonus, "the creature gains...") silently moves to its target. A
/// `triggering_attack` modifier is exempt: it always lands on its reactor.
pub fn bearer_warnings(value: &serde_json::Value) -> Vec<String> {
    let mut out = Vec::new();
    for section in ["traits", "actions", "bonus_actions", "reactions", "legendary_actions"] {
        for entry in value.get(section).and_then(|v| v.as_array()).into_iter().flatten() {
            let id = entry.get("id").and_then(|v| v.as_str()).unwrap_or("?");
            for effect in entry.get("effects").and_then(|v| v.as_array()).into_iter().flatten() {
                let Some(modifier) = effect.get("timed_modifier") else { continue };
                if modifier.get("bearer").is_some() || modifier.get("duration").and_then(|d| d.as_str()) == Some("triggering_attack") {
                    continue;
                }
                out.push(format!(
                    "{section} {id}: a timed modifier with no \"bearer\" lands on the ability's target; add \"bearer\": \"self\" if it changes the creature itself, or \"bearer\": \"target\" to silence this"
                ));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_until_save_with_no_dc_outside_a_saves_on_failure_is_refused_at_load() {
        use serde_json::json;
        let load = |section: &str, effect: serde_json::Value| {
            let mut block: serde_json::Value = serde_json::from_str(crate::embedded::fixture_json("adult-black-dragon").unwrap()).unwrap();
            let entry = json!({"id": "snare", "name": "Snare", "effects": [effect]});
            block.as_object_mut().unwrap().entry(section).or_insert(json!([])).as_array_mut().unwrap().push(entry);
            serde_json::from_value::<StatBlock>(block).map(|_| ()).map_err(|e| e.to_string())
        };
        let until = |dc: serde_json::Value| json!({"until_save": {"ability": "wis", "dc": dc}});
        let bare = json!({"until_save": {"ability": "wis"}});
        let held = |duration: &serde_json::Value| json!({"condition": {"condition": "restrained", "duration": duration}});
        let slowed = |duration: &serde_json::Value, on_end: serde_json::Value| {
            json!({"timed_modifier": {"target": "armor_class", "change": {"add": -2}, "duration": duration, "on_end": on_end}})
        };
        let save = |on_failure: serde_json::Value| {
            json!({"saving_throw": {"ability": "wis", "dc": 15, "half_on_success": false, "no_damage_on_success": true, "damage": [], "on_failure": [on_failure]}})
        };
        let area = |effect: serde_json::Value| json!({"area": {"area": {"sphere": {"radius": 5}}, "origin": "target_point", "effect": effect}});
        let hit = |effect: serde_json::Value| json!({"attack": {"modifier": 5, "reach": 5, "target_count": 1,"damage": [], "on_hit": [effect]}});

        for section in ["actions", "traits", "reactions"] {
            let err = load(section, held(&bare)).unwrap_err();
            assert!(err.starts_with("snare: an until_save duration here needs a \"dc\""), "{err}");
            assert!(err.contains("on_failure"), "{err}");
        }
        for refused in [
            slowed(&bare, json!([])),
            hit(held(&bare)),
            area(held(&bare)),
            save(area(held(&bare))),
            slowed(&json!("permanent"), json!([held(&bare)])),
            save(slowed(&bare, json!([held(&bare)]))),
        ] {
            assert!(load("actions", refused.clone()).unwrap_err().contains("needs a \"dc\""), "{refused}");
        }
        for dc in [0, -1] {
            for effect in [held(&until(dc.into())), save(held(&until(dc.into()))), slowed(&json!("permanent"), json!([held(&until(dc.into()))]))] {
                let err = load("actions", effect).unwrap_err();
                assert!(err.contains(&format!("an until_save dc must be 1 or more, not {dc}")), "{err}");
            }
        }
        for accepted in [
            held(&until(12.into())),
            slowed(&json!("permanent"), json!([held(&until(12.into()))])),
            save(held(&bare)),
            save(slowed(&bare, json!([]))),
            area(save(held(&bare))),
            hit(save(held(&bare))),
        ] {
            load("actions", accepted.clone()).unwrap_or_else(|e| panic!("{accepted}: {e}"));
        }
    }

    #[test]
    fn a_summon_in_a_stat_block_ability_gets_the_loader_rules() {
        use serde_json::json;
        let base: serde_json::Value = serde_json::from_str(crate::embedded::fixture_json("adult-black-dragon").unwrap()).unwrap();
        let load = |section: &str, effect: serde_json::Value| {
            let mut block = base.clone();
            let entry = json!({"id": "call", "name": "Call", "effects": [effect]});
            block.as_object_mut().unwrap().entry(section).or_insert(json!([])).as_array_mut().unwrap().push(entry);
            serde_json::from_value::<StatBlock>(block).map(|_| ()).map_err(|e| e.to_string())
        };
        let summon = |count: serde_json::Value, template: &serde_json::Value| json!({"summon": {"count": count, "command": "free", "stat_block": template}});
        let mut template = base.clone();
        for list in ["traits", "actions", "bonus_actions", "reactions", "legendary_actions"] {
            template[list] = json!([]);
        }
        let mut unmodeled = template.clone();
        unmodeled["actions"] = json!([{"id": "gaze", "name": "Gaze", "effects": [], "agent_clauses": ["x"]}]);
        let mut formula = template.clone();
        formula["hit_points"]["average"] = json!({"calc": "10 * cast_level"});
        let hit = |effect: serde_json::Value| json!({"attack": {"modifier": 5, "reach": 5, "target_count": 1, "damage": [], "on_hit": [effect]}});

        for section in ["traits", "actions", "bonus_actions", "reactions", "legendary_actions"] {
            load(section, summon(json!(2), &template)).unwrap_or_else(|e| panic!("{section}: {e}"));
            let err = load(section, summon(json!(11), &template)).unwrap_err();
            assert!(err.starts_with("call: summon count reaches 11"), "{section}: {err}");
        }
        for (effect, expected) in [
            (summon(json!(0), &template), "never makes a creature"),
            (summon(json!(1), &unmodeled), "gaze is unmodeled or has agent_clauses"),
            (summon(json!({"calc": "cast_level"}), &template), "takes no formula"),
            (summon(json!(1), &formula), "takes no formula"),
            (summon(json!(1), &json!({"id": "x"})), "summon stat_block:"),
            (hit(summon(json!(11), &template)), "summon count reaches 11"),
        ] {
            let err = load("actions", effect).unwrap_err();
            assert!(err.starts_with("call: ") && err.contains(expected), "{expected}: {err}");
        }
    }

    #[test]
    fn a_stat_block_action_may_hold_a_concentration_tied_until_save() {
        use serde_json::json;
        let mut block: serde_json::Value = serde_json::from_str(crate::embedded::fixture_json("adult-black-dragon").unwrap()).unwrap();
        let tied = json!({"until_save": {"ability": "wis", "concentration": true}});
        let entry = json!({"id": "snare", "name": "Snare", "effects": [{"saving_throw": {"ability": "wis", "dc": 15, "half_on_success": false, "no_damage_on_success": true, "damage": [], "on_failure": [{"condition": {"condition": "paralyzed", "duration": tied}}]}}]});
        block.as_object_mut().unwrap().entry("actions").or_insert(json!([])).as_array_mut().unwrap().push(entry);
        let loaded: StatBlock = serde_json::from_value(block).unwrap();
        let text = serde_json::to_string(&loaded).unwrap();
        assert!(text.contains(r#""until_save":{"ability":"wis","concentration":true}"#), "{text}");
    }

    #[test]
    fn a_spell_entrys_effects_and_delayed_list_get_the_same_check() {
        use serde_json::json;
        let parse = |field: &str, value: serde_json::Value| {
            let mut entry = json!({"id": "snare", "name": "Snare", "level": 1,"casting_time": "action", "concentration": false, "effects": [], "source": "srd"});
            entry[field] = value;
            serde_json::from_value::<crate::spell::SpellEffect>(entry).map(|_| ()).map_err(|e| e.to_string())
        };
        let held = |duration: serde_json::Value| json!({"condition": {"condition": "restrained", "duration": duration}});
        let bare = json!({"until_save": {"ability": "wis"}});
        for (field, value) in [
            ("effects", json!([held(bare.clone())])),
            ("delayed", json!([{"delay": {"rounds": 1}, "effect": held(bare.clone())}])),
            ("delayed", json!([{"delay": bare.clone(), "effect": held(json!("permanent"))}])),
        ] {
            let err = parse(field, value).unwrap_err();
            assert!(err.contains("needs a \"dc\""), "{field}: {err}");
        }
        parse("delayed", json!([{"delay": {"rounds": 1}, "effect": held(json!({"until_save": {"ability": "wis", "dc": 13}}))}])).unwrap();
    }

    #[test]
    fn a_multiattack_cast_below_its_spell_level_fails_at_load() {
        let mut block: serde_json::Value = serde_json::from_str(crate::embedded::fixture_json("adult-black-dragon").unwrap()).unwrap();
        assert!(serde_json::from_value::<StatBlock>(block.clone()).is_ok());
        let text = block.to_string().replace(r#""slot_level":3,"spell_id":"acid-arrow""#, r#""slot_level":1,"spell_id":"acid-arrow""#);
        assert_ne!(text, block.to_string(), "the fixture's acid-arrow cast moved");
        block = serde_json::from_str(&text).unwrap();
        let err = serde_json::from_value::<StatBlock>(block).unwrap_err().to_string();
        assert!(err.starts_with("multiattack: a cast's slot level is below the spell's level (acid-arrow is level 2"), "{err}");
    }

    #[test]
    fn a_cantrip_cast_with_a_slot_level_fails_at_load() {
        let block = |slot: serde_json::Value| {
            let mut block: serde_json::Value = serde_json::from_str(crate::embedded::fixture_json("adult-black-dragon").unwrap()).unwrap();
            let bolt = serde_json::json!({"id": "bolt", "name": "Bolt", "effects": [{"cast": {"spell_id": "fire-bolt", "slot_level": slot, "upcast": false}}]});
            block["actions"].as_array_mut().unwrap().push(bolt);
            block
        };
        assert!(serde_json::from_value::<StatBlock>(block(serde_json::Value::Null)).is_ok());
        for slot in [0, 1] {
            let err = serde_json::from_value::<StatBlock>(block(slot.into())).unwrap_err().to_string();
            assert!(err.starts_with("bolt: a cantrip's cast names a slot level (fire-bolt is a cantrip"), "{err}");
        }
    }

    #[test]
    fn a_top_level_modifier_without_a_bearer_warns() {
        let block = serde_json::json!({
            "reactions": [
                {"id": "brace", "effects": [{"timed_modifier": {"target": "armor_class", "change": {"add": 2}, "duration": {"rounds": 1}}}]},
                {"id": "parry", "effects": [{"timed_modifier": {"target": "armor_class", "change": {"add": 2}, "duration": "triggering_attack"}}]},
            ],
            "actions": [
                {"id": "howl", "effects": [{"timed_modifier": {"target": "speed", "change": "double", "duration": "concentration", "bearer": "self"}}]},
                {"id": "bite", "effects": [{"attack": {"on_hit": [{"timed_modifier": {"target": "speed", "change": "halve", "duration": {"rounds": 1}}}]}}]},
            ],
        });
        let warnings = bearer_warnings(&block);
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(warnings[0].starts_with("reactions brace: "));
    }

    #[test]
    fn ability_modifier() {
        assert_eq!(Ability::modifier(10), 0);
        assert_eq!(Ability::modifier(11), 0);
        assert_eq!(Ability::modifier(12), 1);
        assert_eq!(Ability::modifier(9), -1);
    }

    #[test]
    fn round_trip_minimal_stat_block() {
        let block = StatBlock {
            id: "test-goblin".into(),
            name: "Test Goblin".into(),
            source: "test".into(),
            schema_version: "1".into(),
            size: Size::Small,
            size_choice: vec![],
            creature_type: "humanoid".into(),
            alignment: "neutral evil".into(),
            armor_class: vec![ArmorClass {
                value: 15,
                source: Some("leather armor".into()),
            }],
            hit_points: HitPoints {
                average: 7,
                dice: "2d6".into(),
            },
            speeds: {
                let mut m = FastMap::default();
                m.insert("walk".into(), SpeedValue { feet: 30, hover: false });
                m
            },
            ability_scores: AbilityScores {
                strength: 8,
                dexterity: 14,
                constitution: 10,
                intelligence: 10,
                wisdom: 8,
                charisma: 8,
            },
            saving_throws: Default::default(),
            skills: HashMap::new(),
            initiative: 2,
            proficiency_bonus: 2,
            damage_vulnerabilities: vec![],
            damage_resistances: vec![],
            damage_immunities: vec![],
            condition_immunities: vec![],
            senses: Senses {
                passive_perception: 9,
                ..Default::default()
            },
            languages: vec![],
            challenge_rating: Some(0.25),
            xp: Some(50),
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
        };
        let json = serde_json::to_string(&block).unwrap();
        let parsed: StatBlock = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.id, block.id);
        assert_eq!(parsed.ability_scores.dexterity, 14);
    }

    fn kobold_with(edit: impl FnOnce(&mut serde_json::Value)) -> Result<StatBlock, String> {
        let mut value: serde_json::Value = serde_json::from_str(crate::embedded::fixture_json("kobold-warrior").unwrap()).unwrap();
        edit(&mut value);
        serde_json::from_value(value).map_err(|e| e.to_string())
    }

    fn sunlight() -> serde_json::Value {
        serde_json::json!({"roll_modifier": {"lighting": "sunlight", "disposition": "disadvantage", "target": "attack_rolls"}})
    }

    #[test]
    fn a_roll_modifier_on_a_trait_loads() {
        let block = kobold_with(|v| v["traits"][1]["effects"] = serde_json::json!([sunlight()])).unwrap();
        assert!(matches!(block.traits[1].effects[0], Effect::RollModifier(_)));
    }

    #[test]
    fn a_roll_modifier_outside_a_trait_is_refused_at_load() {
        let refused = [
            kobold_with(|v| v["actions"][0]["effects"] = serde_json::json!([sunlight()])),
            kobold_with(|v| v["actions"][0]["effects"][0]["attack"]["on_hit"] = serde_json::json!([sunlight()])),
            kobold_with(|v| v["traits"][1]["effects"] = serde_json::json!([{"area": {"area": {"sphere": {"radius": 10}}, "origin": "target_point", "effect": sunlight(), "target_count": null}}])),
            kobold_with(|v| v["bonus_actions"] = serde_json::json!([{"id": "glare", "name": "Glare", "effects": [sunlight()]}])),
            kobold_with(|v| v["legendary_actions"] = serde_json::json!([{"id": "glare", "name": "Glare", "effects": [sunlight()]}])),
        ];
        for result in refused {
            let err = result.expect_err("refused");
            assert!(err.contains("a roll modifier is a trait effect"), "{err}");
        }
    }

    #[test]
    fn magic_resistance_is_refused_anywhere_but_once_on_a_trait_with_no_usage() {
        let effect = || serde_json::json!({"magic_resistance": {"saves": "advantage"}});
        let resist = |id: &str| serde_json::json!({"id": id, "name": id, "effects": [effect()]});
        let block = kobold_with(|v| v["traits"] = serde_json::json!([resist("a")])).unwrap();
        assert!(block.magic_resistance().is_some());
        let mut limited = resist("a");
        limited["usage"] = serde_json::json!({"per_day": {"uses": 1}});
        let refused = [
            (kobold_with(|v| v["traits"] = serde_json::json!([resist("a"), resist("b")])), "once per stat block"),
            (kobold_with(|v| v["traits"] = serde_json::json!([limited])), "takes no usage"),
            (kobold_with(|v| v["actions"][0]["effects"] = serde_json::json!([effect()])), "a trait effect of its own"),
            (kobold_with(|v| v["actions"][0]["effects"][0]["attack"]["on_hit"] = serde_json::json!([effect()])), "a trait effect of its own"),
        ];
        for (result, why) in refused {
            let err = result.expect_err("refused");
            assert!(err.contains(why), "{err}");
        }
        let spell = serde_json::json!({"id": "ward", "name": "Ward", "source": "homebrew", "pasted_source": "Ward.",
            "level": 1, "casting_time": "action", "concentration": false, "effects": [effect()]});
        let err = crate::spell::SpellEffect::parse(spell).expect_err("refused");
        assert!(err.contains("a trait effect"), "{err}");
    }

    #[test]
    fn a_zone_in_a_stat_block_is_refused_at_load() {
        let zone = serde_json::json!({"zone": {"area": {"emanation": {"radius": 10}}, "origin": "self_", "on": ["enter"],
            "effect": {"saving_throw": {"ability": "wis", "dc": 12, "half_on_success": false, "no_damage_on_success": true, "damage": []}}}});
        let err = kobold_with(|v| v["actions"][0]["effects"] = serde_json::json!([zone])).expect_err("refused");
        assert!(err.contains("a zone is only a top-level effect of a spell"), "{err}");
    }

    #[test]
    fn break_concentration_in_a_stat_block_is_allowed_only_in_a_saving_throws_on_failure() {
        let save = |on_failure: serde_json::Value, on_hit: bool| {
            if on_hit {
                serde_json::json!([{"attack": {"modifier": 5, "target_count": 1, "damage": [], "on_hit": on_failure}}])
            } else {
                serde_json::json!([{"saving_throw": {"ability": "con", "dc": 12, "half_on_success": false, "no_damage_on_success": true, "damage": [], "on_failure": on_failure}}])
            }
        };
        kobold_with(|v| v["actions"][0]["effects"] = save(serde_json::json!(["break_concentration"]), false)).expect("a failed save may break concentration");
        let top = kobold_with(|v| v["actions"][0]["effects"] = serde_json::json!(["break_concentration"])).expect_err("refused at top level");
        assert!(top.contains("break_concentration belongs in"), "{top}");
        let on_hit = kobold_with(|v| v["actions"][0]["effects"] = save(serde_json::json!(["break_concentration"]), true)).expect_err("refused in on_hit");
        assert!(on_hit.contains("break_concentration belongs in"), "{on_hit}");
    }

    #[test]
    fn a_roll_modifier_in_a_timed_modifiers_on_end_is_refused_at_load() {
        let timed = serde_json::json!([{"timed_modifier": {"target": "armor_class", "change": {"add": 1}, "duration": {"rounds": 1}, "on_end": [sunlight()]}}]);
        let refused = [
            kobold_with(|v| v["actions"][0]["effects"] = timed.clone()),
            kobold_with(|v| v["traits"][1]["effects"] = timed.clone()),
            kobold_with(|v| v["bonus_actions"] = serde_json::json!([{"id": "glare", "name": "Glare", "effects": timed.clone()}])),
        ];
        for result in refused {
            let err = result.expect_err("refused");
            assert!(err.contains("a roll modifier is a trait effect"), "{err}");
        }
    }

    #[test]
    fn a_roll_modifier_keyed_to_unspecified_is_refused_at_load() {
        for key in ["unspecified", "normal"] {
            let err = kobold_with(|v| {
                let mut m = sunlight();
                m["roll_modifier"]["lighting"] = key.into();
                v["traits"][1]["effects"] = serde_json::json!([m]);
            })
            .expect_err("refused");
            assert!(err.contains("can't be keyed to unspecified lighting"), "{err}");
        }
    }

    fn parry() -> serde_json::Value {
        serde_json::json!({
            "id": "parry", "name": "Parry", "kind": "modeled",
            "trigger": {"hit_by_attack_roll": {"attack": "melee"}},
            "effects": [{"timed_modifier": {"target": "armor_class", "change": {"add": 2}, "duration": "triggering_attack"}}]
        })
    }

    #[test]
    fn a_hit_trigger_on_a_reaction_loads_and_round_trips() {
        let block = kobold_with(|v| v["reactions"] = serde_json::json!([parry()])).unwrap();
        let trigger = block.reactions[0].trigger.expect("trigger");
        assert_eq!(trigger, ReactionTrigger::HitByAttackRoll { attack: crate::effect::AttackFilter::Melee });
        let value = serde_json::to_value(&block.reactions[0]).unwrap();
        assert_eq!(value["trigger"], parry()["trigger"]);
        assert_eq!(value["effects"][0]["timed_modifier"]["duration"], "triggering_attack");
        assert!(serde_json::to_value(&block.actions[0]).unwrap().get("trigger").is_none());
    }

    #[test]
    fn a_trigger_outside_reactions_is_refused_at_load() {
        let refused = [
            kobold_with(|v| v["actions"] = serde_json::json!([parry()])),
            kobold_with(|v| v["bonus_actions"] = serde_json::json!([parry()])),
            kobold_with(|v| v["legendary_actions"] = serde_json::json!([parry()])),
            kobold_with(|v| v["traits"] = serde_json::json!([parry()])),
        ];
        for result in refused {
            let err = result.expect_err("refused");
            assert!(err.contains("a trigger belongs on a reaction"), "{err}");
        }
    }

    #[test]
    fn a_spell_cast_trigger_loads_on_a_reaction_and_is_refused_elsewhere() {
        let counter = || {
            serde_json::json!({
                "id": "counterspell", "name": "Counterspell", "kind": "modeled",
                "trigger": {"spell_cast": {"caster": "enemy"}},
                "effects": [{"counter_spell": {"dc": 0}}]
            })
        };
        let block = kobold_with(|v| v["reactions"] = serde_json::json!([counter()])).unwrap();
        assert_eq!(block.reactions[0].trigger, Some(ReactionTrigger::enemy_spell_cast()));
        assert_eq!(serde_json::to_value(&block.reactions[0]).unwrap()["trigger"], counter()["trigger"]);
        let err = kobold_with(|v| v["actions"] = serde_json::json!([counter()])).expect_err("refused");
        assert!(err.contains("a trigger belongs on a reaction"), "{err}");
    }

    #[test]
    fn a_spell_cast_trigger_reads_within_feet_and_refuses_zero() {
        let counter = |within: serde_json::Value| {
            serde_json::json!({
                "id": "ward", "name": "Ward", "kind": "modeled",
                "trigger": {"spell_cast": {"caster": "enemy", "within_feet": within}},
                "effects": [{"counter_spell": {"dc": 0}}]
            })
        };
        for feet in [5u32, 60] {
            let block = kobold_with(|v| v["reactions"] = serde_json::json!([counter(feet.into())])).unwrap();
            assert_eq!(block.reactions[0].trigger, Some(ReactionTrigger::SpellCast { caster: crate::effect::SpellCaster::Enemy, within_feet: Some(feet) }));
            assert_eq!(serde_json::to_value(&block.reactions[0]).unwrap()["trigger"], counter(feet.into())["trigger"]);
        }
        for bad in [serde_json::json!(0), serde_json::json!(-5), serde_json::json!(2.5)] {
            assert!(kobold_with(|v| v["reactions"] = serde_json::json!([counter(bad)])).is_err());
        }
        let err = kobold_with(|v| v["reactions"] = serde_json::json!([counter(0.into())])).expect_err("refused");
        assert!(err.contains("within_feet must be a positive number of feet"), "{err}");
    }

    #[test]
    fn a_triggering_attack_duration_without_a_hit_trigger_is_refused_at_load() {
        let untriggered = || {
            let mut p = parry();
            p.as_object_mut().unwrap().remove("trigger");
            p
        };
        let nested = serde_json::json!({"id": "slam", "name": "Slam", "effects": [{"attack": {
            "modifier": 4, "reach": 5, "range": null, "target_count": 1, "damage": [],
            "on_hit": [{"condition": {"condition": "prone", "duration": "triggering_attack"}}]}}]});
        let refused = [
            kobold_with(|v| v["reactions"] = serde_json::json!([untriggered()])),
            kobold_with(|v| v["actions"] = serde_json::json!([untriggered()])),
            kobold_with(|v| v["actions"] = serde_json::json!([nested])),
        ];
        for result in refused {
            let err = result.expect_err("refused");
            assert!(err.contains("a triggering_attack duration needs a hit trigger"), "{err}");
        }
    }

    #[test]
    fn every_fixture_and_party_stat_block_loads() {
        for (path, text) in crate::embedded::fixtures().iter().chain(crate::embedded::standard_party_json().collect::<Vec<_>>().iter()) {
            serde_json::from_str::<StatBlock>(text).unwrap_or_else(|e| panic!("{path}: {e}"));
        }
    }
}
