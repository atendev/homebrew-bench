//! Closed effect vocabulary for modeled and partly-modeled abilities.

use crate::rules_vintage::RulesVintage;
use serde::{Deserialize, Serialize};

use crate::stat_block::{Ability, Condition, DamageType};

/// The trigger on a reaction entry that makes the engine open a reaction window
/// (ADR 0018). The Opportunity Attack is not a variant: every creature has it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReactionTrigger {
    /// The creature is hit by an attack roll the filter matches (Shield, Parry).
    HitByAttackRoll { attack: AttackFilter },
    /// A leveled spell is about to be cast (Counterspell). The cast is held before its slot,
    /// usage and effects resolve (ADR 0019). `within_feet` is the caster-to-reactor distance the
    /// text names, read through ADR 0017: 5 or less needs the two engaged, longer reads as anywhere,
    /// and absent reaches the whole encounter. The loader refuses 0.
    SpellCast {
        caster: SpellCaster,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        within_feet: Option<u32>,
    },
}

impl ReactionTrigger {
    /// A spell-cast trigger on enemy casts with no distance filter.
    pub const fn enemy_spell_cast() -> Self {
        ReactionTrigger::SpellCast { caster: SpellCaster::Enemy, within_feet: None }
    }
}

/// Whose casts a spell-cast trigger answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SpellCaster {
    /// A creature on another side than the reactor.
    Enemy,
}

/// Which attack rolls a hit trigger answers. A melee attack is one with no range, so a thrown
/// weapon matches `Ranged`. The readings of "ranged" differ on purpose:
/// - This filter, the Opportunity Attack default (`engine::is_melee_attack`) and the batch
///   policy's `needs_engaged` and `has_ranged_attack` ask whether an attack *can* be made at
///   range, from `range` alone: a thrown weapon can, so it never forces a move in.
/// - The close-combat rule asks whether one roll *is* ranged, through `Attack::is_ranged`: a
///   thrown weapon is melee at an engaged target and ranged at any other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AttackFilter {
    Any,
    Melee,
    Ranged,
    /// An attack roll that no spell makes: a weapon, an unarmed strike or a natural attack.
    Weapon,
    /// A weapon attack that is a melee roll against its target (a dagger at an engaged target,
    /// an unarmed strike, a claw), not one thrown from range.
    MeleeWeapon,
}

impl AttackFilter {
    /// Whether an attack roll made with `attack` matches the filter.
    pub fn matches(self, attack: &Attack) -> bool {
        self.matches_roll(attack, false, attack.reach.is_some())
    }

    /// Whether the attack roll matches, knowing what the roll is: `by_spell` when a spell makes
    /// it (Fire Bolt, Shocking Grasp), and `engaged` when the target is within 5 feet. Only
    /// `weapon` and `melee_weapon` read them; `melee_weapon` reads the roll as the close-combat
    /// rule does (`Attack::is_ranged`), so a thrown dagger at range matches `weapon` only.
    pub fn matches_roll(self, attack: &Attack, by_spell: bool, engaged: bool) -> bool {
        match self {
            AttackFilter::Any => true,
            AttackFilter::Melee => attack.range.is_none(),
            AttackFilter::Ranged => attack.range.is_some(),
            AttackFilter::Weapon => !by_spell,
            AttackFilter::MeleeWeapon => !by_spell && !attack.is_ranged(engaged),
        }
    }
}

/// Passive triggers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PassiveTrigger {
    Initiative,
    PerceptionCheck,
    SavesAgainstMagic,
    D20TestAdvantage,
    DamageDealt,
    DeathSavingThrow,
}

/// Usage limit for an ability.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Usage {
    /// Unlimited uses.
    AtWill,
    /// Recharge on a d6 roll of "N-6" or "N" for N in 2 to 6 (default 5-6). Optional
    /// group id shared across abilities, such as metallic dragon breath weapons.
    Recharge {
        #[serde(default = "default_recharge_dice", deserialize_with = "deserialize_recharge_dice")]
        dice: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        group: Option<String>,
    },
    /// Fixed uses per day. Optional group id shared across abilities, which then
    /// draw on one pool, such as the two halves of Protective Magic.
    PerDay {
        uses: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        group: Option<String>,
    },
    /// Uses per short or long rest.
    PerRest { rest: RestLength, uses: u32 },
    /// Recharges at the start of the creature's next turn.
    CooldownUntilNextTurn,
}

/// Count and die size of an `NdM` dice expression, the only form the engine rolls.
pub fn parse_dice(expr: &str) -> Option<(u32, u32)> {
    let (count, sides) = expr.split_once('d')?;
    match (count.parse::<u32>(), sides.parse::<u32>()) {
        (Ok(count), Ok(sides)) if count > 0 && sides > 0 => Some((count, sides)),
        _ => None,
    }
}

fn default_recharge_dice() -> String {
    "5-6".into()
}

/// Lowest d6 roll that recharges an ability, from "N-6" or "N" with N in 2 to 6.
pub fn recharge_minimum(dice: &str) -> Option<u32> {
    let digits = dice.strip_suffix("-6").unwrap_or(dice);
    match digits.parse::<u32>() {
        Ok(n) if (2..=6).contains(&n) && digits.len() == 1 => Some(n),
        _ => None,
    }
}

fn deserialize_recharge_dice<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let dice = String::deserialize(deserializer)?;
    if recharge_minimum(&dice).is_none() {
        return Err(serde::de::Error::custom(format!(
            "recharge dice '{dice}' must be 'N-6' or 'N' for N in 2 to 6"
        )));
    }
    Ok(dice)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RestLength {
    Short,
    Long,
}

/// Area-of-effect shape.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Area {
    Cone { size: u32 },
    Line { length: u32, width: u32 },
    Emanation { radius: u32 },
    Sphere { radius: u32 },
    Cube { size: u32 },
    Cylinder { radius: u32, height: u32 },
}

impl Area {
    /// The size in feet the area classes read: a cone's or cube's size, a line's length, else a radius.
    pub fn feet(&self) -> u32 {
        match self {
            Area::Cone { size } | Area::Cube { size } => *size,
            Area::Line { length, .. } => *length,
            Area::Emanation { radius } | Area::Sphere { radius } | Area::Cylinder { radius, .. } => *radius,
        }
    }

    /// How many creatures an area of this size holds in a melee: small 2, medium 3, large 4.
    pub fn size_class_count(&self) -> usize {
        let (small, medium) = match self {
            Area::Cone { .. } => (15, 30),
            Area::Line { .. } => (30, 90),
            Area::Emanation { .. } | Area::Sphere { .. } | Area::Cylinder { .. } | Area::Cube { .. } => (10, 20),
        };
        match self.feet() {
            f if f <= small => 2,
            f if f <= medium => 3,
            _ => 4,
        }
    }
}

/// The encounter's lighting, and the lighting a roll modifier needs.
/// `unspecified` (formerly `normal`) means no lighting was stated and turns on no roll modifier.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Lighting {
    #[default]
    #[serde(alias = "normal")]
    Unspecified,
    DimLight,
    BrightLight,
    Sunlight,
    Darkness,
}

impl Lighting {
    /// Whether an encounter lit like `self` meets a roll modifier keyed to `required`.
    /// Sunlight is Bright Light, and `darkness` meets a `dim_light` key too (a trait that needs Dim Light
    /// or worse); `unspecified` meets nothing.
    pub fn meets(self, required: Lighting) -> bool {
        match (self, required) {
            (Lighting::Sunlight, Lighting::BrightLight) => true,
            (Lighting::Darkness, Lighting::DimLight) => true,
            (Lighting::Unspecified, _) => false,
            _ => self == required,
        }
    }

    /// Whether no lighting was stated.
    pub fn is_unspecified(&self) -> bool {
        *self == Lighting::Unspecified
    }

    /// The snake_case spelling used by flags, state files and override paths.
    pub fn as_str(self) -> &'static str {
        match self {
            Lighting::Unspecified => "unspecified",
            Lighting::DimLight => "dim_light",
            Lighting::BrightLight => "bright_light",
            Lighting::Sunlight => "sunlight",
            Lighting::Darkness => "darkness",
        }
    }
}

/// Advantage/neutral/disadvantage state.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RollDisposition {
    #[default]
    Normal,
    Advantage,
    Disadvantage,
}

/// Attack effect.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Attack {
    pub modifier: i32,
    pub reach: Option<u32>,
    pub range: Option<(u32, u32)>,
    pub target_count: u32,
    pub damage: Vec<Damage>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_hit: Vec<Effect>,
}

impl Attack {
    /// The attack roll is a ranged attack for the close-combat rule (PHB p. 25): it has a range,
    /// and either no reach or a target that isn't within 5 feet (`target_within`, engaged). A
    /// thrown weapon has both: at an engaged target it is a melee attack, at any other a ranged one.
    pub fn is_ranged(&self, target_within: bool) -> bool {
        self.range.is_some() && (self.reach.is_none() || !target_within)
    }
}

/// Saving-throw effect with its success semantics.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SavingThrow {
    pub ability: Ability,
    pub dc: i32,
    pub half_on_success: bool,
    pub no_damage_on_success: bool,
    /// Unused by the engine and refused when written: a repeat save is a direct `until_save` duration on
    /// an `on_failure` element (ADR 0005). Kept so the 124 fixtures that spell it `null` still parse.
    pub repeat_save: Option<RepeatSave>,
    /// Unused by the engine and refused when written: a failure count is `save_count`. Kept so the
    /// fixtures that spell it `null` still parse.
    pub two_stage: Option<TwoStage>,
    #[serde(default)]
    pub immunity_after_success: bool,
    /// Unused by the engine and refused when written: a Hit Point threshold is `hit_point_bands`.
    pub hp_gate: Option<u32>,
    pub creature_type_gate: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub creature_type_exclude: Option<Vec<String>>,
    /// A condition the target must already have when the save resolves; a creature without it is
    /// skipped with no roll.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_has: Option<TargetRequirement>,
    /// What the target must see (ADR 0017); a creature that can't is skipped with no roll.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_sees: Option<TargetSight>,
    /// When the target rolls this save with Advantage. Its repeat save never does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub advantage: Option<SaveAdvantage>,
    pub damage: Vec<Damage>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_failure: Vec<Effect>,
    /// Repeat-save damage (ADR 0032): dealt once to the bearer each time its repeat save fails, at the
    /// repeat-save moment, after the group's save has been rolled. It needs a direct `until_save` element
    /// in `on_failure` with no `dc` of its own, all of one save ability and one `source_ability`, and is
    /// read from the `RepeatSaves` rules vintage on. An upcast `extra_dice` reaches it when the die size matches.
    #[serde(default, skip_serializing_if = "Vec::is_empty", deserialize_with = "non_empty_repeat_damage")]
    pub repeat_damage: Vec<Damage>,
    /// A failure count (ADR 0005): the repeat saves of the group this save lands are tallied, and when
    /// the failures reach `failures` the group ends and `conditions` land. It needs the same one repeat-save
    /// group as `repeat_damage`, and is read from the `RepeatSaves` rules vintage on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub save_count: Option<SaveCount>,
}

/// A saving throw's `advantage`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SaveAdvantage {
    /// "If you or your allies are fighting it": the target is on another side than the caster.
    Fighting,
}

/// A saving throw's `target_sees`. An Unconscious creature, or one down at 0 Hit Points, never
/// sees here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TargetSight {
    /// The creature the save comes from: "each creature that can see the ghost".
    User,
    /// Only that it can see at all: "each creature who can see the pattern".
    Effect,
}

/// A saving throw's `target_has`. Paralyzed, Petrified, Stunned and Unconscious count as
/// Incapacitated, Unconscious counts as Prone, and a creature down at 0 Hit Points counts as
/// Unconscious (ADR 0005).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TargetRequirement {
    /// One is enough.
    #[serde(deserialize_with = "distinct_conditions")]
    pub any_of: Vec<Condition>,
    /// The condition must have been applied by the creature using the ability.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub from_actor: bool,
}

impl TargetRequirement {
    /// The conditions as text: "Frightened", "Grappled or Restrained".
    pub fn conditions(&self) -> String {
        self.any_of.iter().map(|c| format!("{c:?}")).collect::<Vec<_>>().join(" or ")
    }
}

fn distinct_conditions<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Vec<Condition>, D::Error> {
    let conditions = Vec::<Condition>::deserialize(deserializer)?;
    if conditions.is_empty() {
        return Err(serde::de::Error::custom("target_has needs at least one condition"));
    }
    if conditions.iter().enumerate().any(|(i, c)| conditions[..i].contains(c)) {
        return Err(serde::de::Error::custom("target_has lists a condition twice"));
    }
    Ok(conditions)
}

/// What a save's failed repeat saves add up to (ADR 0005).
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SaveCount {
    /// Repeat saves passed before the group ends; the landing save never counts, since a success applies nothing.
    #[serde(default = "one")]
    pub successes: u32,
    /// Failed saves, the landing failure included, that turn the group into `conditions`.
    pub failures: u32,
    /// The conditions that land on the bearer when the failures reach the count, with their written durations.
    #[serde(deserialize_with = "non_empty_conditions")]
    pub conditions: Vec<ConditionEffect>,
}

fn one() -> u32 {
    1
}

fn non_empty_conditions<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Vec<ConditionEffect>, D::Error> {
    let conditions = Vec::<ConditionEffect>::deserialize(deserializer)?;
    if conditions.is_empty() {
        return Err(serde::de::Error::custom("save_count needs at least one condition"));
    }
    Ok(conditions)
}

fn non_empty_repeat_damage<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Vec<Damage>, D::Error> {
    let damage = Vec::<Damage>::deserialize(deserializer)?;
    if damage.is_empty() {
        return Err(serde::de::Error::custom("repeat_damage needs at least one damage entry; leave the key out for none"));
    }
    Ok(damage)
}

impl SavingThrow {
    /// Whether this save applies to a creature of `creature_type`. `creature_type_gate` is an allow
    /// list (the whole type, case ignored); `creature_type_exclude` is a deny list that matches any
    /// whole word of the type, so "swarm of tiny undead" is Undead. Absent lists reach everyone. The
    /// planner and the engine both ask this, so a plan never names a target the cast would skip.
    pub fn reaches(&self, creature_type: &str) -> bool {
        let allowed = self.creature_type_gate.as_ref().map_or(true, |gate| gate.iter().any(|t| t.eq_ignore_ascii_case(creature_type)));
        let excluded = self.creature_type_exclude.as_ref().is_some_and(|ban| names_a_type_word(ban, creature_type));
        allowed && !excluded
    }
}

impl SavingThrow {
    /// The save ability and `source_ability` of the direct `until_save` elements of `on_failure` that
    /// take this save's DC: the one repeat-save group `repeat_damage` rides on. Refuses a save that has
    /// none, or whose elements mix abilities, lack a `source_ability` or mix them.
    pub fn repeat_group(&self) -> Result<(Ability, &str), String> {
        self.group_for("repeat_damage")
    }

    /// `repeat_group`, with errors that name the `key` that needs the group.
    fn group_for(&self, key: &str) -> Result<(Ability, &str), String> {
        let mut found: Vec<(Ability, Option<&str>)> = Vec::new();
        for effect in &self.on_failure {
            let (duration, source_ability) = match effect {
                Effect::Condition(c) => (&c.duration, c.source_ability.as_deref()),
                Effect::TimedModifier(m) => (&m.duration, m.source_ability.as_deref()),
                _ => continue,
            };
            if let Duration::UntilSave { ability, dc, .. } = duration {
                if dc.is_some() {
                    return Err(format!("{key} needs its until_save elements to take the save's DC; drop the dc written on them"));
                }
                found.push((*ability, source_ability));
            }
        }
        let Some(&(ability, Some(name))) = found.first().filter(|(_, name)| *name != Some("")) else {
            return Err(if found.is_empty() {
                format!("{key} needs a direct until_save condition or timed_modifier in the same on_failure, so there is a repeat save to ride on")
            } else {
                format!("{key} needs a source_ability on its until_save elements, so one repeat save covers them")
            });
        };
        if found.iter().any(|&(a, n)| a != ability || n != Some(name)) {
            return Err(format!("{key} needs every until_save element of the same on_failure to use one save ability and one source_ability"));
        }
        Ok((ability, name))
    }

    /// Refuses `repeat_damage` with no repeat-save group to ride on, and a written `repeat_save`,
    /// `two_stage` or `hp_gate`.
    fn check_repeat_damage(&self) -> Result<(), String> {
        if self.hp_gate.is_some() {
            return Err("hp_gate is not read; use a hit_point_bands effect".into());
        }
        if self.repeat_save.is_some() {
            return Err("repeat_save is not read; use an until_save duration on an on_failure element".into());
        }
        if self.two_stage.is_some() {
            return Err("two_stage is not read; use save_count for a failure count".into());
        }
        self.check_damage_triggers()?;
        if let Some(count) = &self.save_count {
            self.check_save_count(count)?;
        }
        if self.repeat_damage.is_empty() {
            return Ok(());
        }
        self.repeat_group().map(|_| ())
    }

    /// The direct `until_save` elements of `on_failure`: duration and `source_ability`.
    fn until_saves(&self) -> impl Iterator<Item = (&Duration, Option<&str>)> {
        self.on_failure.iter().filter_map(|effect| match effect {
            Effect::Condition(c) => Some((&c.duration, c.source_ability.as_deref())),
            Effect::TimedModifier(m) => Some((&m.duration, m.source_ability.as_deref())),
            _ => None,
        }).filter(|(duration, _)| matches!(duration, Duration::UntilSave { .. }))
    }

    /// Whether `on_failure` directly lands an instance whose repeat save damage triggers.
    pub(crate) fn lands_damage_trigger(&self) -> bool {
        self.until_saves().any(|(duration, _)| duration.saves_on_damage())
    }

    /// Refuses `on_damage` beside `repeat_damage` or `save_count`, and elements of one repeat-save
    /// group that differ in `on_damage` or `turn_end`.
    fn check_damage_triggers(&self) -> Result<(), String> {
        if self.lands_damage_trigger() && (!self.repeat_damage.is_empty() || self.save_count.is_some()) {
            return Err("on_damage may not sit on a save with repeat_damage or save_count".into());
        }
        let mut seen: Vec<(&str, Ability, Option<OnDamage>, bool)> = Vec::new();
        for (duration, source_ability) in self.until_saves() {
            let (&Duration::UntilSave { ability, on_damage, turn_end, .. }, Some(name)) = (duration, source_ability) else { continue };
            if seen.iter().any(|&(n, a, d, t)| n == name && a == ability && (d, t) != (on_damage, turn_end)) {
                return Err(format!("the until_save elements of {name} share one repeat save, so they need the same on_damage and turn_end"));
            }
            seen.push((name, ability, on_damage, turn_end));
        }
        Ok(())
    }

    /// Refuses a `save_count` with no repeat-save group to ride on, a count that says nothing a plain
    /// condition does not (`failures` is the landing failure, so 1 means \"on landing\"), and a listed
    /// condition that ends on a save or reads the save's DC outside it.
    fn check_save_count(&self, count: &SaveCount) -> Result<(), String> {
        self.group_for("save_count")?;
        if count.failures < 2 {
            return Err("save_count failures counts the landing failure, so it needs 2 or more; a count of 1 is a condition on_failure".into());
        }
        if count.successes < 1 {
            return Err("save_count successes needs 1 or more".into());
        }
        for condition in &count.conditions {
            if matches!(condition.duration, Duration::UntilSave { .. }) {
                return Err("a save_count condition cannot end on until_save: it lands after the group's saves are over".into());
            }
            Effect::Condition(condition.clone()).check_repeat_dc()?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RepeatSave {
    pub ability: Ability,
    pub frequency: String,
    pub ends_on_success: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct TwoStage {
    pub first_ability: Ability,
    pub second_ability: Ability,
}

/// Damage instance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Damage {
    pub dice: String,
    #[serde(rename = "type")]
    pub damage_type: DamageType,
    #[serde(default)]
    pub modifier: i32,
    #[serde(default)]
    pub magical: bool,
    /// The entry applies only while the target has this condition.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub if_target: Option<Condition>,
    /// With `if_target`, the condition must have been applied by the damaging creature ("Grappled by the mimic").
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub if_target_from_actor: bool,
}

/// The `damage` effect: one damage event per target, whatever it holds.
#[derive(Debug, Clone, Serialize, schemars::JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct DamageEffect {
    #[serde(flatten)]
    pub first: Damage,
    /// The event's further entries, each adjusted for its own type (the Slaying Bow's radiant).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plus: Vec<Damage>,
}

// serde cannot refuse unknown keys across `flatten`, so the effect reads through a flat copy.
impl<'de> Deserialize<'de> for DamageEffect {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Keys {
            dice: String,
            #[serde(rename = "type")]
            damage_type: DamageType,
            #[serde(default)]
            modifier: i32,
            #[serde(default)]
            magical: bool,
            if_target: Option<Condition>,
            #[serde(default)]
            if_target_from_actor: bool,
            #[serde(default)]
            plus: Vec<Damage>,
        }
        let Keys { dice, damage_type, modifier, magical, if_target, if_target_from_actor, plus } = Keys::deserialize(deserializer)?;
        Ok(Self { first: Damage { dice, damage_type, modifier, magical, if_target, if_target_from_actor }, plus })
    }
}

impl DamageEffect {
    pub fn entries(&self) -> impl Iterator<Item = &Damage> {
        std::iter::once(&self.first).chain(&self.plus)
    }
}

/// Apply a condition.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ConditionEffect {
    pub condition: Condition,
    pub duration: Duration,
    /// The condition ends when the creature takes damage, as with Sleep.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ends_on_damage: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_ability: Option<String>,
    /// The bearer can spend its action on a check to end this condition (Black Tentacles,
    /// Entangle). It ends only this instance, and the action ends only the bearer's own condition.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub escape: Option<Escape>,
    /// Modifiers that apply only when this condition lands and end with it (Stinking Cloud's
    /// Poisoned takes `actions none`). They land on the same creature, so a creature immune to
    /// the condition gets none of them.
    #[serde(default, rename = "while", skip_serializing_if = "Vec::is_empty")]
    pub while_: Vec<WhileModifier>,
}

/// A timed modifier tied to a condition's life: it has no duration of its own and applies
/// while the creature carries the condition that listed it.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct WhileModifier {
    pub target: ModifierTarget,
    pub change: ModifierChange,
}

/// How a creature ends its own condition by spending its action on a check (ADR 0005).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Escape {
    pub check: EscapeCheck,
    pub dc: EscapeDc,
    /// The check is rolled with Disadvantage (the mimic's grapple).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub disadvantage: bool,
}

/// The Grappled condition as an attack or a failed save lands it (ADR 0005): only in an attack's
/// `on_hit` or a saving throw's `on_failure`.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Grapple {
    /// The DC of the escape check, 1 or more. The check is the better of Athletics and Acrobatics.
    pub escape_dc: i32,
    /// A larger creature is not grappled. Absent means any size.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_size: Option<crate::stat_block::Size>,
    /// How many creatures this ability of this creature can hold at once, 1 or more.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holds: Option<u32>,
    /// Conditions that last until the grapple ends.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub also: Vec<Condition>,
    /// Checks made to escape have Disadvantage.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub escape_disadvantage: bool,
    /// Damage the held creature takes once a turn while the grapple lasts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub each_turn: Option<EachTurn>,
    /// The held creature moves with its grappler.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub carries: bool,
}

/// One damage event on a held creature, once a turn.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EachTurn {
    pub at: TickAt,
    pub damage: Vec<Damage>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TickAt {
    /// The start of the grappler's turn.
    SourceTurnStart,
    /// The end of the grappler's turn.
    SourceTurnEnd,
    /// The start of the held creature's turn.
    OwnTurnStart,
}

impl Grapple {
    /// What lands: Grappled with its escape, then each condition in `also`.
    pub(crate) fn conditions(&self) -> impl Iterator<Item = ConditionEffect> + '_ {
        let escape = Escape { check: EscapeCheck::Best, dc: EscapeDc::Fixed(self.escape_dc), disadvantage: self.escape_disadvantage };
        std::iter::once((Condition::Grappled, Some(escape))).chain(self.also.iter().map(|c| (*c, None))).map(|(condition, escape)| ConditionEffect {
            condition,
            duration: Duration::Permanent,
            ends_on_damage: false,
            source_ability: None,
            escape,
            while_: Vec::new(),
        })
    }

    fn check(&self) -> Result<(), String> {
        if self.escape_dc < 1 {
            return Err("a grapple's escape_dc must be 1 or more".into());
        }
        if self.holds == Some(0) {
            return Err("a grapple's holds must be 1 or more".into());
        }
        if self.also.iter().enumerate().any(|(i, c)| *c == Condition::Grappled || self.also[..i].contains(c)) {
            return Err("a grapple's also takes each condition once and never grappled".into());
        }
        if let Some(each_turn) = &self.each_turn {
            if each_turn.damage.is_empty() {
                return Err("a grapple's each_turn needs damage".into());
            }
            if let Some(d) = each_turn.damage.iter().find(|d| parse_dice(&d.dice).is_none()) {
                return Err(format!("a grapple's each_turn has an invalid dice expression {}", d.dice));
            }
        }
        Ok(())
    }
}

fn check_escape_dc(escape: Option<Escape>, under_save: bool) -> Result<(), String> {
    match escape {
        Some(Escape { dc: EscapeDc::Spell, .. }) if !under_save => Err("an escape with dc spell needs a saving throw's on_failure to take its DC".into()),
        Some(Escape { dc: EscapeDc::Fixed(dc), .. }) if dc < 1 => Err("an escape dc must be 1 or more".into()),
        _ => Ok(()),
    }
}

/// The check an escape rolls. It uses the stat block's `skills` entry (`athletics`,
/// `acrobatics`) if it has one, else the raw ability modifier; `best` takes the higher.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EscapeCheck {
    StrengthAthletics,
    DexterityAcrobatics,
    /// The Study action's check against an illusion: the `investigation` entry, else Intelligence.
    IntelligenceInvestigation,
    Best,
}

/// The DC an escape check must meet. `spell` takes the DC of the saving throw whose
/// `on_failure` applies the condition or modifier, and the engine stores it as `fixed` on the instance;
/// anywhere else the entry is refused at load.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EscapeDc {
    Spell,
    Fixed(i32),
}

/// Duration for timed modifiers and conditions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Duration {
    Rounds(u32),
    Minutes(u32),
    Hours(u32),
    Days(u32),
    /// Ends when the bearer succeeds on a repeat save at the start of its turn (ADR 0005).
    /// With no `dc`, a condition or timed modifier that is a direct element of a saving
    /// throw's `on_failure` takes that save's DC; anywhere else the entry is refused at
    /// load. A written `dc` must be 1 or more. Read from the `RepeatSaves` rules vintage on. With
    /// `concentration`, the instance also ends when its source's concentration ends, so one
    /// effect can end on a successful save or on concentration loss, whichever comes first
    /// (Hold Person). Only an entry with `concentration: true` may use it. The flag is not part
    /// of the key that makes instances share one roll.
    UntilSave {
        ability: Ability,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        dc: Option<i32>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        concentration: bool,
        /// The repeat save also rolls each time the bearer takes damage, from the
        /// `DamageRepeatSaves` rules vintage on (ADR 0005). Refused with `ends_on_damage`, or on a
        /// save with `repeat_damage` or `save_count`; the elements of one group may not differ.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        on_damage: Option<OnDamage>,
        /// `false` leaves only the damage trigger, so it needs `on_damage`.
        #[serde(default = "turn_end_default", skip_serializing_if = "is_turn_end_default")]
        turn_end: bool,
    },
    Concentration,
    Instant,
    Permanent,
    /// Ends once the attack that opened the reaction window has resolved (Parry).
    /// Only an entry with a hit trigger may use it.
    TriggeringAttack,
    /// Lasts until the end of the bearer's next turn; a turn under way when it is applied
    /// does not count (Haste's lethargy). The engine turns it into `until_end_of_turn` when
    /// that next turn starts.
    UntilEndOfNextTurn,
    /// Ends when the bearer's current turn ends.
    UntilEndOfTurn,
    /// Ends when the bearer's next turn starts, or when its slot is skipped; a turn under way
    /// when it is applied does not count. On a bearer outside the initiative order it ends once
    /// one round has passed (ADR 0005).
    UntilStartOfNextTurn,
    /// Lasts until the end of the effect's source's next turn; a source turn under way when it
    /// is applied does not count. The engine turns it into `until_end_of_source_turn` when the
    /// source's next turn starts. With no source, or one outside the initiative order, it ends
    /// once one round has passed (ADR 0005).
    UntilEndOfSourceNextTurn,
    /// Ends when the effect's source's current turn ends ("until the end of your turn" said of
    /// another creature). With no source, or one outside the initiative order, it ends once
    /// one round has passed.
    UntilEndOfSourceTurn,
}

/// The d20 of a repeat save that damage triggers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OnDamage {
    Normal,
    Advantage,
}

fn turn_end_default() -> bool {
    true
}

fn is_turn_end_default(turn_end: &bool) -> bool {
    *turn_end
}

impl Duration {
    /// True for `until_save` with `on_damage`.
    pub(crate) fn saves_on_damage(&self) -> bool {
        matches!(self, Duration::UntilSave { on_damage: Some(_), .. })
    }

    /// True when the source's concentration holds the instance: `concentration`, or
    /// `until_save` with `concentration: true`. Every site asking whether concentration holds
    /// an instance calls this.
    pub fn held_by_concentration(&self) -> bool {
        matches!(self, Duration::Concentration | Duration::UntilSave { concentration: true, .. })
    }

    /// True for `until_save` with `concentration: true`, the form a non-concentration spell may not use.
    fn held_by_repeat_save_and_concentration(&self) -> bool {
        matches!(self, Duration::UntilSave { concentration: true, .. })
    }

    /// Refuses an `until_save` with a `dc` below 1, or with none where no save hands one down.
    pub fn check_repeat_dc(&self, under_save: bool) -> Result<(), String> {
        match self {
            Duration::UntilSave { dc: Some(dc), .. } if *dc < 1 => Err(format!(
                "an until_save dc must be 1 or more, not {dc}; leave it out under a saving throw's on_failure to take that save's DC"
            )),
            Duration::UntilSave { dc: None, .. } if !under_save => Err(
                "an until_save duration here needs a \"dc\": add one, or put the effect directly in a saving throw's on_failure list".into(),
            ),
            Duration::UntilSave { turn_end: false, on_damage: None, .. } => {
                Err("an until_save with turn_end: false needs on_damage, or its repeat save would never roll".into())
            }
            _ => Ok(()),
        }
    }
}

pub(crate) fn check_ward_ending(target: &ModifierTarget, ends_on_damage: bool) -> Result<(), String> {
    if ends_on_damage && *target == ModifierTarget::DeathWard {
        return Err("death_ward may not end on damage: the hit it exists for would strip it".into());
    }
    Ok(())
}

fn check_damage_ending(duration: &Duration, ends_on_damage: bool) -> Result<(), String> {
    if ends_on_damage && duration.saves_on_damage() {
        return Err("on_damage may not sit beside ends_on_damage, which ends the effect before any save".into());
    }
    Ok(())
}

/// Timed modifier applied to a combatant.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct TimedModifier {
    pub target: ModifierTarget,
    pub change: ModifierChange,
    pub duration: Duration,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_ability: Option<String>,
    /// Who the modifier lands on: each target the effect resolves against (the default) or the
    /// creature using the ability.
    #[serde(default, skip_serializing_if = "ModifierBearer::is_target")]
    pub bearer: ModifierBearer,
    /// The modifier ends when its bearer takes damage, as Hypnotic Pattern's Speed 0 does.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ends_on_damage: bool,
    /// Effects that land on the bearer when this modifier ends, with the modifier's source as
    /// the actor (Haste's lethargy). They don't fire when the encounter ends.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_end: Vec<Effect>,
    /// Effects that happen to the bearer at the start of each of its turns while the modifier
    /// stands, with the modifier's source as the actor. Only with the target `turn_start`, or with
    /// `source_turn_start`, where they happen at the start of each of the source's turns.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_turn_start: Vec<Effect>,
    /// How the bearer ends this ability's whole hold on it, by spending its action on a check.
    /// Only with `on_turn_start`, and it needs a `source_ability`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub escape: Option<Escape>,
}

/// The creature a timed modifier lands on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ModifierBearer {
    /// Each target the effect resolves against; under a save's `on_failure` or an attack's
    /// `on_hit`, that target.
    #[default]
    Target,
    /// The creature using the ability (Shield, Parry).
    #[serde(rename = "self")]
    Actor,
}

impl ModifierTarget {
    /// True for the two targets that carry `on_turn_start`.
    pub fn takes_turn_start(&self) -> bool {
        matches!(self, ModifierTarget::TurnStart | ModifierTarget::SourceTurnStart)
    }
}

impl ModifierBearer {
    /// True for the default, `target`.
    pub fn is_target(&self) -> bool {
        *self == ModifierBearer::Target
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ModifierTarget {
    Speed,
    ArmorClass,
    AttackRolls,
    SavingThrows { ability: Option<Ability> },
    AbilityChecks { ability: Option<Ability> },
    DamageRolls,
    Reactions,
    /// The bearer can't take an action, a Bonus Action or an extra action a modifier grants
    /// (Stinking Cloud). Movement, Reactions and concentration are unaffected. Its change is `none`.
    Actions,
    /// One extra action on each of the bearer's turns, limited to `only`; an empty list allows
    /// any action. Its change is `none`.
    ExtraAction {
        #[serde(default)]
        only: Vec<ExtraActionUse>,
    },
    /// The bearer sees Invisible creatures (See Invisibility). Its change is `none`.
    SeeInvisible,
    /// The rolls other creatures make when they attack the bearer (Blur, Holy Aura). Its change
    /// is `advantage` or `disadvantage`; every attack on the bearer reads it, and the bearer's own
    /// attacks do not.
    AttacksAgainst,
    /// The attack rolls the bearer makes against the modifier's source (Bestow Curse). Its change
    /// is `advantage` or `disadvantage`; the bearer's attacks on anyone else don't read it.
    AttackRollsAgainstSource,
    /// The effects in the modifier's `on_turn_start` happen to the bearer at the start of each of
    /// its turns (Bestow Curse's Dodge curse). Its change is `none`.
    TurnStart,
    /// Like `turn_start`, but the effects happen to the bearer at the start of each of the
    /// source's turns (Phantasmal Force). Its change is `none`.
    SourceTurnStart,
    /// The bearer can't take a Bonus Action (Confusion). Its change is `none`.
    BonusActions,
    /// On its own turns the bearer acts for the source's side (Dominate Person, ADR 0038). It is
    /// written in a condition's `while`, so it ends with the condition. Its change is `none`.
    Controlled,
    /// At the start of each of its turns the bearer rolls `die` and must follow the behavior of
    /// the row the face falls in (Confusion). The rows cover 1 to `die` once each. Its change is
    /// `none`.
    BehaviorTable {
        die: u32,
        rows: Vec<BehaviorRow>,
    },
    /// A damage rider (ADR 0031): `dice` of `type` damage added to a hit, rolled with the hit and
    /// doubled on a critical hit. Its change is `none`. With `from: source` it sits on a marked
    /// creature and fires when the modifier's source hits it (Hex, Hunter's Mark); with
    /// `from: bearer` it sits on the attacker and fires on each of the attacker's hits. Only an
    /// attack roll that `attack` matches carries it; saves and areas never do, unless
    /// `spell_damage` is set.
    ///
    /// With `spell_damage`, only on a `from: source` mark, it also fires when a spell of the source
    /// damages the bearer without an attack roll: once per target for each cast, repeat, zone
    /// moment, delayed effect or repeat-save tick, when that damage is above 0.
    ExtraDamage {
        #[serde(deserialize_with = "dice_expression")]
        dice: String,
        #[serde(rename = "type")]
        damage_type: DamageType,
        from: RiderFrom,
        #[serde(default = "RiderFrom::any_attack")]
        attack: AttackFilter,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        spell_damage: bool,
    },
    /// A ward (Death Ward): damage or `drop_to_zero` that would drop the bearer to 0 Hit Points
    /// leaves it at 1, and a `dies` is negated, even at 0. Either spends the ward. Its change is
    /// `none`, and it may not end on damage.
    DeathWard,
}

/// Whose hits a damage rider rides on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RiderFrom {
    /// A mark on the bearer: it fires when the modifier's source hits the bearer.
    Source,
    /// A rider on the bearer: it fires on each of the bearer's hits.
    Bearer,
}

impl RiderFrom {
    fn any_attack() -> AttackFilter {
        AttackFilter::Any
    }
}

/// What an extra action may be spent on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExtraActionUse {
    /// An action whose effects are exactly one single-target attack.
    OneAttack,
    /// The Disengage action.
    Disengage,
}

impl ExtraActionUse {
    /// The snake_case spelling used in state files, refusals and the digest.
    pub fn as_str(self) -> &'static str {
        match self {
            ExtraActionUse::OneAttack => "one_attack",
            ExtraActionUse::Disengage => "disengage",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ModifierChange {
    Add(i32),
    Set(u32),
    Halve,
    Double,
    Advantage,
    Disadvantage,
    None,
    /// An `NdM` die the bearer rolls and adds after the d20s (Bless). Only on `attack_rolls` and
    /// `saving_throws`.
    AddDice(#[serde(deserialize_with = "dice_expression")] String),
    /// An `NdM` die the bearer rolls and subtracts after the d20s (Bane). Only on `attack_rolls`
    /// and `saving_throws`.
    SubtractDice(#[serde(deserialize_with = "dice_expression")] String),
}

impl ModifierChange {
    /// The die of `add_dice` (+1) or `subtract_dice` (-1), with its sign.
    pub fn die(&self) -> Option<(i32, &str)> {
        match self {
            ModifierChange::AddDice(dice) => Some((1, dice)),
            ModifierChange::SubtractDice(dice) => Some((-1, dice)),
            _ => None,
        }
    }

    /// The bonus the change adds to a roll on average: `add` as is, a die as its signed mean
    /// (1d4 is 2.5), anything else 0.
    pub fn mean_bonus(&self) -> f64 {
        match self {
            ModifierChange::Add(n) => f64::from(*n),
            other => other.die().map_or(0.0, |(sign, dice)| f64::from(sign) * dice_mean(dice)),
        }
    }
}

/// The mean of an `NdM` expression; 0 when it doesn't parse.
pub fn dice_mean(expr: &str) -> f64 {
    parse_dice(expr).map_or(0.0, |(count, sides)| f64::from(count) * (f64::from(sides) + 1.0) / 2.0)
}

fn dice_expression<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let dice = String::deserialize(deserializer)?;
    if parse_dice(&dice).is_none() {
        return Err(serde::de::Error::custom(format!("{dice} is not an NdM dice expression")));
    }
    Ok(dice)
}

/// The faces `from` to `to` of a behavior table's die and what the bearer does on them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct BehaviorRow {
    pub from: u32,
    pub to: u32,
    pub behavior: Behavior,
}

/// What a behavior table row makes its bearer do for a turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Behavior {
    /// No move, no action, no Bonus Action.
    Nothing,
    /// No action or Bonus Action. The bearer leaves every engagement.
    MoveAway,
    /// No move. One melee attack against a random creature in reach.
    AttackRandom,
    /// The table restricts nothing this turn.
    Normal,
}

impl ModifierTarget {
    /// Whether a die change may sit on this target: the d20 tests the engine rolls.
    pub fn takes_dice(&self) -> bool {
        matches!(self, ModifierTarget::AttackRolls | ModifierTarget::SavingThrows { .. })
    }

    /// Whether the change `none` means something on this target: the ones that are switches, not amounts.
    pub fn takes_none(&self) -> bool {
        matches!(
            self,
            ModifierTarget::Reactions | ModifierTarget::Actions | ModifierTarget::BonusActions | ModifierTarget::Controlled | ModifierTarget::BehaviorTable { .. } | ModifierTarget::ExtraAction { .. } | ModifierTarget::SeeInvisible | ModifierTarget::ExtraDamage { .. } | ModifierTarget::TurnStart | ModifierTarget::SourceTurnStart | ModifierTarget::DeathWard
        )
    }

    /// The snake_case name used in state files and refusals.
    pub fn name(&self) -> String {
        match serde_json::to_value(self) {
            Ok(serde_json::Value::String(name)) => name,
            Ok(serde_json::Value::Object(map)) => map.keys().next().cloned().unwrap_or_default(),
            _ => String::new(),
        }
    }
}

/// Refuses a behavior table whose rows do not cover every face of its die exactly once.
fn check_behavior_rows(die: u32, rows: &[BehaviorRow]) -> Result<(), String> {
    let mut sorted = rows.to_vec();
    sorted.sort_by_key(|r| r.from);
    let mut next = 1;
    let tiled = sorted.iter().all(|row| {
        let follows = row.from == next && row.to >= row.from;
        next = row.to + 1;
        follows
    });
    if die < 2 || !tiled || next != die + 1 {
        return Err(format!("behavior_table rows must cover 1 to {die} once each"));
    }
    Ok(())
}

/// Refuses a change a target cannot take: a die on any target but attack rolls and saving
/// throws, anything but advantage or disadvantage on `attacks_against` and
/// `attack_rolls_against_source`, and `spell_damage` on a rider that isn't a mark.
pub fn check_die_target(target: &ModifierTarget, change: &ModifierChange) -> Result<(), String> {
    if *target == ModifierTarget::AttacksAgainst && !matches!(change, ModifierChange::Advantage | ModifierChange::Disadvantage) {
        return Err("attacks_against takes only advantage or disadvantage".into());
    }
    if *target == ModifierTarget::AttackRollsAgainstSource && !matches!(change, ModifierChange::Advantage | ModifierChange::Disadvantage) {
        return Err("attack_rolls_against_source takes only advantage or disadvantage".into());
    }
    if matches!(target, ModifierTarget::ExtraDamage { from: RiderFrom::Bearer, spell_damage: true, .. }) {
        return Err("spell_damage belongs to a mark (from: source), not a rider on the bearer".into());
    }
    if matches!(target, ModifierTarget::ExtraDamage { .. }) && !matches!(change, ModifierChange::None) {
        return Err("extra_damage takes only the change none".into());
    }
    if *target == ModifierTarget::Actions && !matches!(change, ModifierChange::None) {
        return Err("actions takes only the change none".into());
    }
    if *target == ModifierTarget::BonusActions && !matches!(change, ModifierChange::None) {
        return Err("bonus_actions takes only the change none".into());
    }
    if *target == ModifierTarget::Controlled && !matches!(change, ModifierChange::None) {
        return Err("controlled takes only the change none".into());
    }
    if let ModifierTarget::BehaviorTable { die, rows } = target {
        if !matches!(change, ModifierChange::None) {
            return Err("behavior_table takes only the change none".into());
        }
        check_behavior_rows(*die, rows)?;
    }
    if *target == ModifierTarget::DeathWard && !matches!(change, ModifierChange::None) {
        return Err("death_ward takes only the change none".into());
    }
    if target.takes_turn_start() && !matches!(change, ModifierChange::None) {
        return Err("turn_start and source_turn_start take only the change none".into());
    }
    if matches!(change, ModifierChange::None) && !target.takes_none() {
        return Err(format!("the change none belongs to reactions, actions, extra_action, see_invisible, extra_damage, turn_start, source_turn_start and death_ward, not {}", target.name()));
    }
    match change.die() {
        Some((sign, dice)) if !target.takes_dice() => Err(format!(
            "{} {dice} can only change attack_rolls or saving_throws, not {}",
            if sign > 0 { "add_dice" } else { "subtract_dice" },
            target.name()
        )),
        _ => Ok(()),
    }
}

/// Roll modifier on a trait, applied to the bearer's matching rolls while the encounter's
/// lighting meets `lighting`.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RollModifier {
    pub lighting: Lighting,
    pub disposition: RollDisposition,
    pub target: ModifierTarget,
}

/// Legendary Resistance on a trait. Its uses are the entry's usage.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LegendaryResistance {}

/// Magic Resistance on a trait: what the bearer gets on saves against spells and other magical
/// effects. `spell_attacks_miss` makes every spell attack roll against the bearer miss.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MagicResistance {
    pub saves: MagicResistanceSaves,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub spell_attacks_miss: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MagicResistanceSaves {
    Advantage,
    /// The save succeeds without a roll, even one the bearer would fail automatically.
    Succeed,
}

/// Where a resolution's magic comes from: a spell, a stat block ability marked
/// `magical_effect`, or nothing magical.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "MagicWire", into = "MagicWire")]
pub enum Magic {
    #[default]
    None,
    Spell,
    Other,
}

impl Magic {
    pub fn of(ability: &crate::stat_block::AbilityEntry) -> Self {
        if ability.repeats_spell || ability.effects.iter().any(|e| matches!(e, Effect::Cast(_))) {
            Magic::Spell
        } else if ability.magical_effect {
            Magic::Other
        } else {
            Magic::None
        }
    }

    pub fn is_magical(self) -> bool {
        self != Magic::None
    }

    pub fn is_none(&self) -> bool {
        *self == Magic::None
    }

    /// `self`, or `other` when `self` is nothing magical.
    pub fn or(self, other: Magic) -> Magic {
        if self.is_none() { other } else { self }
    }
}

/// How a save writes [`Magic`]. A spell's is `true`, so a save that predates the two kinds still
/// reads and keeps its tamper hash.
#[derive(Serialize, Deserialize, schemars::JsonSchema)]
#[serde(untagged)]
enum MagicWire {
    Flag(bool),
    Named(NamedMagic),
}

#[derive(Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
enum NamedMagic {
    Other,
}

impl From<MagicWire> for Magic {
    fn from(wire: MagicWire) -> Self {
        match wire {
            MagicWire::Flag(true) => Magic::Spell,
            MagicWire::Flag(false) => Magic::None,
            MagicWire::Named(NamedMagic::Other) => Magic::Other,
        }
    }
}

impl From<Magic> for MagicWire {
    fn from(magic: Magic) -> Self {
        match magic {
            Magic::None => MagicWire::Flag(false),
            Magic::Spell => MagicWire::Flag(true),
            Magic::Other => MagicWire::Named(NamedMagic::Other),
        }
    }
}

impl schemars::JsonSchema for Magic {
    fn schema_name() -> String {
        "Magic".into()
    }

    fn json_schema(gen: &mut schemars::gen::SchemaGenerator) -> schemars::schema::Schema {
        MagicWire::json_schema(gen)
    }
}

/// Forced movement.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ForcedMove {
    pub feet: u32,
    pub direction: String,
}

/// Heal or temporary HP.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Heal {
    /// Dice rolled; absent for flat healing such as the Heal spell's 70.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dice: Option<String>,
    #[serde(default)]
    pub modifier: i32,
    /// Whether a cast adds the caster's spellcasting ability modifier.
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub spellcasting_modifier: bool,
}

fn yes() -> bool {
    true
}

fn is_true(value: &bool) -> bool {
    *value
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct TempHp {
    pub dice: String,
    #[serde(default)]
    pub modifier: i32,
}

/// What a spell or ability asks its user to see when it is used (ADR 0017).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MustSee {
    /// Every creature it targets.
    Target,
    /// A point or a space, so the user only has to be able to see at all.
    Point,
    /// The text mentions sight, but the use doesn't need it.
    Nothing,
}

/// Refuses a `needs_sight` teleport beside `must_see: "point"`, which says the same thing twice.
pub(crate) fn check_sight_key<'a>(key: Option<MustSee>, mut effects: impl Iterator<Item = &'a Effect>) -> Result<(), String> {
    if key == Some(MustSee::Point) && effects.any(Effect::holds_sight_teleport) {
        return Err("must_see point and a teleport's needs_sight say the same thing twice; drop needs_sight".into());
    }
    Ok(())
}

/// Teleport.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Teleport {
    pub range: u32,
    pub destination: String,
    /// The text asks the user to see the destination: a user that can't see at all doesn't
    /// teleport (ADR 0017).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub needs_sight: bool,
    /// Who is teleported: the creature using the ability (the default) or each target the
    /// effect resolves against.
    #[serde(default, skip_serializing_if = "TeleportSubject::is_actor")]
    pub subject: TeleportSubject,
}

/// The creature a teleport moves.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TeleportSubject {
    /// The creature using the ability (Misty Step, "teleports up to 40 feet").
    #[default]
    #[serde(rename = "self")]
    Actor,
    /// Each target the effect resolves against; under a save's `on_failure` or an attack's
    /// `on_hit`, that target.
    Target,
}

impl TeleportSubject {
    /// True for the default, `self`.
    pub fn is_actor(&self) -> bool {
        *self == TeleportSubject::Actor
    }
}

/// Move-then-attack effect.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct MoveThenAttack {
    pub move_feet: u32,
    pub attack_id: String,
}

/// One selectable option inside a `MultiattackStep::Choice`. With `cast` set,
/// the option is a use of the `action_id` Spellcasting action to cast that spell.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ChoiceOption {
    pub action_id: String,
    pub count: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cast: Option<Cast>,
}

/// Multiattack step. `Action` with `cast` set casts that spell through the
/// `action_id` Spellcasting action. `Alternatives` runs exactly one of its
/// step sets; an empty set makes the whole step optional. Until live prompts
/// and the batch tactics policy choose, the engine runs the first set, so a
/// creature always takes an optional step unless the agent intervenes.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MultiattackStep {
    Action {
        action_id: String,
        count: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cast: Option<Cast>,
    },
    Choice { options: Vec<ChoiceOption>, pick: u32 },
    Alternatives { sets: Vec<Vec<MultiattackStep>> },
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Multiattack {
    pub steps: Vec<MultiattackStep>,
}

/// Use another action by id.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct UseAction {
    pub action_id: String,
}

/// Cast a spell from the engine-owned spell effects file.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Cast {
    pub spell_id: String,
    pub slot_level: Option<u8>,
    pub upcast: bool,
}

/// Where an area effect originates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AreaOrigin {
    /// Originates from the source combatant.
    Self_,
    /// Originates from a point chosen by the agent.
    TargetPoint,
    /// Originates from the target creature.
    TargetCreature,
}

/// Area effect wrapper.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct AreaEffect {
    pub area: Area,
    pub origin: AreaOrigin,
    pub effect: Box<Effect>,
    pub target_count: Option<u32>,
    /// `chosen` when the caster picks who is affected, so the planner catches no allies. `opponents` is refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spares: Option<ZoneSpares>,
}

/// A moment a zone acts on one of its members (ADR 0025).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ZoneMoment {
    /// The creatures in the zone when the spell is cast.
    Appear,
    /// A creature becomes a member.
    Enter,
    /// A member's own turn starts.
    StartTurn,
    /// A member's own turn ends.
    EndTurn,
    /// The zone caster's own turn starts; the zone acts on its whole roster.
    SourceStartTurn,
    /// The zone caster's own turn ends; the zone acts on its whole roster.
    SourceEndTurn,
    /// The one creature a move of the zone rams (ADR 0025, granted moves).
    MovedInto,
}

impl ZoneMoment {
    pub fn word(self) -> &'static str {
        match self {
            ZoneMoment::Appear => "appear",
            ZoneMoment::Enter => "enter",
            ZoneMoment::StartTurn => "start_turn",
            ZoneMoment::EndTurn => "end_turn",
            ZoneMoment::SourceStartTurn => "source_start_turn",
            ZoneMoment::SourceEndTurn => "source_end_turn",
            ZoneMoment::MovedInto => "moved_into",
        }
    }

    /// Whether the moment fires on the zone caster's turn rather than a member's.
    pub fn is_source(self) -> bool {
        matches!(self, ZoneMoment::SourceStartTurn | ZoneMoment::SourceEndTurn)
    }
}

/// Who a zone or an area leaves alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ZoneSpares {
    /// The caster picks who is affected, so the caster's side is unaffected.
    Chosen,
    /// The zone is for the caster's side only: its opponents are left alone (ADR 0025, held and ally-only zones).
    Opponents,
}

/// How a placed zone follows its caster.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ZoneMove {
    /// The caster drags the zone along: in batch the cast's area pick runs again at the start of each caster turn
    /// after the cast turn, while the caster can move (ADR 0025, movable zones).
    WithCaster,
    /// The caster may spend an action on a later turn to move the zone (ADR 0025, granted moves).
    Action,
    /// The same, spending a Bonus Action.
    BonusAction,
}

/// Where a zone sits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ZoneOrigin {
    /// An aura: it moves with its bearer, the caster, and reads its members from engagement.
    #[serde(rename = "self_")]
    Self_,
    /// A placed zone: it keeps the roster the cast picked.
    TargetPoint,
}

/// A spell's area that stays for the spell's duration and acts on its members at listed moments
/// (ADR 0025). Only a top-level effect of a spell, or of a trait, where it is an always-on aura.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ZoneEffect {
    pub area: Area,
    pub origin: ZoneOrigin,
    pub on: Vec<ZoneMoment>,
    pub effect: Box<Effect>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spares: Option<ZoneSpares>,
    /// How long the zone lasts. Absent, it lasts while the caster concentrates, and the spell
    /// needs `concentration: true`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<Duration>,
    /// The caster's turns of the spell on which the caster-turn moments fire, the cast turn counting as 1.
    /// Absent, they fire on every caster turn.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub turns: Vec<u32>,
    /// At most this many members are affected, opponents only, in initiative order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pick: Option<u32>,
    /// A placed zone the caster moves along with: the roster is picked again at the start of each caster turn.
    #[serde(default, rename = "move", skip_serializing_if = "Option::is_none")]
    pub move_: Option<ZoneMove>,
    /// The zone's moments do nothing while at least this many living creatures carry a condition this zone applied
    /// (ADR 0025, held zones). Placed zones only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hold: Option<u32>,
    /// A trait aura's moments do nothing while its bearer cannot act.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub while_able: bool,
    /// A trait aura skips a member that cannot see its bearer.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub needs_sight: bool,
    /// A placed zone that is a wall: in batch a member that can move steps out at the start of its own turn, and the
    /// planner counts its turn-end damage only on members that cannot (ADR 0025, wall zones).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub wall: bool,
}

/// One effect in the closed vocabulary.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    Attack(Attack),
    SavingThrow(SavingThrow),
    Damage(DamageEffect),
    Condition(ConditionEffect),
    Grapple(Grapple),
    TimedModifier(TimedModifier),
    RollModifier(RollModifier),
    ForcedMove(ForcedMove),
    Heal(Heal),
    TempHp(TempHp),
    Teleport(Teleport),
    MoveThenAttack(MoveThenAttack),
    Multiattack(Multiattack),
    UseAction(UseAction),
    Cast(Cast),
    Area(AreaEffect),
    Zone(ZoneEffect),
    /// The target's concentration ends, through the usual concentration-end path. Only in a saving
    /// throw's `on_failure` or as a zone's effect.
    BreakConcentration,
    /// The creature never provokes an Opportunity Attack by moving (Flyby, Agile).
    NoProvoke,
    /// The creature sees Invisible creatures (a "sees invisible creatures" trait).
    SeeInvisible,
    /// The creature resists magic. Only in `traits`, once per stat block, with no usage.
    MagicResistance(MagicResistance),
    /// The creature may turn a failed save into a success (ADR 0037). Only in `traits`, once
    /// per stat block, with a `per_day` or `per_rest` usage.
    LegendaryResistance(LegendaryResistance),
    /// The creature takes the Disengage step as part of this ability (Nimble Escape,
    /// Cunning Action): its moves provoke no Opportunity Attack until its turn ends.
    Disengage,
    /// The target, a creature casting a spell, makes a Constitution save against `dc`; on a
    /// failure the cast is cancelled and its slot is not expended (Counterspell). A `dc` of 0
    /// takes the caster's spell save DC.
    CounterSpell(CounterSpell),
    /// Makes combatants from an inline stat block template (ADR 0026).
    Summon(crate::summon::Summon),
    /// The first band whose `max` is at or above the target's current Hit Points applies, else
    /// `otherwise`. Temporary Hit Points do not count.
    HitPointBands(HitPointBands),
    /// The target dies with no damage and no death saves. Only in a Hit Point band, in `otherwise`,
    /// or directly in a saving throw's `on_failure`.
    Dies,
    /// The target leaves the fight for good without dying (Vanished), as when it is sent to another
    /// plane it cannot come back from. Allowed where `dies` is.
    Vanishes(Vanishes),
    /// The target's Hit Points become 0: a party member falls Unconscious, a monster dies and a
    /// summon vanishes. Not damage; a creature already at 0 is unchanged. Allowed where `dies` is.
    DropToZero,
    /// The user picks one option per use, before any roll, and its `effects` resolve in this
    /// element's place.
    ChooseOne(ChooseOne),
    /// The target's Action goes on the Dodge action until its next turn starts. Only in a
    /// `turn_start` modifier's `on_turn_start`.
    ForcedDodge,
}

/// The `vanishes` effect.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Vanishes {
    /// The creature types it sends away, matched against any whole word of the target's type;
    /// absent means every creature.
    #[serde(default, deserialize_with = "non_empty_creature_types", skip_serializing_if = "Option::is_none")]
    pub creature_types: Option<Vec<String>>,
}

impl Vanishes {
    /// Whether it sends away a creature of `creature_type`.
    pub fn reaches(&self, creature_type: &str) -> bool {
        self.creature_types.as_ref().map_or(true, |types| names_a_type_word(types, creature_type))
    }
}

/// Whether any whole word of `creature_type` is in `types`, case ignored.
fn names_a_type_word(types: &[String], creature_type: &str) -> bool {
    creature_type.split(|c: char| !c.is_alphanumeric()).any(|word| types.iter().any(|t| t.eq_ignore_ascii_case(word)))
}

fn non_empty_creature_types<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<Vec<String>>, D::Error> {
    let types = Vec::<String>::deserialize(deserializer)?;
    if types.is_empty() {
        return Err(serde::de::Error::custom("creature_types needs at least one type; leave the key out for every creature"));
    }
    Ok(Some(types))
}

/// The `choose_one` effect.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ChooseOne {
    pub options: Vec<EffectOption>,
}

/// One option of a `choose_one`.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct EffectOption {
    pub id: String,
    pub effects: Vec<Effect>,
}

impl ChooseOne {
    pub fn ids(&self) -> Vec<String> {
        self.options.iter().map(|o| o.id.clone()).collect()
    }

    fn check(&self) -> Result<(), String> {
        if self.options.len() < 2 {
            return Err("choose_one needs at least two options".into());
        }
        for (i, option) in self.options.iter().enumerate() {
            if option.id.trim().is_empty() {
                return Err("a choose_one option needs an id".into());
            }
            if option.effects.is_empty() {
                return Err(format!("choose_one option {} has no effects", option.id));
            }
            if self.options[..i].iter().any(|o| o.id == option.id) {
                return Err(format!("choose_one has two options with id {}", option.id));
            }
        }
        Ok(())
    }
}

/// `effects` with every `choose_one`, at any depth, replaced by the effects of its option `id`.
/// A `choose_one` without that option is left in place.
pub fn splice(effects: &[Effect], id: &str) -> Vec<Effect> {
    effects.iter().flat_map(|e| e.clone().chosen(id)).collect()
}

fn splice_in_place(list: &mut Vec<Effect>, id: &str) {
    *list = std::mem::take(list).into_iter().flat_map(|e| e.chosen(id)).collect();
}

/// The first `choose_one` in `effects`, at any depth.
pub fn first_choice(effects: &[Effect]) -> Option<&ChooseOne> {
    effects.iter().find_map(|e| match e {
        Effect::ChooseOne(c) => Some(c),
        Effect::Attack(a) => first_choice(&a.on_hit),
        Effect::SavingThrow(s) => first_choice(&s.on_failure),
        Effect::Area(a) => first_choice(std::slice::from_ref(&*a.effect)),
        _ => None,
    })
}

/// The effect lists a load check reads: one per option of the list's choice, or the list itself.
pub fn variants(effects: &[Effect]) -> Vec<Vec<Effect>> {
    match first_choice(effects) {
        Some(choice) => choice.options.iter().map(|o| splice(effects, &o.id)).collect(),
        None => vec![effects.to_vec()],
    }
}

/// Refuses a malformed or misplaced `choose_one`, and more than one in one effect list.
pub fn check_choices(effects: &[Effect]) -> Result<(), String> {
    let mut found = 0;
    effects.iter().try_for_each(|e| e.check_choices_at(None, &mut found))?;
    if found > 1 {
        return Err("one use of an ability can reach only one choose_one".into());
    }
    Ok(())
}

/// The `hit_point_bands` effect.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct HitPointBands {
    pub bands: Vec<HitPointBand>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub otherwise: Vec<Effect>,
}

/// The effects for a target with `max` Hit Points or fewer.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct HitPointBand {
    pub max: u32,
    pub effects: Vec<Effect>,
}

impl HitPointBand {
    /// Whether this is a kill band: one that holds `dies` or `drop_to_zero`.
    pub fn is_kill(&self) -> bool {
        self.effects.iter().any(|e| matches!(e, Effect::Dies | Effect::DropToZero))
    }
}

impl HitPointBands {
    /// The effects that apply to a target with `hp` Hit Points.
    pub fn applying(&self, hp: i32) -> &[Effect] {
        self.band(hp).map_or(&self.otherwise, |b| &b.effects)
    }

    fn band(&self, hp: i32) -> Option<&HitPointBand> {
        self.bands.iter().find(|b| i64::from(hp) <= i64::from(b.max))
    }

    /// Whether `hp` Hit Points fit a kill band.
    pub fn kills(&self, hp: i32) -> bool {
        self.band(hp).is_some_and(HitPointBand::is_kill)
    }

    fn check(&self) -> Result<(), String> {
        if self.bands.is_empty() {
            return Err("hit_point_bands needs at least one band".into());
        }
        if self.bands.iter().any(|b| b.max == 0 || b.effects.is_empty()) {
            return Err("a Hit Point band needs a max of 1 or more and at least one effect".into());
        }
        if self.bands.windows(2).any(|w| w[0].max >= w[1].max) {
            return Err("Hit Point bands need strictly ascending max values".into());
        }
        Ok(())
    }
}

/// The list an effect sits directly in, as `check_bands` reads it.
#[derive(Clone, Copy)]
enum Parent {
    Other,
    OnFailure { save_has_damage: bool },
    Band,
    /// An area in a damaging save's `on_failure`: no bands, `dies` or `vanishes` may sit here.
    DamagingArea,
}

/// The `counter_spell` effect.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct CounterSpell {
    #[serde(default)]
    pub dc: i32,
}

impl Effect {
    /// The effects nested in this one: an `on_hit`, `on_failure` or `on_end` list, every Hit Point
    /// band's list and `otherwise`, or the one effect an area or a zone wraps. Every walker below folds
    /// over this, so a new wrapper variant is added to `child_lists` and `children_mut` together.
    pub fn children(&self) -> impl Iterator<Item = &Effect> {
        self.child_lists().into_iter().flat_map(|(_, list)| list)
    }

    /// `children`, mutably.
    pub fn children_mut(&mut self) -> impl Iterator<Item = &mut Effect> {
        match self {
            Effect::Attack(a) => a.on_hit.iter_mut().collect(),
            Effect::SavingThrow(s) => s.on_failure.iter_mut().collect(),
            Effect::TimedModifier(m) => m.on_end.iter_mut().chain(&mut m.on_turn_start).collect(),
            Effect::Area(a) => vec![&mut *a.effect],
            Effect::Zone(z) => vec![&mut *z.effect],
            Effect::HitPointBands(h) => h.bands.iter_mut().flat_map(|b| &mut b.effects).chain(&mut h.otherwise).collect(),
            Effect::ChooseOne(c) => c.options.iter_mut().flat_map(|o| &mut o.effects).collect(),
            _ => Vec::new(),
        }
        .into_iter()
    }

    /// The effects a cast binds and scales below this one: every nested one from
    /// `RulesVintage::NestedBinding` on, and only the one an area or a zone wraps before it.
    pub(crate) fn cast_children_mut(&mut self, vintage: RulesVintage) -> Vec<&mut Effect> {
        if vintage >= RulesVintage::NestedBinding {
            return self.children_mut().collect();
        }
        match self {
            Effect::Area(a) => vec![&mut *a.effect],
            Effect::Zone(z) => vec![&mut *z.effect],
            // No entry from an older vintage holds one, so binding it changes no old encounter.
            Effect::TimedModifier(m) => m.on_turn_start.iter_mut().collect(),
            _ => Vec::new(),
        }
    }

    /// The nested effects and the fields they sit in, as a path names them: `on_hit[2]`, or `effect`
    /// for a wrapper's single effect.
    pub(crate) fn child_lists(&self) -> Vec<(String, &[Effect])> {
        match self {
            Effect::Attack(a) => vec![("on_hit".into(), &a.on_hit[..])],
            Effect::SavingThrow(s) => vec![("on_failure".into(), &s.on_failure[..])],
            Effect::TimedModifier(m) => vec![("on_end".into(), &m.on_end[..]), ("on_turn_start".into(), &m.on_turn_start[..])],
            Effect::Area(a) => vec![("effect".into(), std::slice::from_ref(&*a.effect))],
            Effect::Zone(z) => vec![("effect".into(), std::slice::from_ref(&*z.effect))],
            Effect::HitPointBands(h) => h
                .bands
                .iter()
                .enumerate()
                .map(|(i, b)| (format!("bands[{i}].effects"), &b.effects[..]))
                .chain([("otherwise".to_string(), &h.otherwise[..])])
                .collect(),
            Effect::ChooseOne(c) => c.options.iter().enumerate().map(|(i, o)| (format!("options[{i}].effects"), &o.effects[..])).collect(),
            _ => Vec::new(),
        }
    }

    /// This effect with every `choose_one` in it, or itself, replaced by the effects of option `id`.
    pub fn chosen(mut self, id: &str) -> Vec<Effect> {
        match &mut self {
            Effect::ChooseOne(c) => {
                if let Some(i) = c.options.iter().position(|o| o.id == id) {
                    return c.options.swap_remove(i).effects;
                }
            }
            Effect::Attack(a) => splice_in_place(&mut a.on_hit, id),
            Effect::SavingThrow(s) => splice_in_place(&mut s.on_failure, id),
            Effect::Area(a) => {
                if let [only] = a.effect.clone().chosen(id).as_slice() {
                    *a.effect = only.clone();
                }
            }
            _ => {}
        }
        vec![self]
    }

    /// `closed` names the wrapper above that no choice may sit in.
    pub(crate) fn check_choices_at(&self, closed: Option<&str>, found: &mut u32) -> Result<(), String> {
        let closed = match self {
            Effect::ChooseOne(c) => {
                if let Some(place) = closed {
                    return Err(format!("choose_one may not sit inside {place}"));
                }
                c.check()?;
                *found += 1;
                Some("another choose_one")
            }
            Effect::Zone(_) => Some("a zone"),
            Effect::TimedModifier(_) => Some("on_end"),
            Effect::HitPointBands(_) => Some("a Hit Point band"),
            _ => closed,
        };
        if let (Effect::Area(a), None) = (self, closed) {
            if matches!(&*a.effect, Effect::ChooseOne(c) if c.options.iter().any(|o| o.effects.len() != 1)) {
                return Err("a choose_one that is an area's effect needs exactly one effect per option".into());
            }
        }
        self.children().try_for_each(|e| e.check_choices_at(closed, found))
    }

    /// The first path `find` returns for a nested effect, prefixed by where that effect sits.
    fn find_in_children(&self, find: fn(&Effect) -> Option<String>) -> Option<String> {
        self.child_lists().into_iter().find_map(|(field, list)| {
            list.iter().enumerate().find_map(|(i, e)| {
                find(e).map(|rest| if field == "effect" { format!(".effect{rest}") } else { format!(".{field}[{i}]{rest}") })
            })
        })
    }

    /// Whether this effect applies a condition, here or in a nested effect.
    pub fn applies_condition(&self) -> bool {
        matches!(self, Effect::Condition(_)) || self.children().any(Effect::applies_condition)
    }

    /// Whether this effect gives a creature on the caster's side something: a heal, temporary hit points, or a timed modifier
    /// that does not worsen the bearer (a penalty, a disadvantage, a halving or a Speed of 0 does).
    pub fn holds_for_ally(&self) -> bool {
        match self {
            Effect::Heal(_) | Effect::TempHp(_) => true,
            Effect::TimedModifier(m) => match &m.change {
                ModifierChange::Add(n) => *n > 0,
                ModifierChange::Set(n) => *n > 0 && matches!(m.target, ModifierTarget::ArmorClass),
                ModifierChange::Disadvantage | ModifierChange::Halve | ModifierChange::SubtractDice(_) => false,
                ModifierChange::None => matches!(
                    m.target,
                    ModifierTarget::ExtraAction { .. } | ModifierTarget::SeeInvisible | ModifierTarget::DeathWard | ModifierTarget::ExtraDamage { from: RiderFrom::Bearer, .. }
                ),
                ModifierChange::Advantage | ModifierChange::Double | ModifierChange::AddDice(_) => true,
            },
            _ => false,
        }
    }

    /// Whether this effect is an attack roll or a save, here or in a nested effect.
    pub fn rolls_against_target(&self) -> bool {
        matches!(self, Effect::Attack(_) | Effect::SavingThrow(_) | Effect::MoveThenAttack(_) | Effect::CounterSpell(_))
            || self.children().any(Effect::rolls_against_target)
    }

    /// The name of a resistance this effect or a nested one is; only a trait may hold one.
    pub fn held_resistance(&self) -> Option<&'static str> {
        match self {
            Effect::MagicResistance(_) => Some("magic_resistance"),
            Effect::LegendaryResistance(_) => Some("legendary_resistance"),
            _ => self.children().find_map(Effect::held_resistance),
        }
    }

    /// Whether this effect is a roll modifier or holds one in a nested effect.
    pub fn holds_roll_modifier(&self) -> bool {
        self.roll_modifier_path().is_some()
    }

    /// Where a roll modifier sits: empty for this effect itself, else the path inside it, such as
    /// `.on_hit[0]` or `.effect`.
    pub fn roll_modifier_path(&self) -> Option<String> {
        match self {
            Effect::RollModifier(_) => Some(String::new()),
            _ => self.find_in_children(Effect::roll_modifier_path),
        }
    }

    /// Where an `until_save` with `concentration: true` sits, in this effect or any effect nested in
    /// it: empty for this effect itself, else the path inside it, as `roll_modifier_path` writes it.
    pub fn concentration_save_path(&self) -> Option<String> {
        let held = match self {
            Effect::Condition(c) => c.duration.held_by_repeat_save_and_concentration(),
            Effect::TimedModifier(m) => m.duration.held_by_repeat_save_and_concentration(),
            _ => false,
        };
        if held {
            return Some(String::new());
        }
        self.find_in_children(Effect::concentration_save_path)
    }

    /// Runs the summon loader rules on every `summon` here or in a nested effect (ADR 0026).
    pub fn check_summons(&self, spell_level: Option<u8>) -> Result<(), String> {
        match self {
            Effect::Summon(s) => s.check(spell_level),
            Effect::Zone(z) if z.effect.holds_summon() => {
                Err("a summon may not sit inside a zone: it would fire once per member's own firing, so the count would follow the roster, not the cast".into())
            }
            _ => self.children().try_for_each(|child| child.check_summons(spell_level)),
        }
    }

    /// Whether a `summon` sits here or in a nested effect.
    pub fn holds_summon(&self) -> bool {
        matches!(self, Effect::Summon(_)) || self.children().any(Effect::holds_summon)
    }

    pub(crate) fn holds_sight_teleport(&self) -> bool {
        matches!(self, Effect::Teleport(t) if t.needs_sight) || self.children().any(Effect::holds_sight_teleport)
    }

    /// Whether the effect resolves against its own count of targets, whatever the spell's cap.
    pub fn has_own_target_count(&self) -> bool {
        matches!(self, Effect::Attack(_) | Effect::Area(_) | Effect::Zone(_))
    }

    /// Refuses Hit Point bands that are malformed, nested in a band, in a zone, `on_end` or a delayed
    /// effect, or directly in the `on_failure` of a save that deals damage (the engine lands
    /// `on_failure` first), and a `dies`, `vanishes` or `drop_to_zero` outside a band or an `on_failure`. `delayed` is true for a
    /// delayed effect.
    pub fn check_bands(&self, delayed: bool) -> Result<(), String> {
        self.check_bands_at(Parent::Other, false, delayed)
    }

    fn check_bands_at(&self, parent: Parent, in_band: bool, closed: bool) -> Result<(), String> {
        let (below, in_band_below, closed_below) = match self {
            Effect::DropToZero if !matches!(parent, Parent::Band | Parent::OnFailure { .. }) => {
                return Err("drop_to_zero is only allowed in a Hit Point band, in otherwise, or directly in a saving throw's on_failure".into())
            }
            Effect::Dies if !matches!(parent, Parent::Band | Parent::OnFailure { .. }) => {
                return Err("dies is only allowed in a Hit Point band, in otherwise, or directly in a saving throw's on_failure".into())
            }
            Effect::Vanishes(_) if !matches!(parent, Parent::Band | Parent::OnFailure { .. }) => {
                return Err("vanishes is only allowed in a Hit Point band, in otherwise, or directly in a saving throw's on_failure".into())
            }
            Effect::HitPointBands(h) => {
                if in_band {
                    return Err("Hit Point bands may not sit inside a band".into());
                }
                if closed {
                    return Err("Hit Point bands are not allowed in a zone, on_end or a delayed effect".into());
                }
                if matches!(parent, Parent::OnFailure { save_has_damage: true } | Parent::DamagingArea) {
                    return Err("Hit Point bands may not sit in the on_failure of a save with its own damage, which lands after them; write the damage as an on_failure element before the bands".into());
                }
                h.check()?;
                (Parent::Band, true, closed)
            }
            Effect::SavingThrow(s) => (Parent::OnFailure { save_has_damage: !s.damage.is_empty() }, in_band, closed),
            Effect::Area(_) if matches!(parent, Parent::OnFailure { save_has_damage: true } | Parent::DamagingArea) => (Parent::DamagingArea, in_band, closed),
            Effect::TimedModifier(_) | Effect::Zone(_) => (Parent::Other, in_band, true),
            _ => (Parent::Other, in_band, closed),
        };
        self.children().try_for_each(|e| e.check_bands_at(below, in_band_below, closed_below))
    }

    /// Whether this effect is Hit Point bands, here or in a nested effect.
    pub fn holds_hit_point_bands(&self) -> bool {
        matches!(self, Effect::HitPointBands(_)) || self.children().any(Effect::holds_hit_point_bands)
    }

    /// Refuses a zone anywhere but the top level of a spell's `effects`, an empty `on`, and a zone
    /// that holds a zone or an area (ADR 0025). `top` is true only for a spell's own effect list.
    pub fn check_zones(&self, top: bool) -> Result<(), String> {
        match self {
            Effect::Zone(z) => {
                if !top {
                    return Err("a zone is only a top-level effect of a spell or a trait".into());
                }
                if z.on.is_empty() {
                    return Err("a zone needs at least one moment in on".into());
                }
                if matches!(*z.effect, Effect::Zone(_) | Effect::Area(_)) {
                    return Err("a zone's effect may not be an area or another zone".into());
                }
                if !z.turns.is_empty() && !z.on.iter().any(|m| m.is_source()) {
                    return Err("a zone's turns need a caster-turn moment (source_start_turn or source_end_turn) in on".into());
                }
                if z.turns.contains(&0) {
                    return Err("a zone's turns count from 1, the cast turn".into());
                }
                if let Some(Duration::Rounds(0) | Duration::Minutes(0) | Duration::Hours(0) | Duration::Days(0)) = z.duration {
                    return Err("a zone's duration must be 1 or more; a zero duration ends the zone at its first tick".into());
                }
                if z.pick == Some(0) {
                    return Err("a zone's pick must be 1 or more".into());
                }
                if z.move_.is_some() && z.origin != ZoneOrigin::TargetPoint {
                    return Err("a zone's move needs origin target_point; an aura already moves with its bearer".into());
                }
                if z.on.contains(&ZoneMoment::MovedInto) && (z.move_.is_none() || z.origin != ZoneOrigin::TargetPoint) {
                    return Err("a zone's moved_into moment needs a move key on a placed zone, or it can never fire".into());
                }
                if z.wall && z.origin != ZoneOrigin::TargetPoint {
                    return Err("a wall needs origin target_point".into());
                }
                if z.wall && z.on.iter().any(|m| !matches!(m, ZoneMoment::Appear | ZoneMoment::Enter | ZoneMoment::EndTurn)) {
                    return Err("a wall acts only at appear, enter and end_turn".into());
                }
                if z.hold == Some(0) {
                    return Err("a zone's hold must be 1 or more".into());
                }
                if z.hold.is_some() && z.origin != ZoneOrigin::TargetPoint {
                    return Err("a zone's hold needs origin target_point; an aura has no roster to hold".into());
                }
                if z.hold.is_some() && !z.effect.applies_condition() {
                    return Err("a zone's hold needs an effect that can apply a condition, so there is something to count".into());
                }
                if z.spares == Some(ZoneSpares::Opponents) && !z.effect.holds_for_ally() {
                    return Err("a zone that spares opponents needs an effect that holds something for an ally (a heal, temporary hit points or a beneficial modifier)".into());
                }
            }
            Effect::Area(a) if a.spares == Some(ZoneSpares::Opponents) => return Err("an area cannot spare opponents".into()),
            _ => {}
        }
        self.children().try_for_each(|e| e.check_zones(false))
    }

    /// Whether this effect is a grapple or holds one in a nested effect.
    pub fn holds_grapple(&self) -> bool {
        matches!(self, Effect::Grapple(_)) || self.children().any(Effect::holds_grapple)
    }

    /// Refuses a grapple anywhere but directly in an attack's `on_hit` or a saving throw's
    /// `on_failure`, and anywhere under a zone, `on_end` or `on_turn_start`.
    pub fn check_grapples(&self) -> Result<(), String> {
        const WHERE: &str = "grapple belongs in an attack's on_hit or a saving throw's on_failure";
        let direct = match self {
            Effect::Grapple(_) => return Err(WHERE.into()),
            Effect::Zone(_) | Effect::TimedModifier(_) if self.holds_grapple() => return Err(WHERE.into()),
            Effect::Attack(a) => &a.on_hit,
            Effect::SavingThrow(s) => &s.on_failure,
            _ => return self.children().try_for_each(Effect::check_grapples),
        };
        direct.iter().try_for_each(|e| match e {
            Effect::Grapple(g) => g.check(),
            _ => e.check_grapples(),
        })
    }

    /// Refuses `break_concentration` anywhere but a saving throw's `on_failure` or a zone's effect (ADR 0025).
    /// `allowed` is true for those two places only.
    pub fn check_breaks(&self, allowed: bool) -> Result<(), String> {
        if matches!(self, Effect::BreakConcentration) && !allowed {
            return Err("break_concentration belongs in a saving throw's on_failure or a zone's effect".into());
        }
        let allowed_below = matches!(self, Effect::Zone(_) | Effect::SavingThrow(_));
        self.children().try_for_each(|e| e.check_breaks(allowed_below))
    }

    /// Refuses `immunity_after_success: true`, here or in a nested effect. `direct` allows it on this
    /// effect itself: the saving throw a trait aura makes.
    pub fn check_immunity(&self, direct: bool) -> Result<(), String> {
        if matches!(self, Effect::SavingThrow(save) if save.immunity_after_success && !direct) {
            return Err("immunity_after_success belongs on a trait aura's saving throw, or on one saving throw of an ability (direct, in an area or in an attack's on_hit); write it as an agent clause".into());
        }
        self.children().try_for_each(|e| e.check_immunity(false))
    }

    /// Refuses `immunity_after_success: true` anywhere in an ability's effects but one saving throw:
    /// a direct effect, an area's effect or an attack's `on_hit` (ADR 0005). The record names the
    /// ability, so a second marked save would share it.
    pub fn check_ability_immunity(effects: &[Effect]) -> Result<(), String> {
        fn marked(effect: &Effect) -> Result<usize, String> {
            match effect {
                Effect::SavingThrow(save) => {
                    effect.check_immunity(true)?;
                    Ok(usize::from(save.immunity_after_success))
                }
                Effect::Area(area) => marked(&area.effect),
                Effect::Attack(attack) => attack.on_hit.iter().try_fold(0, |count, e| match e {
                    Effect::SavingThrow(_) => Ok(count + marked(e)?),
                    _ => e.check_immunity(false).map(|()| count),
                }),
                _ => effect.check_immunity(false).map(|()| 0),
            }
        }
        let count = effects.iter().try_fold(0, |count, e| Ok::<_, String>(count + marked(e)?))?;
        if count > 1 {
            return Err("immunity_after_success belongs on one saving throw of an ability; write the others as agent clauses".into());
        }
        Ok(())
    }

    /// Refuses a die change on a target the engine rolls no d20 for, and a misplaced turn-start
    /// modifier or forced Dodge, here or in a nested effect.
    pub fn check_dice(&self) -> Result<(), String> {
        self.check_turn_start(false)?;
        self.check_die_targets()
    }

    pub(crate) fn check_die_targets(&self) -> Result<(), String> {
        match self {
            Effect::TimedModifier(m) if m.target == ModifierTarget::Controlled => return Err("controlled belongs in a condition's while".into()),
            Effect::TimedModifier(m) => check_die_target(&m.target, &m.change)?,
            Effect::Condition(c) => c.while_.iter().try_for_each(|m| check_die_target(&m.target, &m.change))?,
            _ => {}
        }
        self.children().try_for_each(Effect::check_die_targets)
    }

    /// Refuses a `turn_start` or `source_turn_start` modifier without `on_turn_start` or the list on
    /// another target, a `source_turn_start` modifier with `bearer: self`, an
    /// effect `on_turn_start` doesn't allow, and a `forced_dodge` outside it. `inside` is true for
    /// an effect listed in an `on_turn_start`, at any depth.
    pub(crate) fn check_turn_start(&self, inside: bool) -> Result<(), String> {
        const ALLOWED: &str = "saving_throw, damage, condition, timed_modifier, heal, temp_hp and forced_dodge";
        match self {
            Effect::ForcedDodge if !inside => return Err("forced_dodge is only allowed in on_turn_start".into()),
            Effect::SavingThrow(_) | Effect::Damage(_) | Effect::Heal(_) | Effect::TempHp(_) | Effect::ForcedDodge => {}
            Effect::Condition(c) => {
                if c.while_.iter().any(|m| m.target.takes_turn_start()) {
                    return Err("turn_start and source_turn_start may not sit in a condition's while".into());
                }
            }
            Effect::TimedModifier(m) => {
                if m.target.takes_turn_start() == m.on_turn_start.is_empty() {
                    return Err("the targets turn_start and source_turn_start go together with a non-empty on_turn_start".into());
                }
                if inside && m.target.takes_turn_start() {
                    return Err("a turn_start or source_turn_start modifier may not sit inside on_turn_start".into());
                }
                if m.target == ModifierTarget::SourceTurnStart && m.bearer == ModifierBearer::Actor {
                    return Err("a source_turn_start modifier takes no bearer self".into());
                }
                m.on_end.iter().try_for_each(|e| e.check_turn_start(inside))?;
                return m.on_turn_start.iter().try_for_each(|e| e.check_turn_start(true));
            }
            _ if inside => return Err(format!("on_turn_start allows only {ALLOWED}")),
            _ => {}
        }
        self.children().try_for_each(|e| e.check_turn_start(inside))
    }

    /// Refuses an `until_save` with a `dc` below 1, or with none anywhere but a direct element
    /// of a saving throw's `on_failure`, in this effect and every effect nested in it.
    pub fn check_repeat_dc(&self) -> Result<(), String> {
        self.check_repeat_dc_under(false)
    }

    fn check_repeat_dc_under(&self, under_save: bool) -> Result<(), String> {
        match self {
            Effect::Condition(c) => {
                check_escape_dc(c.escape, under_save)?;
                c.duration.check_repeat_dc(under_save)?;
                check_damage_ending(&c.duration, c.ends_on_damage)?;
                c.while_.iter().try_for_each(|m| check_ward_ending(&m.target, c.ends_on_damage))?;
            }
            Effect::TimedModifier(m) => {
                m.duration.check_repeat_dc(under_save)?;
                check_damage_ending(&m.duration, m.ends_on_damage)?;
                check_ward_ending(&m.target, m.ends_on_damage)?;
                check_escape_dc(m.escape, under_save)?;
                if m.escape.is_some() && !m.target.takes_turn_start() {
                    return Err("a modifier's escape belongs on a turn_start or source_turn_start modifier".into());
                }
                if m.escape.is_some() && m.source_ability.is_none() {
                    return Err("a modifier's escape needs a source_ability".into());
                }
            }
            Effect::SavingThrow(s) => {
                s.check_repeat_damage()?;
                let escapes = s.on_failure.iter().filter(|e| match e {
                    Effect::Condition(c) => c.escape.is_some(),
                    Effect::TimedModifier(m) => m.escape.is_some(),
                    Effect::Grapple(_) => true,
                    _ => false,
                });
                if escapes.count() > 1 {
                    return Err("a saving throw's on_failure takes one escape".into());
                }
            }
            _ => {}
        }
        let under_save_below = matches!(self, Effect::SavingThrow(_));
        self.children().try_for_each(|e| e.check_repeat_dc_under(under_save_below))
    }

    /// Whether this effect, or one nested in it, lasts for the triggering attack.
    pub fn holds_triggering_attack(&self) -> bool {
        let own = match self {
            Effect::TimedModifier(m) => matches!(m.duration, Duration::TriggeringAttack),
            Effect::Condition(c) => matches!(c.duration, Duration::TriggeringAttack),
            Effect::SavingThrow(s) => s.save_count.iter().flat_map(|c| &c.conditions).any(|c| matches!(c.duration, Duration::TriggeringAttack)),
            _ => false,
        };
        own || self.children().any(Effect::holds_triggering_attack)
    }

    /// Every cast in this effect and the effects nested in it: a `cast`, the casts a
    /// multiattack's steps name, and any in a summon's stat block template.
    pub fn casts(&self, out: &mut Vec<Cast>) {
        match self {
            Effect::Cast(c) => out.push(c.clone()),
            Effect::Multiattack(m) => m.steps.iter().for_each(|step| step.casts(out)),
            Effect::Summon(s) => casts_in_json(&s.stat_block, out),
            _ => {}
        }
        self.children().for_each(|e| e.casts(out));
    }
}

impl MultiattackStep {
    fn casts(&self, out: &mut Vec<Cast>) {
        match self {
            MultiattackStep::Action { cast, .. } => out.extend(cast.iter().cloned()),
            MultiattackStep::Choice { options, .. } => out.extend(options.iter().filter_map(|o| o.cast.clone())),
            MultiattackStep::Alternatives { sets } => sets.iter().flatten().for_each(|step| step.casts(out)),
        }
    }
}

/// Every cast in a list of effects, at any depth.
pub fn casts_in(effects: &[Effect]) -> Vec<Cast> {
    let mut out = Vec::new();
    effects.iter().for_each(|e| e.casts(&mut out));
    out
}

/// Casts inside a summon's stat block template, which is held as untyped JSON.
fn casts_in_json(value: &serde_json::Value, out: &mut Vec<Cast>) {
    match value {
        serde_json::Value::Object(map) => {
            if map.contains_key("spell_id") {
                if let Ok(cast) = serde_json::from_value(value.clone()) {
                    out.push(cast);
                }
            }
            map.values().for_each(|v| casts_in_json(v, out));
        }
        serde_json::Value::Array(items) => items.iter().for_each(|v| casts_in_json(v, out)),
        _ => {}
    }
}

/// Resource map for usage tracking on a combatant.
pub type Resources = crate::FastMap<String, i32>;

#[cfg(test)]
mod tests {
    use super::*;

    fn zone_around(inner: serde_json::Value) -> Effect {
        serde_json::from_value(serde_json::json!({"zone": {"area": {"emanation": {"radius": 10}}, "origin": "self_", "on": ["end_turn"], "effect": inner}}))
            .expect("a zone parses")
    }

    #[test]
    fn actions_takes_only_none_and_none_stays_off_the_targets_that_read_a_number() {
        assert!(check_die_target(&ModifierTarget::Actions, &ModifierChange::None).is_ok());
        assert_eq!(check_die_target(&ModifierTarget::Actions, &ModifierChange::Add(1)).unwrap_err(), "actions takes only the change none");
        for target in [ModifierTarget::Speed, ModifierTarget::ArmorClass, ModifierTarget::AttackRolls] {
            let refused = check_die_target(&target, &ModifierChange::None).unwrap_err();
            assert!(refused.contains("the change none belongs to"), "{refused}");
        }
    }

    #[test]
    fn a_bad_change_inside_while_is_refused_with_the_condition() {
        let effect: Effect = serde_json::from_value(serde_json::json!({"condition": {"condition": "poisoned", "duration": "until_end_of_turn",
            "while": [{"target": "speed", "change": "none"}]}}))
        .unwrap();
        assert!(effect.check_dice().unwrap_err().contains("the change none belongs to"));
    }

    fn held_by_save() -> serde_json::Value {
        serde_json::json!({"condition": {"condition": "paralyzed", "duration": {"until_save": {"ability": "wis", "dc": 15, "concentration": true}}}})
    }

    #[test]
    fn walkers_that_visit_a_zone_see_its_inner_effect() {
        let attack = serde_json::json!({"attack": {"modifier": 0, "damage": [], "target_count": 1}});
        assert!(zone_around(attack).rolls_against_target());

        let roll = serde_json::json!({"roll_modifier": {"lighting": "sunlight", "disposition": "advantage", "target": "attack_rolls"}});
        assert_eq!(zone_around(roll).roll_modifier_path().as_deref(), Some(".effect"));

        assert_eq!(zone_around(held_by_save()).concentration_save_path().as_deref(), Some(".effect"));

        let triggering = serde_json::json!({"condition": {"condition": "prone", "duration": "triggering_attack"}});
        assert!(zone_around(triggering).holds_triggering_attack());

        let bad_dice = serde_json::json!({"timed_modifier": {"target": "speed", "change": {"add_dice": "1d4"}, "duration": {"rounds": 1}}});
        assert!(zone_around(bad_dice).check_dice().is_err());

        let unanchored = serde_json::json!({"condition": {"condition": "prone", "duration": {"until_save": {"ability": "wis"}}}});
        assert!(zone_around(unanchored).check_repeat_dc().is_err());

        assert!(zone_around(serde_json::json!("break_concentration")).check_breaks(false).is_ok());

        let nested = serde_json::json!({"saving_throw": {"ability": "wis", "dc": 0, "half_on_success": false, "no_damage_on_success": false, "damage": [],
            "on_failure": [{"zone": {"area": {"emanation": {"radius": 5}}, "origin": "self_", "on": ["end_turn"], "effect": "break_concentration"}}]}});
        assert!(zone_around(nested).check_zones(true).is_err(), "a zone inside a zone's effect is refused");
    }

    #[test]
    fn a_zones_inner_summon_and_condition_are_seen_like_an_areas() {
        assert!(zone_around(held_by_save()).applies_condition());

        let summon = serde_json::json!({"summon": {"count": 1, "stat_block": {"id": "x"}}});
        assert!(serde_json::from_value::<Effect>(summon.clone()).unwrap().check_summons(Some(0)).is_err(), "the bare summon is refused");
        let in_zone = zone_around(summon);
        assert!(in_zone.holds_summon());
        let err = in_zone.check_summons(Some(0)).unwrap_err();
        assert!(err.contains("inside a zone"), "a summon inside a zone is refused as such, not for its stat block: {err}");
    }

    #[test]
    fn a_timed_modifiers_on_end_list_is_searched_for_the_triggering_attack() {
        let rider = serde_json::json!({"condition": {"condition": "prone", "duration": "triggering_attack"}});
        let timed: Effect = serde_json::from_value(
            serde_json::json!({"timed_modifier": {"target": "speed", "change": {"add": -10}, "duration": {"rounds": 1}, "on_end": [rider]}}),
        )
        .unwrap();
        assert!(timed.holds_triggering_attack());
    }

    #[test]
    fn recharge_minimum_accepts_ranges_and_single_values() {
        assert_eq!(recharge_minimum("5-6"), Some(5));
        assert_eq!(recharge_minimum("2-6"), Some(2));
        assert_eq!(recharge_minimum("6"), Some(6));
        assert_eq!(recharge_minimum("4"), Some(4));
    }

    #[test]
    fn recharge_minimum_rejects_everything_else() {
        for bad in ["", "1", "7", "1-6", "7-6", "5-5", "4-5", "+5", "05-6", "five", "5-6-6", "-6"] {
            assert_eq!(recharge_minimum(bad), None, "{bad}");
        }
    }

    #[test]
    fn unparseable_recharge_dice_fail_at_load() {
        assert!(serde_json::from_str::<Usage>(r#"{"recharge":{"dice":"1d6"}}"#).is_err());
        let ok: Usage = serde_json::from_str(r#"{"recharge":{"dice":"3-6"}}"#).unwrap();
        assert!(matches!(ok, Usage::Recharge { dice, .. } if dice == "3-6"));
        let default: Usage = serde_json::from_str(r#"{"recharge":{}}"#).unwrap();
        assert!(matches!(default, Usage::Recharge { dice, .. } if dice == "5-6"));
    }

    #[test]
    fn lighting_meets_its_own_key_sunlight_meets_bright_light_and_darkness_meets_dim_light() {
        use Lighting::*;
        let all = [Unspecified, DimLight, BrightLight, Sunlight, Darkness];
        let met = [(DimLight, DimLight), (BrightLight, BrightLight), (Sunlight, BrightLight), (Sunlight, Sunlight), (Darkness, Darkness), (Darkness, DimLight)];
        for setting in all {
            for required in all {
                assert_eq!(setting.meets(required), met.contains(&(setting, required)), "{setting:?} meets {required:?}");
            }
        }
    }

    #[test]
    fn normal_lighting_loads_as_unspecified() {
        assert_eq!(serde_json::from_str::<Lighting>(r#""normal""#).unwrap(), Lighting::Unspecified);
        assert_eq!(serde_json::to_string(&Lighting::Unspecified).unwrap(), r#""unspecified""#);
        assert_eq!(serde_json::from_str::<Lighting>(r#""dim_light""#).unwrap(), Lighting::DimLight);
        assert_eq!(serde_json::from_str::<Lighting>(r#""darkness""#).unwrap(), Lighting::Darkness);
    }
}
