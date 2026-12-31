//! Canonical stat block model shared by monsters, SRD fixtures, and the standard party.

use serde::{Deserialize, Deserializer, Serialize};
use std::collections::HashMap;

use crate::effect::{Effect, Lighting, MustSee, ReactionTrigger, Usage};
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
    /// What the text asks its user to see; absent when it asks nothing (ADR 0017). A spell the
    /// ability casts is also held to the spell's own key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub must_see: Option<MustSee>,
    /// The ability or aura is a magical effect that is not a spell, so Magic Resistance applies
    /// to its saves. Set only where the text says so.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub magical_effect: bool,
    /// A spell's effects resolved again with no `cast` step, so they are still a spell's.
    #[serde(skip)]
    #[schemars(skip)]
    pub repeats_spell: bool,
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
                Effect::RollModifier(m) if m.target.takes_turn_start() => {
                    return Err(serde::de::Error::custom(format!("{}: a roll modifier can't target turn_start or source_turn_start", entry.id)));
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
    if matches!(&*zone.effect, Effect::SavingThrow(save) if save.target_sees == Some(crate::effect::TargetSight::User)) {
        return Err("a trait aura says what a member must see of its bearer with needs_sight, not target_sees user".into());
    }
    effect.check_zones(true)?;
    effect.check_dice()?;
    effect.check_repeat_dc()?;
    effect.check_grapples()?;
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
    crate::effect::check_sight_key(entry.must_see, entry.effects.iter()).map_err(|e| E::custom(format!("{}: {e}", entry.id)))?;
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
    effect.check_summons(None).and_then(|()| effect.check_dice()).and_then(|()| effect.check_repeat_dc()).and_then(|()| effect.check_grapples()).and_then(|()| effect.check_zones(false)).and_then(|()| effect.check_breaks(false)).and_then(|()| effect.check_bands(false)).map_err(|e| E::custom(format!("{}: {e}", entry.id)))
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
mod tests;
