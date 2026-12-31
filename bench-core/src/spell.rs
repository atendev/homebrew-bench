//! Engine-owned spell effects file model.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::rules_vintage::RulesVintage;
use crate::effect::{Duration, Effect, MustSee};
use crate::stat_block::{DamageType, IntakeFlag};
use crate::FastMap;

/// Upcast or slot-level scaling rule. It names exactly one of `effect_index`, an entry of
/// `effects`, or `delayed_index`, an entry of `delayed`. The one exception: an `extra_targets`
/// rule on an entry with empty `effects` and `delayed` names neither and raises `target_count`.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ScalingRule {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect_index: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delayed_index: Option<usize>,
    pub per_slot: Scaling,
}

/// What one slot level above the spell's own level adds to its effect.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Scaling {
    /// Adds dice of the same size to the damage entry of `damage_type` (else the
    /// first one), or to Heal or TempHp dice. Looks inside an Area.
    ExtraDice {
        dice: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        damage_type: Option<DamageType>,
    },
    /// Adds a flat amount to Heal, TempHp or the first damage entry.
    ExtraModifier { amount: i32 },
    /// Raises `target_count` on an Attack or Area; other effects already take every target passed.
    ExtraTargets { count: u32 },
    /// Appends copies of the effect, as for darts and rays.
    ExtraEffects { count: u32 },
}

/// Which cast targets a delayed effect lands on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DelayTrigger {
    /// Every target of the cast.
    Always,
    /// Each target the attack at `effect_index` hit.
    Hit,
    /// Each target that failed the save at `effect_index`.
    FailedSave,
}

/// An effect that resolves after the cast, from the `DelayedEffects` rules vintage on (ADR 0005).
/// `delay` is `instant`, `until_end_of_next_turn` or `rounds: N`.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct DelayedEffect {
    pub delay: Duration,
    pub effect: Effect,
    /// Required in an entry; optional to serde so saves from before it still load.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(required)]
    pub trigger: Option<DelayTrigger>,
    /// The entry of `effects` whose per-target outcome the trigger reads.
    #[serde(default, skip_serializing_if = "is_first")]
    pub effect_index: usize,
}

fn is_first(index: &usize) -> bool {
    *index == 0
}

/// What one cast costs in time; `Long` is a minute or more.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CastingTime {
    Action,
    BonusAction,
    Reaction,
    Long,
}

impl CastingTime {
    pub fn as_str(self) -> &'static str {
        match self {
            CastingTime::Action => "action",
            CastingTime::BonusAction => "bonus_action",
            CastingTime::Reaction => "reaction",
            CastingTime::Long => "long",
        }
    }

    /// The stat block section a cast of this length belongs in; `None` for `long`.
    pub fn section(self) -> Option<&'static str> {
        match self {
            CastingTime::Action => Some("actions"),
            CastingTime::BonusAction => Some("bonus_actions"),
            CastingTime::Reaction => Some("reactions"),
            CastingTime::Long => None,
        }
    }
}

/// The `source` value of an entry the user pasted.
pub const HOMEBREW_SOURCE: &str = "homebrew";

/// The action a repeating spell's grant costs on the caster's later turns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RepeatCost {
    BonusAction,
    Action,
}

/// One entry in `data/spells/effects.json`, or one homebrew spell file.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SpellEffect {
    pub id: String,
    pub name: String,
    /// `homebrew` for a pasted spell, else the SRD edition.
    pub source: String,
    /// The user's text, verbatim. Required when `source` is `homebrew`, refused otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pasted_source: Option<String>,
    /// The spell's own level; 0 is a cantrip.
    pub level: u8,
    pub casting_time: CastingTime,
    pub concentration: bool,
    /// The most target ids a cast takes at the spell's own level; `extra_targets` on an effect
    /// with no count of its own, or an index-free `extra_targets` rule on an entry with no effects
    /// and no delayed effects, raises it. Absent, every id passed is taken (ADR 0023).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_count: Option<u32>,
    /// What the text asks the caster to see; absent when it asks nothing (ADR 0017).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub must_see: Option<MustSee>,
    #[serde(deserialize_with = "checked_effects")]
    pub effects: Vec<Effect>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scaling: Vec<ScalingRule>,
    #[serde(default, skip_serializing_if = "Vec::is_empty", deserialize_with = "checked_delayed")]
    pub delayed: Vec<DelayedEffect>,
    /// While the spell lasts, the caster may spend this action on its later turns to repeat
    /// `effects` at the cast level (ADR 0030). Concentration spells only.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "checked_repeat")]
    pub repeat: Option<RepeatCost>,
    /// Sentences the engine does not model, which the agent resolves.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub agent_clauses: Vec<String>,
    /// What a higher slot does that the engine does not apply, for the agent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upcast_clause: Option<String>,
    /// What intake inferred or found unclear. Homebrew only, and a flag never blocks (ADR 0021).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub intake_flags: Vec<IntakeFlag>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

impl SpellEffect {
    /// Parses one entry and applies the checks serde can't: `pasted_source` and `intake_flags` go
    /// with `homebrew` only, no flag is blank, each delayed effect has a trigger and an allowed
    /// delay, and each scaling rule names one effect.
    pub fn parse(value: serde_json::Value) -> Result<Self, String> {
        let spell: Self = serde_json::from_value(value).map_err(|e| e.to_string())?;
        spell.check_source()?;
        spell.check_roll_modifiers()?;
        spell.check_magic_resistance()?;
        spell.check_concentration_saves()?;
        spell.check_choice()?;
        spell.check_delayed()?;
        spell.check_scaling()?;
        spell.check_summons()?;
        crate::effect::check_sight_key(spell.must_see, spell.all_effects()).map_err(|e| format!("spell {}: {e}", spell.id))?;
        for variant in spell.variants() {
            variant.check_target_count()?;
            variant.check_zones()?;
            variant.check_repeat()?;
        }
        Ok(spell)
    }

    /// The top-level effects and the delayed ones.
    fn all_effects(&self) -> impl Iterator<Item = &Effect> {
        self.effects.iter().chain(self.delayed.iter().map(|d| &d.effect))
    }

    /// Refuses a pasted text that says "you can see" or "you see" when the entry doesn't say what
    /// the caster must see (ADR 0021). Read for a `--spell` file only, never for a save.
    fn check_sight_stated(&self) -> Result<(), String> {
        let Some(pasted) = &self.pasted_source else { return Ok(()) };
        if self.must_see.is_some() || self.all_effects().any(Effect::holds_sight_teleport) {
            return Ok(());
        }
        let text = pasted.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
        // "See or hear" asks no sight, since the engine has no hearing.
        let says = |phrase: &str| {
            text.match_indices(phrase).any(|(at, _)| {
                let rest = &text[at + phrase.len()..];
                !rest.starts_with(char::is_alphabetic) && !rest.starts_with(" or hear")
            })
        };
        match ["you can see", "you see"].into_iter().find(|p| says(p)) {
            Some(phrase) => Err(format!(
                "spell {} says \"{phrase}\": set must_see to target, point or nothing, or set needs_sight on its teleport",
                self.id
            )),
            None => Ok(()),
        }
    }

    /// Whether a slot above the spell's level changes its effect or its clause text.
    pub fn has_upcast_rule(&self) -> bool {
        fn grows(effect: &Effect) -> bool {
            matches!(effect, Effect::Summon(s) if s.scales_with_cast_level()) || effect.children().any(grows)
        }
        !self.scaling.is_empty() || self.upcast_clause.is_some() || self.effects.iter().any(grows)
    }

    /// The entry once per option of its choice, or itself.
    fn variants(&self) -> Vec<Self> {
        crate::effect::variants(&self.effects).into_iter().map(|effects| Self { effects, ..self.clone() }).collect()
    }

    /// The options of the entry's `choose_one`, empty when it has none.
    pub fn choice_ids(&self) -> Vec<String> {
        crate::effect::first_choice(&self.effects).map_or_else(Vec::new, crate::effect::ChooseOne::ids)
    }

    /// A choice is in `effects` only, and not in a reaction spell, whose live use can't name one.
    fn check_choice(&self) -> Result<(), String> {
        let at = |e: String| format!("spell {}: {e}", self.id);
        crate::effect::check_choices(&self.effects).map_err(at)?;
        let mut found = 0;
        self.delayed.iter().try_for_each(|d| d.effect.check_choices_at(Some("a delayed effect"), &mut found)).map_err(at)?;
        if self.casting_time == CastingTime::Reaction && !self.choice_ids().is_empty() {
            return Err(at("a reaction spell can't hold a choose_one: a reaction has no way to name the option".into()));
        }
        Ok(())
    }

    /// Refuses a roll modifier anywhere in the entry: it is a trait effect, and a spell's
    /// Advantage or Disadvantage is a `timed_modifier` (ADR 0005).
    fn check_roll_modifiers(&self) -> Result<(), String> {
        let found = self
            .effects
            .iter()
            .enumerate()
            .find_map(|(i, e)| e.roll_modifier_path().map(|rest| format!("effects[{i}]{rest}")))
            .or_else(|| self.delayed.iter().enumerate().find_map(|(i, d)| d.effect.roll_modifier_path().map(|rest| format!("delayed[{i}]{rest}"))));
        match found {
            Some(path) => Err(format!(
                "spell {} {path} holds a roll_modifier, which is a trait effect; a spell's Advantage or Disadvantage is a timed_modifier with change advantage or disadvantage",
                self.id
            )),
            None => Ok(()),
        }
    }

    fn check_magic_resistance(&self) -> Result<(), String> {
        let effects = self.effects.iter().chain(self.delayed.iter().map(|d| &d.effect));
        match effects.map(Effect::held_resistance).find_map(|n| n) {
            Some(name) => Err(format!("spell {} holds {name}, which is a trait effect", self.id)),
            None => Ok(()),
        }
    }

    /// A concentration spell that is only a damaging blast at the cast, as a folded mechanic
    /// leaves it (ADR 0005): its concentration holds nothing, so replacing it loses nothing.
    /// A single-target spell does not count: a partly modeled one, like Mind Spike, keeps
    /// something the engine does not track.
    pub fn is_concentration_blast(&self) -> bool {
        let blast = |e: &Effect| {
            let Effect::Area(area) = e else { return false };
            matches!(&*area.effect, Effect::SavingThrow(save) if !save.damage.is_empty() && save.on_failure.is_empty() && save.repeat_damage.is_empty())
        };
        self.concentration && self.repeat.is_none() && self.delayed.is_empty() && !self.effects.is_empty() && self.effects.iter().all(blast)
    }

    /// Refuses an `until_save` with `concentration: true` in an entry whose own `concentration`
    /// is false: a spell that never takes concentration can never lose it (ADR 0005).
    fn check_concentration_saves(&self) -> Result<(), String> {
        if self.concentration {
            return Ok(());
        }
        let found = self
            .effects
            .iter()
            .enumerate()
            .find_map(|(i, e)| e.concentration_save_path().map(|rest| format!("effects[{i}]{rest}")))
            .or_else(|| self.delayed.iter().enumerate().find_map(|(i, d)| d.effect.concentration_save_path().map(|rest| format!("delayed[{i}]{rest}"))));
        match found {
            Some(path) => Err(format!(
                "spell {} {path} has an until_save with concentration: true, but the spell's concentration is false; set the entry's concentration to true, or drop the flag",
                self.id
            )),
            None => Ok(()),
        }
    }

    /// A zone is a top-level effect with a moment, held by concentration or a duration (ADR 0025).
    fn check_zones(&self) -> Result<(), String> {
        let mut zones = false;
        for (i, effect) in self.effects.iter().enumerate() {
            effect.check_zones(true).and_then(|()| effect.check_grapples()).and_then(|()| effect.check_breaks(false)).and_then(|()| effect.check_bands(false)).and_then(|()| effect.check_immunity(false)).map_err(|e| format!("spell {} effects[{i}]: {e}", self.id))?;
            if matches!(effect, Effect::Zone(z) if z.while_able || z.needs_sight) {
                return Err(format!("spell {} effects[{i}]: while_able and needs_sight belong to a trait aura", self.id));
            }
            if let Effect::Zone(zone) = effect {
                zones = true;
                if let Some(d) = &zone.duration {
                    if !matches!(d, Duration::Rounds(_) | Duration::Minutes(_) | Duration::Hours(_) | Duration::Days(_)) {
                        return Err(format!("spell {} effects[{i}] is a zone with duration {d:?}; use rounds, minutes, hours or days", self.id));
                    }
                }
                if zone.duration.is_none() && !self.concentration {
                    return Err(format!("spell {} effects[{i}] is a zone with no duration, so the spell needs concentration: true", self.id));
                }
            }
        }
        for (i, delayed) in self.delayed.iter().enumerate() {
            if delayed.effect.holds_grapple() {
                return Err(format!("spell {} delayed[{i}]: a delayed effect may not hold a grapple", self.id));
            }
            delayed.effect.check_zones(false).and_then(|()| delayed.effect.check_breaks(false)).and_then(|()| delayed.effect.check_bands(true)).and_then(|()| delayed.effect.check_immunity(false)).map_err(|e| format!("spell {} delayed[{i}]: {e}", self.id))?;
        }
        self.check_zone_moves()?;
        if zones && self.target_count.is_some() {
            return Err(format!("spell {} has a zone, whose area governs who is affected, so it takes no spell-level target_count", self.id));
        }
        Ok(())
    }

    /// One spell holds at most one kind of spell-granted action, and only while concentrating (ADR 0025).
    fn check_zone_moves(&self) -> Result<(), String> {
        let moves: Vec<crate::effect::ZoneMove> = self.effects.iter().filter_map(|e| if let Effect::Zone(z) = e { z.move_ } else { None }).collect();
        if moves.windows(2).any(|pair| pair[0] != pair[1]) {
            return Err(format!("spell {} has zones with different move values; one spell holds one kind of move", self.id));
        }
        if !moves.iter().any(|m| *m != crate::effect::ZoneMove::WithCaster) {
            return Ok(());
        }
        if !self.concentration {
            return Err(format!("spell {} grants an action, so it must be a concentration spell: repeat and an action or bonus_action move end with concentration", self.id));
        }
        if self.repeat.is_some() {
            return Err(format!("spell {} has both repeat and a granted move; a spell takes one of them", self.id));
        }
        Ok(())
    }

    /// Refuses a `summon` that breaks the loader rules: a formula that does not read, a count
    /// over 10 at the largest inputs, or a stat block that does not load.
    fn check_summons(&self) -> Result<(), String> {
        if let Some(i) = self.delayed.iter().position(|d| d.effect.holds_summon()) {
            return Err(format!("spell {} delayed[{i}] holds a summon; a summon belongs in effects, not a delayed effect", self.id));
        }
        self.effects.iter().try_for_each(|e| e.check_summons(Some(self.level))).map_err(|e| format!("spell {}: {e}", self.id))
    }

    /// Refuses a `repeat` the engine cannot play: a spell that is not concentration (the engine
    /// ends a grant only on concentration loss), one with nothing to repeat, a delayed effect,
    /// or any effect other than an attack or a saving throw, alone or in an area.
    fn check_repeat(&self) -> Result<(), String> {
        if self.repeat.is_none() {
            return Ok(());
        }
        let id = &self.id;
        if !self.concentration {
            return Err(format!("spell {id} repeats, so it must be a concentration spell: the engine ends the repeat when concentration ends"));
        }
        if self.effects.is_empty() {
            return Err(format!("spell {id} repeats but has no effects to repeat"));
        }
        if !self.delayed.is_empty() {
            return Err(format!("spell {id} repeats and has delayed effects; a repeat takes attack and saving_throw effects only"));
        }
        let repeats = |e: &Effect| {
            let e = match e {
                Effect::Area(area) => &*area.effect,
                e => e,
            };
            matches!(e, Effect::Attack(_) | Effect::SavingThrow(_))
        };
        match self.effects.iter().position(|e| !repeats(e)) {
            Some(i) => Err(format!("spell {id} effects[{i}] cannot repeat; a repeat takes attack and saving_throw effects only, alone or in an area")),
            None => Ok(()),
        }
    }

    fn check_delayed(&self) -> Result<(), String> {
        for (i, delayed) in self.delayed.iter().enumerate() {
            let at = format!("spell {} delayed[{i}]", self.id);
            let Some(trigger) = delayed.trigger else {
                return Err(format!("{at} needs a trigger: always, hit or failed_save"));
            };
            match delayed.delay {
                Duration::Instant => {}
                Duration::UntilEndOfNextTurn | Duration::Rounds(1..) => {
                    if matches!(delayed.effect, Effect::Area(_)) {
                        return Err(format!("{at} is an area, and only an instant delayed effect may be an area"));
                    }
                }
                _ => return Err(format!("{at} has delay {:?}; use instant, until_end_of_next_turn or rounds: N", delayed.delay)),
            }
            delayed.effect.check_dice().map_err(|e| format!("{at}: {e}"))?;
            let named = self.effects.get(delayed.effect_index);
            if named.is_none() && (delayed.effect_index > 0 || trigger != DelayTrigger::Always) {
                return Err(format!("{at} has effect_index {}, which is out of range", delayed.effect_index));
            }
            let fits = match (trigger, named) {
                (DelayTrigger::Always, _) => true,
                (DelayTrigger::Hit, Some(effect)) => matches!(rolled(effect), Effect::Attack(_)),
                (DelayTrigger::FailedSave, Some(effect)) => matches!(rolled(effect), Effect::SavingThrow(_)),
                (_, None) => false,
            };
            if !fits {
                return Err(format!("{at} has a trigger that effects[{}] can't meet: hit needs an attack and failed_save a saving_throw", delayed.effect_index));
            }
        }
        Ok(())
    }

    fn check_scaling(&self) -> Result<(), String> {
        for (i, rule) in self.scaling.iter().enumerate() {
            let (field, index, len) = match (rule.effect_index, rule.delayed_index) {
                (Some(index), None) => ("effect_index", index, self.effects.len()),
                (None, Some(index)) => ("delayed_index", index, self.delayed.len()),
                (None, None) if self.raises_cap(rule) => continue,
                _ => {
                    return Err(format!(
                        "spell {} scaling[{i}] must name exactly one of effect_index or delayed_index; only an extra_targets rule on an entry with no effects and no delayed effects may name neither",
                        self.id
                    ))
                }
            };
            if index >= len {
                return Err(format!("spell {} scaling[{i}] has {field} {index}, which is out of range", self.id));
            }
            let target = match rule.delayed_index {
                Some(_) => &self.delayed[index].effect,
                None => &self.effects[index],
            };
            if matches!(rolled(target), Effect::ChooseOne(_)) {
                return Err(format!("spell {} scaling[{i}] may not point at a choose_one", self.id));
            }
            if rolled(target).holds_hit_point_bands() {
                return Err(format!("spell {} scaling[{i}] may not point at a Hit Point bands element", self.id));
            }
            if rule.delayed_index.is_some() && matches!(rule.per_slot, Scaling::ExtraEffects { .. }) {
                return Err(format!("spell {} scaling[{i}] can't add extra_effects to a delayed effect", self.id));
            }
            self.check_rule_grows(i, rule, target)?;
        }
        Ok(())
    }

    /// Refuses a dice or modifier rule that changes nothing in the effect it names.
    fn check_rule_grows(&self, i: usize, rule: &ScalingRule, target: &Effect) -> Result<(), String> {
        let mut probe = target.clone();
        let adds = match &rule.per_slot {
            Scaling::ExtraDice { dice, damage_type } if scaling::add_dice(&mut probe, dice, *damage_type, 1, RulesVintage::CURRENT).is_none() => {
                let kind = damage_type.and_then(|t| Some(format!(" {}", serde_json::to_value(t).ok()?.as_str()?)));
                format!("{dice}{}", kind.unwrap_or_default())
            }
            Scaling::ExtraModifier { amount } if !scaling::add_modifier(&mut probe, *amount, RulesVintage::CURRENT) => {
                format!("a modifier of {amount}")
            }
            _ => return Ok(()),
        };
        Err(format!(
            "spell {} scaling[{i}] adds {adds} but grows nothing there; fix the rule's die size or damage_type, or write the text in upcast_clause and drop the rule",
            self.id
        ))
    }

    fn check_source(&self) -> Result<(), String> {
        match (self.source == HOMEBREW_SOURCE, &self.pasted_source) {
            (true, None) => Err(format!("spell {} is homebrew and needs pasted_source", self.id)),
            (false, Some(_)) => Err(format!("spell {} has pasted_source but its source is not homebrew", self.id)),
            _ => Ok(()),
        }?;
        if !self.is_homebrew() && !self.intake_flags.is_empty() {
            return Err(format!("spell {} has intake_flags but its source is not homebrew", self.id));
        }
        for (i, flag) in self.intake_flags.iter().enumerate() {
            for (field, value) in [("path", &flag.path), ("note", &flag.note)] {
                if value.trim().is_empty() {
                    return Err(format!("spell {} intake_flags.{i} has a blank {field}", self.id));
                }
            }
        }
        Ok(())
    }

    fn check_target_count(&self) -> Result<(), String> {
        let open_rules = self
            .scaling
            .iter()
            .filter(|r| self.raises_cap(r))
            .count();
        if open_rules > 1 {
            return Err(format!("spell {} has {open_rules} extra_targets rules that raise the cap (on effects with no count of their own, or on an entry with no effects), and takes at most one", self.id));
        }
        let Some(cap) = self.target_count else {
            return match open_rules {
                0 => Ok(()),
                _ => Err(format!("spell {} has an extra_targets rule that raises the cap and needs target_count", self.id)),
            };
        };
        if cap == 0 {
            return Err(format!("spell {} has target_count 0, and it must be at least 1", self.id));
        }
        if self.effects.iter().any(|e| matches!(e, Effect::Area(_))) {
            return Err(format!("spell {} has an area effect, whose own target_count governs, so it takes no spell-level target_count", self.id));
        }
        let top = if self.level == 0 { 0 } else { self.level.max(9) };
        // A save's stored spell may hold a dice rule that only its older vintage can apply, and no
        // dice or modifier rule moves a target count.
        let mut counted = self.clone();
        counted.scaling.retain(|r| matches!(r.per_slot, Scaling::ExtraTargets { .. } | Scaling::ExtraEffects { .. }));
        for level in self.level..=top {
            let cast = scaling::scaled_effects(&counted, level, RulesVintage::CURRENT)?;
            let cap = scaling::target_cap(self, level).unwrap_or(cap);
            for effect in &cast {
                if let Effect::Attack(a) = effect {
                    if a.target_count > cap {
                        return Err(format!("spell {} has target_count {cap} at level {level}, below an attack's {}", self.id, a.target_count));
                    }
                }
            }
        }
        Ok(())
    }

    pub fn is_homebrew(&self) -> bool {
        self.source == HOMEBREW_SOURCE
    }

    /// Whether `rule` raises the spell-level cap: an `extra_targets` rule on an effect with no
    /// count of its own, or an index-free one on an entry with no effects and no delayed effects.
    pub fn raises_cap(&self, rule: &ScalingRule) -> bool {
        if !matches!(rule.per_slot, Scaling::ExtraTargets { .. }) {
            return false;
        }
        match (rule.effect_index, rule.delayed_index) {
            (Some(i), None) => self.effects.get(i).is_some_and(|e| !e.has_own_target_count()),
            (None, None) => self.effects.is_empty() && self.delayed.is_empty(),
            _ => false,
        }
    }

    /// Whether casting this spell with a level `level` slot is an upcast its `cast` does not declare:
    /// a homebrew spell takes a slot above its own level only on a cast marked `upcast` (ADR 0022).
    pub fn is_undeclared_upcast(&self, cast: &crate::effect::Cast, level: u8) -> bool {
        self.is_homebrew() && level > self.level && !cast.upcast
    }

    /// Hash of the entry as stored, so two versions of one homebrew file can be told apart.
    pub fn fingerprint(&self) -> String {
        crate::encounter::tamper_hash(&serde_json::to_value(self).unwrap_or_default())
    }

    /// The fingerprint as a log header prints it, with a count of the intake flags when there are any.
    pub fn log_stamp(&self) -> String {
        let fingerprint = self.fingerprint();
        match self.intake_flags.len() {
            0 => format!("fingerprint {fingerprint}"),
            1 => format!("fingerprint {fingerprint}, 1 intake flag"),
            n => format!("fingerprint {fingerprint}, {n} intake flags"),
        }
    }

    /// Whether the spell makes an attack roll or forces a save, so the caster needs a save DC and attack bonus.
    pub fn rolls_against_targets(&self) -> bool {
        self.effects.iter().chain(self.delayed.iter().map(|d| &d.effect)).any(Effect::rolls_against_target)
    }
}

/// The attack or save an effect rolls, looking inside an area.
fn rolled(effect: &Effect) -> &Effect {
    match effect {
        Effect::Area(area) => rolled(&area.effect),
        other => other,
    }
}

fn checked_effects<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Vec<Effect>, D::Error> {
    let effects = Vec::<Effect>::deserialize(deserializer)?;
    effects.iter().try_for_each(Effect::check_dice).map_err(serde::de::Error::custom)?;
    crate::effect::variants(&effects).iter().flatten().try_for_each(Effect::check_repeat_dc).map_err(serde::de::Error::custom)?;
    Ok(effects)
}

fn checked_delayed<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Vec<DelayedEffect>, D::Error> {
    let delayed = Vec::<DelayedEffect>::deserialize(deserializer)?;
    delayed
        .iter()
        .try_for_each(|d| d.delay.check_repeat_dc(false).and_then(|()| d.effect.check_repeat_dc()))
        .map_err(serde::de::Error::custom)?;
    Ok(delayed)
}

fn checked_repeat<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<RepeatCost>, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Option::<RepeatCost>::deserialize(&value).map_err(|_| serde::de::Error::custom(format!("repeat is \"bonus_action\" or \"action\", not {value}")))
}

/// The embedded spell effects file, parsed once and keyed by spell id.
fn catalog() -> Result<&'static FastMap<String, SpellEffect>, &'static str> {
    static CACHE: OnceLock<Result<FastMap<String, SpellEffect>, String>> = OnceLock::new();
    CACHE.get_or_init(|| parse_catalog(crate::embedded::spell_effects_json())).as_ref().map_err(String::as_str)
}

pub(crate) fn parse_catalog(text: &str) -> Result<FastMap<String, SpellEffect>, String> {
    let value: serde_json::Value = serde_json::from_str(text).map_err(|e| format!("invalid spell effects json: {e}"))?;
    let mut map = FastMap::default();
    if let Some(obj) = value.as_object() {
        for (key, entry_value) in obj {
            let spell = SpellEffect::parse(entry_value.clone()).map_err(|e| format!("spell {key} invalid: {e}"))?;
            map.insert(key.clone(), spell);
        }
    }
    Ok(map)
}

/// Every spell lookup goes through a book: an encounter's homebrew entries first, then the SRD effects file.
#[derive(Clone, Copy)]
pub struct SpellBook<'a> {
    srd: &'static FastMap<String, SpellEffect>,
    homebrew: &'a [SpellEffect],
    vintage: RulesVintage,
}

impl<'a> SpellBook<'a> {
    /// A book over the SRD entries and `homebrew`. Fails when the embedded effects file is unusable.
    pub fn new(homebrew: &'a [SpellEffect]) -> Result<Self, &'static str> {
        Ok(Self { srd: catalog()?, homebrew, vintage: RulesVintage::CURRENT })
    }

    /// A book of `homebrew` alone, for the unreachable case where the embedded SRD file is unusable.
    pub fn homebrew_only(homebrew: &'a [SpellEffect]) -> Self {
        static NONE: OnceLock<FastMap<String, SpellEffect>> = OnceLock::new();
        Self { srd: NONE.get_or_init(Default::default), homebrew, vintage: RulesVintage::CURRENT }
    }

    /// A book with no homebrew entries.
    pub fn srd() -> Result<SpellBook<'static>, &'static str> {
        SpellBook::new(&[])
    }

    /// The book of an encounter of `vintage`: the casts bound from it scale and bind as that
    /// encounter runs them.
    pub fn as_of(self, vintage: RulesVintage) -> Self {
        Self { vintage, ..self }
    }

    pub fn vintage(&self) -> RulesVintage {
        self.vintage
    }

    pub fn get(&self, id: &str) -> Option<&'a SpellEffect> {
        self.homebrew.iter().find(|s| s.id == id).or_else(|| self.srd.get(id))
    }

    pub fn contains(&self, id: &str) -> bool {
        self.get(id).is_some()
    }

    /// Every SRD entry in the effects file, in id order.
    pub fn srd_entries(&self) -> Vec<&'static SpellEffect> {
        let mut entries: Vec<&SpellEffect> = self.srd.values().collect();
        entries.sort_by(|a, b| a.id.cmp(&b.id));
        entries
    }
}

/// Serde check for `EncounterState.homebrew_spells`, so a save can't shadow an SRD spell, repeat an id
/// or carry an entry that is not homebrew.
pub(crate) fn checked_homebrew<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Vec<SpellEffect>, D::Error> {
    let spells = Vec::<SpellEffect>::deserialize(deserializer)?;
    check_homebrew_list(&spells).map_err(serde::de::Error::custom)?;
    Ok(spells)
}

/// The loader's rules for a list already parsed: every entry homebrew, no SRD id, no id twice.
pub fn check_homebrew_list(spells: &[SpellEffect]) -> Result<(), String> {
    let srd = catalog()?;
    for (i, spell) in spells.iter().enumerate() {
        spell.check_source()?;
        spell.check_roll_modifiers()?;
        spell.check_concentration_saves()?;
        spell.check_choice()?;
        spell.variants().iter().try_for_each(SpellEffect::check_target_count)?;
        spell.check_summons()?;
        if !spell.is_homebrew() {
            return Err(format!("spell {} has source {}, and a homebrew spell must be homebrew", spell.id, spell.source));
        }
        if srd.contains_key(&spell.id) {
            return Err(format!("homebrew spell id {} is an SRD spell id", spell.id));
        }
        if spells[..i].iter().any(|s| s.id == spell.id) {
            return Err(format!("homebrew spell id {} appears twice", spell.id));
        }
    }
    Ok(())
}

/// Reads homebrew spell files for `--spell`. A file that is not a homebrew entry, an id equal to an
/// SRD id, and two files with one id are each an error naming the file and the id.
pub fn load_homebrew<P: AsRef<std::path::Path>>(paths: &[P]) -> Result<Vec<SpellEffect>, String> {
    let srd = catalog().map_err(str::to_string)?;
    let mut loaded: Vec<(String, SpellEffect)> = Vec::new();
    for path in paths {
        let name = path.as_ref().display().to_string();
        let text = std::fs::read_to_string(path).map_err(|e| format!("{name}: failed to read: {e}"))?;
        let value: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("{name}: invalid json: {e}"))?;
        let spell = SpellEffect::parse(value).map_err(|e| format!("{name}: {e}"))?;
        spell.check_sight_stated().map_err(|e| format!("{name}: {e}"))?;
        if spell.source != HOMEBREW_SOURCE {
            return Err(format!("{name}: spell {} has source {}, and a spell file must be homebrew", spell.id, spell.source));
        }
        if srd.contains_key(&spell.id) {
            return Err(format!("{name}: homebrew id {} is an SRD spell id, so pick a different id", spell.id));
        }
        if let Some((first, _)) = loaded.iter().find(|(_, s)| s.id == spell.id) {
            return Err(format!("{name}: homebrew id {} is already loaded from {first}", spell.id));
        }
        loaded.push((name, spell));
    }
    Ok(loaded.into_iter().map(|(_, s)| s).collect())
}

pub(crate) mod scaling;

#[cfg(test)]
mod tests;
