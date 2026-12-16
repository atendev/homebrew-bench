//! Engine-owned spell effects file model.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::effect::{Duration, Effect};
use crate::stat_block::{DamageType, IntakeFlag};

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

/// An effect that resolves after the cast, with `settings.delayed_effects` (ADR 0005).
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
    #[serde(deserialize_with = "checked_effects")]
    pub effects: Vec<Effect>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scaling: Vec<ScalingRule>,
    #[serde(default, skip_serializing_if = "Vec::is_empty", deserialize_with = "checked_delayed")]
    pub delayed: Vec<DelayedEffect>,
    /// While the spell lasts, the caster gets a Bonus Action on its later turns that repeats
    /// `effects` at the cast level (ADR 0030). Concentration spells only.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub repeat: bool,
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
        spell.check_concentration_saves()?;
        spell.check_target_count()?;
        spell.check_delayed()?;
        spell.check_zones()?;
        spell.check_scaling()?;
        spell.check_summons()?;
        spell.check_repeat()?;
        Ok(spell)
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
            effect.check_zones(true).and_then(|()| effect.check_breaks(false)).map_err(|e| format!("spell {} effects[{i}]: {e}", self.id))?;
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
            delayed.effect.check_zones(false).and_then(|()| delayed.effect.check_breaks(false)).map_err(|e| format!("spell {} delayed[{i}]: {e}", self.id))?;
        }
        if zones && self.target_count.is_some() {
            return Err(format!("spell {} has a zone, whose area governs who is affected, so it takes no spell-level target_count", self.id));
        }
        Ok(())
    }

    /// Refuses a `summon` that breaks the loader rules: a formula that does not read, a count
    /// over 10 at the largest inputs, or a stat block that does not load.
    fn check_summons(&self) -> Result<(), String> {
        if let Some(i) = self.delayed.iter().position(|d| d.effect.holds_summon()) {
            return Err(format!("spell {} delayed[{i}] holds a summon; a summon belongs in effects, not a delayed effect", self.id));
        }
        self.effects.iter().try_for_each(Effect::check_summons).map_err(|e| format!("spell {}: {e}", self.id))
    }

    /// Refuses a `repeat` the engine cannot play: a spell that is not concentration (the engine
    /// ends a grant only on concentration loss), one with nothing to repeat, a delayed effect,
    /// or any effect other than an attack or a saving throw.
    fn check_repeat(&self) -> Result<(), String> {
        if !self.repeat {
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
        match self.effects.iter().position(|e| !matches!(e, Effect::Attack(_) | Effect::SavingThrow(_))) {
            Some(i) => Err(format!("spell {id} effects[{i}] cannot repeat; a repeat takes attack and saving_throw effects only")),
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
            if rule.delayed_index.is_some() && matches!(rule.per_slot, Scaling::ExtraEffects { .. }) {
                return Err(format!("spell {} scaling[{i}] can't add extra_effects to a delayed effect", self.id));
            }
        }
        Ok(())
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
        for level in self.level..=top {
            let cast = crate::engine::cast_effects(self, level, None).map_err(|e| e.to_string())?;
            let cap = cast.target_cap.unwrap_or(cap);
            for effect in &cast.effects {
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
    effects.iter().try_for_each(Effect::check_repeat_dc).map_err(serde::de::Error::custom)?;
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

/// The embedded spell effects file, parsed once and keyed by spell id.
fn catalog() -> Result<&'static HashMap<String, SpellEffect>, &'static str> {
    static CACHE: OnceLock<Result<HashMap<String, SpellEffect>, String>> = OnceLock::new();
    CACHE
        .get_or_init(|| {
            let value: serde_json::Value = serde_json::from_str(crate::embedded::spell_effects_json()).map_err(|e| format!("invalid spell effects json: {e}"))?;
            let mut map = HashMap::new();
            if let Some(obj) = value.as_object() {
                for (key, entry_value) in obj {
                    let spell = SpellEffect::parse(entry_value.clone()).map_err(|e| format!("spell {key} invalid: {e}"))?;
                    map.insert(key.clone(), spell);
                }
            }
            Ok(map)
        })
        .as_ref()
        .map_err(String::as_str)
}

/// Every spell lookup goes through a book: an encounter's homebrew entries first, then the SRD effects file.
#[derive(Clone, Copy)]
pub struct SpellBook<'a> {
    srd: &'static HashMap<String, SpellEffect>,
    homebrew: &'a [SpellEffect],
}

impl<'a> SpellBook<'a> {
    /// A book over the SRD entries and `homebrew`. Fails when the embedded effects file is unusable.
    pub fn new(homebrew: &'a [SpellEffect]) -> Result<Self, &'static str> {
        Ok(Self { srd: catalog()?, homebrew })
    }

    /// A book of `homebrew` alone, for the unreachable case where the embedded SRD file is unusable.
    pub fn homebrew_only(homebrew: &'a [SpellEffect]) -> Self {
        static NONE: OnceLock<HashMap<String, SpellEffect>> = OnceLock::new();
        Self { srd: NONE.get_or_init(HashMap::new), homebrew }
    }

    /// A book with no homebrew entries.
    pub fn srd() -> Result<SpellBook<'static>, &'static str> {
        SpellBook::new(&[])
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
        spell.check_target_count()?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn effects_file() -> serde_json::Value {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("workspace root")
            .to_path_buf();
        let path = root.join("data/spells/effects.json");
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
        serde_json::from_str(&text)
            .unwrap_or_else(|e| panic!("effects.json is not valid json: {e}"))
    }

    fn entries() -> Vec<SpellEffect> {
        let value = effects_file();
        value
            .as_object()
            .expect("object")
            .values()
            .map(|v| serde_json::from_value(v.clone()).expect("valid entry"))
            .collect()
    }

    fn die_size(dice: &str) -> u32 {
        crate::effect::parse_dice(dice)
            .unwrap_or_else(|| panic!("{dice} does not parse"))
            .1
    }

    fn sizes(effect: &Effect) -> Vec<(Option<DamageType>, u32)> {
        match effect {
            Effect::Attack(a) => a
                .damage
                .iter()
                .map(|d| (Some(d.damage_type), die_size(&d.dice)))
                .collect(),
            Effect::SavingThrow(s) => s
                .damage
                .iter()
                .map(|d| (Some(d.damage_type), die_size(&d.dice)))
                .collect(),
            Effect::Damage(d) => vec![(Some(d.damage_type), die_size(&d.dice))],
            Effect::Heal(h) => h.dice.iter().map(|d| (None, die_size(d))).collect(),
            Effect::TempHp(t) => vec![(None, die_size(&t.dice))],
            Effect::TimedModifier(m) => match &m.target {
                crate::effect::ModifierTarget::ExtraDamage { dice, damage_type, .. } => vec![(Some(*damage_type), die_size(dice))],
                _ => vec![],
            },
            Effect::Area(a) => sizes(&a.effect),
            Effect::Zone(z) => sizes(&z.effect),
            _ => vec![],
        }
    }

    fn every_dice(value: &serde_json::Value, out: &mut Vec<String>) {
        match value {
            serde_json::Value::Object(map) => {
                if let Some(dice) = map.get("dice").and_then(serde_json::Value::as_str) {
                    out.push(dice.to_string());
                }
                map.values().for_each(|v| every_dice(v, out));
            }
            serde_json::Value::Array(items) => items.iter().for_each(|v| every_dice(v, out)),
            _ => {}
        }
    }

    #[test]
    fn every_dice_string_in_the_file_parses() {
        let mut dice = Vec::new();
        every_dice(&effects_file(), &mut dice);
        let bad: Vec<_> = dice
            .iter()
            .filter(|d| crate::effect::parse_dice(d).is_none())
            .collect();
        assert!(bad.is_empty(), "unparseable dice: {bad:?}");
    }

    #[test]
    fn every_scaling_rule_fits_the_effect_it_names() {
        let mut faults = Vec::new();
        for spell in entries() {
            for rule in &spell.scaling {
                let named = match (rule.effect_index, rule.delayed_index) {
                    (Some(i), _) => spell.effects.get(i),
                    (None, Some(i)) => spell.delayed.get(i).map(|d| &d.effect),
                    (None, None) if spell.raises_cap(rule) => continue,
                    (None, None) => None,
                };
                let Some(effect) = named else {
                    faults.push(format!("{}: {rule:?} names no effect", spell.id));
                    continue;
                };
                let inner = match effect {
                    Effect::Area(a) => a.effect.as_ref(),
                    Effect::Zone(z) => z.effect.as_ref(),
                    other => other,
                };
                let fits = match &rule.per_slot {
                    Scaling::ExtraDice { dice, damage_type } => {
                        let size = die_size(dice);
                        let targets = sizes(effect);
                        let target = targets
                            .iter()
                            .find(|(t, _)| damage_type.is_some() && t == damage_type)
                            .or(targets.first());
                        target.is_some_and(|(_, s)| *s == size)
                    }
                    Scaling::ExtraModifier { .. } => matches!(
                        inner,
                        Effect::Heal(_)
                            | Effect::TempHp(_)
                            | Effect::Damage(_)
                            | Effect::Attack(_)
                            | Effect::SavingThrow(_)
                    ),
                    Scaling::ExtraTargets { .. } | Scaling::ExtraEffects { .. } => true,
                };
                if !fits {
                    faults.push(format!(
                        "{}: {rule:?} does not fit its effect",
                        spell.id
                    ));
                }
            }
        }
        assert!(faults.is_empty(), "{}", faults.join("\n"));
    }

    #[test]
    fn effects_file_validates_against_schema() {
        let value = effects_file();
        let map = value.as_object().expect("effects.json must be an object");
        let mut failures = Vec::new();
        for (key, entry_value) in map {
            let result = SpellEffect::parse(entry_value.clone());
            if let Err(e) = result {
                failures.push(format!("{key}: {e}"));
            }
        }
        if !failures.is_empty() {
            panic!(
                "{} spell effect entries failed schema validation:\n{}",
                failures.len(),
                failures.join("\n")
            );
        }
    }

    #[test]
    fn the_entry_check_refuses_unmodelable_delayed_effects_and_scaling_rules() {
        let damage = serde_json::json!({"damage": {"dice": "1d4", "type": "acid", "magical": true}});
        let area = serde_json::json!({"area": {"area": {"sphere": {"radius": 5}}, "origin": "target_creature", "effect": damage}});
        let entry = |delayed: serde_json::Value, scaling: serde_json::Value| {
            let mut value = srd_entry();
            value["effects"] = serde_json::json!([damage]);
            value["delayed"] = delayed;
            value["scaling"] = scaling;
            SpellEffect::parse(value)
        };
        let one = |delay: serde_json::Value, effect: &serde_json::Value| serde_json::json!([{"delay": delay, "effect": effect, "trigger": "always"}]);
        let none = serde_json::json!([]);
        assert!(entry(one(serde_json::json!("until_end_of_next_turn"), &damage), none.clone()).is_ok());
        let missing = entry(serde_json::json!([{"delay": "until_end_of_next_turn", "effect": damage}]), none.clone()).unwrap_err();
        for word in ["trigger", "always", "hit", "failed_save"] {
            assert!(missing.contains(word), "{missing}");
        }
        assert!(entry(one(serde_json::json!({"minutes": 1}), &damage), none.clone()).unwrap_err().contains("delay"));
        assert!(entry(one(serde_json::json!({"rounds": 2}), &area), none.clone()).unwrap_err().contains("area"));
        let rule = serde_json::json!({"extra_dice": {"dice": "1d4"}});
        for scaling in [serde_json::json!([{"effect_index": 0, "delayed_index": 0, "per_slot": rule}]), serde_json::json!([{"per_slot": rule}])] {
            assert!(entry(none.clone(), scaling).unwrap_err().contains("exactly one"));
        }
        assert!(entry(none.clone(), serde_json::json!([{"delayed_index": 0, "per_slot": rule}])).unwrap_err().contains("out of range"));
        let far = serde_json::json!([{"delay": "instant", "effect": damage, "trigger": "always", "effect_index": 1}]);
        assert!(entry(far, none).unwrap_err().contains("out of range"));
    }

    fn srd_entry() -> serde_json::Value {
        effects_file()["shield"].clone()
    }

    fn sunlight() -> serde_json::Value {
        serde_json::json!({"roll_modifier": {"lighting": "sunlight", "disposition": "disadvantage", "target": "attack_rolls"}})
    }

    fn with_effects(entry: serde_json::Value, effects: serde_json::Value) -> Result<SpellEffect, String> {
        let mut entry = entry;
        entry["effects"] = effects;
        SpellEffect::parse(entry)
    }

    #[test]
    fn a_roll_modifier_in_a_spell_is_refused_in_every_position() {
        let damage = serde_json::json!({"damage": {"dice": "1d4", "type": "acid", "magical": true}});
        let timed = |on_end: serde_json::Value| serde_json::json!({"timed_modifier": {"target": "armor_class", "change": {"add": 1}, "duration": {"rounds": 1}, "on_end": on_end}});
        let cases = [
            ("effects[1]", serde_json::json!([damage, sunlight()])),
            ("effects[1].on_hit[0]", serde_json::json!([damage, {"attack": {"damage": [], "modifier": 0, "range": [120, 120], "target_count": 1, "on_hit": [sunlight()]}}])),
            ("effects[0].on_failure[0]", serde_json::json!([{"saving_throw": {"ability": "dex", "damage": [], "dc": 0, "half_on_success": false, "no_damage_on_success": false, "on_failure": [sunlight()]}}])),
            ("effects[0].effect", serde_json::json!([{"area": {"area": {"sphere": {"radius": 10}}, "origin": "target_point", "effect": sunlight()}}])),
            ("effects[0].on_end[0]", serde_json::json!([timed(serde_json::json!([sunlight()]))])),
        ];
        for entry in [srd_entry(), homebrew_entry()] {
            for (path, effects) in &cases {
                let err = with_effects(entry.clone(), effects.clone()).unwrap_err();
                assert!(err.contains(&entry["id"].as_str().unwrap().to_string()) && err.contains(path), "{path}: {err}");
                assert!(err.contains("timed_modifier") && err.contains("advantage") && err.contains("disadvantage"), "{path}: {err}");
            }
            let mut delayed = entry.clone();
            delayed["delayed"] = serde_json::json!([{"delay": "instant", "effect": sunlight(), "trigger": "always"}]);
            let err = SpellEffect::parse(delayed).unwrap_err();
            assert!(err.contains("delayed[0]") && err.contains("timed_modifier"), "{err}");
        }
    }

    #[test]
    fn a_timed_modifier_with_advantage_still_loads_in_a_spell() {
        let advantage = serde_json::json!([{"timed_modifier": {"target": "attack_rolls", "change": "advantage", "duration": {"rounds": 1}}}]);
        assert!(with_effects(homebrew_entry(), advantage).is_ok());
    }

    #[test]
    fn a_concentration_tied_repeat_save_needs_a_concentration_spell() {
        let tied = serde_json::json!({"until_save": {"ability": "wis", "concentration": true}});
        let held = |duration: serde_json::Value| serde_json::json!({"condition": {"condition": "paralyzed", "duration": duration}});
        let save = |on_failure: serde_json::Value| serde_json::json!({"saving_throw": {"ability": "wis", "dc": 0, "half_on_success": false, "no_damage_on_success": true, "damage": [], "on_failure": [on_failure]}});
        let timed = |on_end: serde_json::Value| serde_json::json!({"timed_modifier": {"target": "armor_class", "change": {"add": 1}, "duration": "permanent", "on_end": on_end}});
        let cases = [
            ("effects[0].on_failure[0]", serde_json::json!([save(held(tied.clone()))])),
            ("effects[0].on_failure[0]", serde_json::json!([save(serde_json::json!({"timed_modifier": {"target": "speed", "change": {"add": -10}, "duration": tied.clone()}}))])),
            ("effects[0].effect.on_failure[0]", serde_json::json!([{"area": {"area": {"sphere": {"radius": 10}}, "origin": "target_point", "effect": save(held(tied.clone()))}}])),
            ("effects[0].on_failure[0].on_end[0]", serde_json::json!([save(timed(serde_json::json!([held(serde_json::json!({"until_save": {"ability": "wis", "dc": 15, "concentration": true}}))])))])),
        ];
        for entry in [srd_entry(), homebrew_entry()] {
            for (path, effects) in &cases {
                let mut off = entry.clone();
                off["concentration"] = false.into();
                let err = with_effects(off.clone(), effects.clone()).unwrap_err();
                assert!(err.contains(entry["id"].as_str().unwrap()) && err.contains("concentration"), "{path}: {err}");
                assert!(err.contains("effects[0]") && err.contains("until_save"), "{path}: {err}");
                let mut on = entry.clone();
                on["concentration"] = true.into();
                with_effects(on, effects.clone()).unwrap_or_else(|e| panic!("{path}: {e}"));
            }
            let mut delayed = entry.clone();
            delayed["concentration"] = false.into();
            delayed["delayed"] = serde_json::json!([{"delay": "instant", "effect": held(serde_json::json!({"until_save": {"ability": "wis", "dc": 15, "concentration": true}})), "trigger": "always"}]);
            let err = SpellEffect::parse(delayed.clone()).unwrap_err();
            assert!(err.contains("delayed[0]") && err.contains("until_save"), "{err}");
            delayed["concentration"] = true.into();
            SpellEffect::parse(delayed).unwrap();
        }
        let mut off = homebrew_entry();
        off["concentration"] = false.into();
        let untied = serde_json::json!([save(held(serde_json::json!({"until_save": {"ability": "wis", "concentration": false}})))]);
        with_effects(off, untied).unwrap();
    }

    #[test]
    fn a_spell_list_with_a_tied_save_in_a_non_concentration_entry_is_refused() {
        let mut entry = homebrew_entry();
        entry["concentration"] = false.into();
        entry["effects"] = serde_json::json!([{"saving_throw": {"ability": "wis", "dc": 0, "half_on_success": false, "no_damage_on_success": true, "damage": [], "on_failure": [{"condition": {"condition": "paralyzed", "duration": {"until_save": {"ability": "wis", "concentration": true}}}}]}}]);
        let err = serde_json::from_value::<SpellEffect>(entry).map(|s| check_homebrew_list(&[s])).unwrap().unwrap_err();
        assert!(err.contains("until_save") && err.contains("concentration"), "{err}");
    }

    fn homebrew_entry() -> serde_json::Value {
        let mut entry = srd_entry();
        entry["id"] = "ward-of-embers".into();
        entry["source"] = "homebrew".into();
        entry["pasted_source"] = "Ward of Embers. 1st-level abjuration...".into();
        entry
    }

    #[test]
    fn every_srd_entry_has_a_casting_time() {
        for (key, value) in effects_file().as_object().expect("object") {
            assert!(value.get("casting_time").is_some(), "{key} has no casting_time");
        }
    }

    fn until_saves(value: &serde_json::Value, found: &mut Vec<serde_json::Value>) {
        match value {
            serde_json::Value::Object(map) => {
                for (key, inner) in map {
                    if key == "until_save" {
                        found.push(inner.clone());
                    }
                    until_saves(inner, found);
                }
            }
            serde_json::Value::Array(items) => items.iter().for_each(|i| until_saves(i, found)),
            _ => {}
        }
    }

    #[test]
    fn an_srd_end_of_turn_save_that_ends_the_spell_is_an_until_save_or_a_named_exception() {
        let srd: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../data/srd/2024/5e-SRD-Spells.json")).expect("srd spells");
        let effects = effects_file();
        let effects = effects.as_object().expect("object");
        // power-word-stun: its stun hangs on a 150 HP threshold the vocabulary cannot state, and it has no modeled effect.
        let exceptions = ["power-word-stun"];
        let mut seen = vec![];
        for spell in &srd {
            let id = spell["index"].as_str().unwrap();
            let Some(entry) = effects.get(id) else { continue };
            let text = spell["description"].as_str().unwrap_or_default().split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
            let ends_on_success = ["ending the spell on itself on a success", "ending the effect on itself on a success", "ending the condition on itself on a success"]
                .iter()
                .any(|phrase| text.contains(phrase));
            if !(text.contains("at the end of each of its turns") && ends_on_success) {
                continue;
            }
            seen.push(id.to_string());
            let mut found = vec![];
            until_saves(entry, &mut found);
            if exceptions.contains(&id) {
                assert!(found.is_empty(), "{id} is on the exception list but holds an until_save; drop it from the list");
            } else {
                assert!(!found.is_empty(), "{id} has an end-of-turn save in its SRD text but no until_save");
            }
        }
        for id in exceptions {
            assert!(seen.iter().any(|s| s == id), "{id} no longer matches the scan; drop it from the exception list");
        }
        for id in ["hold-person", "hold-monster", "slow", "sunburst"] {
            assert!(seen.iter().any(|s| s == id), "{id} was not caught by the scan");
        }
    }

    fn holds_an_area(value: &serde_json::Value) -> bool {
        match value {
            serde_json::Value::Object(map) => {
                map.get("area").and_then(|a| a.as_object()).is_some_and(|a| a.contains_key("origin")) || map.values().any(holds_an_area)
            }
            serde_json::Value::Array(items) => items.iter().any(holds_an_area),
            _ => false,
        }
    }

    #[test]
    fn an_srd_spell_that_hits_each_creature_in_a_shaped_area_carries_an_area_effect() {
        let srd: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../data/srd/2024/5e-SRD-Spells.json")).expect("srd spells");
        let effects = effects_file();
        let effects = effects.as_object().expect("object");
        let shapes = ["cone", "line", "sphere", "cube", "cylinder", "emanation"];
        let mut seen = vec![];
        for spell in &srd {
            let id = spell["index"].as_str().unwrap();
            let Some(entry) = effects.get(id) else { continue };
            let has_effects = entry["effects"].as_array().is_some_and(|e| !e.is_empty());
            let text = spell["description"].as_str().unwrap_or_default().split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
            let hits_a_shaped_area = ["each creature in a ", "each creature in the "].iter().any(|lead| {
                text.match_indices(lead).any(|(at, _)| {
                    let sentence = text[at..].split('.').next().unwrap_or_default();
                    sentence.split(|c: char| !c.is_alphabetic()).any(|word| shapes.contains(&word))
                })
            });
            if hits_a_shaped_area && has_effects {
                seen.push(id.to_string());
                assert!(holds_an_area(&entry["effects"]), "{id} hits each creature in a shaped area but its effects hold no Area");
            }
        }
        for id in ["fireball", "lightning-bolt", "shatter", "burning-hands", "cone-of-cold"] {
            assert!(seen.iter().any(|s| s == id), "{id} was not caught by the scan");
        }
    }

    #[test]
    fn the_four_srd_blast_spells_pin_their_srd_shapes_and_origins() {
        let effects = effects_file();
        for (id, shape, origin) in [
            ("fireball", serde_json::json!({"sphere": {"radius": 20}}), "target_point"),
            ("shatter", serde_json::json!({"sphere": {"radius": 10}}), "target_point"),
            ("burning-hands", serde_json::json!({"cone": {"size": 15}}), "self_"),
            ("lightning-bolt", serde_json::json!({"line": {"length": 100, "width": 5}}), "self_"),
        ] {
            let entry = &effects[id];
            let list = entry["effects"].as_array().unwrap_or_else(|| panic!("{id} effects"));
            assert_eq!(list.len(), 1, "{id}");
            let area = &list[0]["area"];
            assert_eq!(area["area"], shape, "{id} shape");
            assert_eq!(area["origin"], origin, "{id} origin");
            assert!(area["effect"].get("saving_throw").is_some(), "{id} keeps its save as the Area's inner effect");
            assert!(area.get("target_count").is_none(), "{id} leaves target_count unset");
            assert_eq!(entry["scaling"][0]["effect_index"], 0, "{id} scaling stays on effect 0");
        }
    }

    fn cast_json(id: &str, level: u8) -> serde_json::Value {
        let spell = SpellEffect::parse(effects_file()[id].clone()).unwrap_or_else(|e| panic!("{id}: {e}"));
        let cast = crate::engine::cast_effects(&spell, level, None).unwrap_or_else(|e| panic!("{id}: {e}"));
        serde_json::to_value(&cast.effects).expect("effects serialize")
    }

    fn save_of(effect: &serde_json::Value) -> &serde_json::Value {
        effect.get("area").map_or(effect, |a| &a["effect"]).get("saving_throw").unwrap_or_else(|| panic!("a saving throw in {effect}"))
    }

    fn dice_of(effect: &serde_json::Value) -> Vec<(String, String)> {
        save_of(effect)["damage"]
            .as_array()
            .expect("damage")
            .iter()
            .map(|d| (d["dice"].as_str().unwrap().to_string(), d["type"].as_str().unwrap().to_string()))
            .collect()
    }

    #[test]
    fn the_plain_save_damage_spells_pin_their_srd_numbers_and_upcast_dice() {
        let effects = effects_file();
        let own = |s: &str, t: &str| (s.to_string(), t.to_string());
        for (id, level, ability, base, cap, shape, origin, upcast) in [
            ("flame-strike", 5, "dex", vec![own("5d6", "fire"), own("5d6", "radiant")], None, Some(serde_json::json!({"cylinder": {"radius": 10, "height": 40}})), "target_point", vec![own("6d6", "fire"), own("6d6", "radiant")]),
            ("circle-of-death", 6, "con", vec![own("8d8", "necrotic")], None, Some(serde_json::json!({"sphere": {"radius": 60}})), "target_point", vec![own("10d8", "necrotic")]),
            ("freezing-sphere", 6, "con", vec![own("10d6", "cold")], None, Some(serde_json::json!({"sphere": {"radius": 60}})), "target_point", vec![own("11d6", "cold")]),
            ("fire-storm", 7, "dex", vec![own("7d10", "fire")], None, Some(serde_json::json!({"cube": {"size": 20}})), "target_point", vec![own("7d10", "fire")]),
            ("thunderwave", 1, "con", vec![own("2d8", "thunder")], None, Some(serde_json::json!({"cube": {"size": 15}})), "self_", vec![own("3d8", "thunder")]),
            ("harm", 6, "con", vec![own("14d6", "necrotic")], Some(1), None, "", vec![own("14d6", "necrotic")]),
            ("blight", 4, "con", vec![own("8d8", "necrotic")], Some(1), None, "", vec![own("9d8", "necrotic")]),
            ("inflict-wounds", 1, "con", vec![own("2d10", "necrotic")], Some(1), None, "", vec![own("3d10", "necrotic")]),
        ] {
            let entry = &effects[id];
            assert_eq!(entry["level"], level, "{id} level");
            assert_eq!(entry["concentration"], false, "{id}");
            assert_eq!(entry.get("target_count").and_then(|c| c.as_u64()), cap, "{id} target cap");
            let at_level = cast_json(id, level);
            assert_eq!(at_level.as_array().unwrap().len(), 1, "{id}");
            let effect = &at_level[0];
            let save = save_of(effect);
            assert_eq!(save["ability"], ability, "{id} save ability");
            assert_eq!(save["half_on_success"], true, "{id} half on success");
            assert_eq!(save["no_damage_on_success"], false, "{id}");
            assert_eq!(dice_of(effect), base, "{id} base damage");
            match shape {
                Some(shape) => {
                    assert_eq!(effect["area"]["area"], shape, "{id} shape");
                    assert_eq!(effect["area"]["origin"], origin, "{id} origin");
                    assert!(effect["area"]["target_count"].is_null(), "{id} leaves the area's target_count unset");
                }
                None => assert!(effect.get("area").is_none(), "{id} is a single-target save"),
            }
            assert_eq!(dice_of(&cast_json(id, level + 1)[0]), upcast, "{id} one slot higher");
        }
    }

    #[test]
    fn thunderwave_pushes_ten_feet_on_a_failed_save_and_harm_leaves_the_hit_point_maximum_to_a_clause() {
        let at_level = cast_json("thunderwave", 1);
        assert_eq!(save_of(&at_level[0])["on_failure"], serde_json::json!([{"forced_move": {"feet": 10, "direction": "push"}}]));
        let harm = &effects_file()["harm"];
        assert!(harm["agent_clauses"].to_string().contains("Hit Point maximum"));
    }

    #[test]
    fn the_four_spells_the_vocabulary_cannot_express_stay_out() {
        let effects = effects_file();
        for id in ["eldritch-blast", "sorcerous-burst", "weird", "delayed-blast-fireball"] {
            assert!(effects.get(id).is_none(), "{id} needs vocabulary we do not have; see ticket 077");
        }
    }

    fn failure_of(id: &str, level: u8) -> Vec<serde_json::Value> {
        let cast = cast_json(id, level);
        save_of(&cast[0])["on_failure"].as_array().unwrap_or_else(|| panic!("{id} has an on_failure list")).clone()
    }

    #[test]
    fn the_save_or_suck_condition_spells_pin_their_save_condition_and_duration() {
        let effects = effects_file();
        let conc = serde_json::json!("concentration");
        let wis_conc = serde_json::json!({"until_save": {"ability": "wis", "concentration": true}});
        let until = |c: &str, d: &serde_json::Value, id: &str| serde_json::json!({"condition": {"condition": c, "duration": d, "source_ability": id}});
        for (id, level, ability, concentration, cap, conditions) in [
            ("banishment", 4, "cha", true, Some(1), vec![until("incapacitated", &conc, "banishment")]),
            ("hideous-laughter", 1, "wis", true, Some(1), vec![until("prone", &wis_conc, "hideous-laughter"), until("incapacitated", &wis_conc, "hideous-laughter")]),
            ("blindness-deafness", 2, "con", false, Some(1), vec![until("blinded", &serde_json::json!({"until_save": {"ability": "con"}}), "blindness-deafness")]),
            ("color-spray", 1, "con", false, None, vec![until("blinded", &serde_json::json!("until_end_of_source_next_turn"), "color-spray")]),
            ("sunbeam", 6, "con", true, None, vec![until("blinded", &serde_json::json!({"rounds": 1}), "sunbeam")]),
        ] {
            let entry = &effects[id];
            assert_eq!(entry["level"], level, "{id} level");
            assert_eq!(entry["concentration"], concentration, "{id} concentration");
            assert_eq!(entry.get("target_count").and_then(|c| c.as_u64()), cap, "{id} target cap");
            let cast = cast_json(id, level);
            assert_eq!(cast.as_array().unwrap().len(), 1, "{id}");
            assert_eq!(save_of(&cast[0])["ability"], ability, "{id} save ability");
            assert_eq!(failure_of(id, level), conditions, "{id} failed-save conditions");
        }
    }

    #[test]
    fn the_single_target_condition_spells_gain_a_target_per_slot_and_the_areas_keep_their_shape() {
        let effects = effects_file();
        for (id, level) in [("banishment", 4u8), ("hideous-laughter", 1), ("blindness-deafness", 2)] {
            let spell = SpellEffect::parse(effects[id].clone()).unwrap();
            let base = crate::engine::cast_effects(&spell, level, None).unwrap();
            let up = crate::engine::cast_effects(&spell, level + 1, None).unwrap();
            assert_eq!(base.target_cap, Some(1), "{id} base cap");
            assert_eq!(up.target_cap, Some(2), "{id} one slot higher");
        }
        let spray = &cast_json("color-spray", 1)[0];
        assert_eq!(spray["area"]["area"], serde_json::json!({"cone": {"size": 15}}));
        assert_eq!(spray["area"]["origin"], "self_");
        let beam = &cast_json("sunbeam", 6)[0];
        assert_eq!(beam["area"]["area"], serde_json::json!({"line": {"length": 60, "width": 5}}));
        assert_eq!(beam["area"]["origin"], "self_");
        assert_eq!(dice_of(beam), vec![("6d8".to_string(), "radiant".to_string())]);
        assert_eq!(save_of(beam)["half_on_success"], true);
    }

    #[test]
    fn irresistible_dance_charms_pins_speed_and_gives_disadvantage_on_attacks_and_dex_saves_until_the_repeat_save() {
        let failure = failure_of("irresistible-dance", 6);
        let held = serde_json::json!({"until_save": {"ability": "wis", "concentration": true}});
        assert_eq!(failure.len(), 4);
        assert_eq!(failure[0]["condition"]["condition"], "charmed");
        assert_eq!(failure[1]["timed_modifier"]["target"], serde_json::json!("speed"));
        assert_eq!(failure[1]["timed_modifier"]["change"], serde_json::json!({"set": 0}));
        assert_eq!(failure[2]["timed_modifier"]["target"], serde_json::json!("attack_rolls"));
        assert_eq!(failure[2]["timed_modifier"]["change"], "disadvantage");
        assert_eq!(failure[3]["timed_modifier"]["target"], serde_json::json!({"saving_throws": {"ability": "dex"}}));
        assert_eq!(failure[3]["timed_modifier"]["change"], "disadvantage");
        for part in &failure {
            assert_eq!(part.as_object().unwrap().values().next().unwrap()["duration"], held);
        }
        let clauses = effects_file()["irresistible-dance"]["agent_clauses"].to_string();
        assert!(clauses.contains("Advantage on attack rolls against") && clauses.contains("action"));
    }

    #[test]
    fn the_save_or_suck_spells_the_vocabulary_cannot_express_stay_out() {
        let effects = effects_file();
        for id in ["phantasmal-killer", "flesh-to-stone", "eyebite", "divine-word", "maze", "bestow-curse"] {
            assert!(effects.get(id).is_none(), "{id} needs vocabulary we do not have; see ticket 078");
        }
    }

    #[test]
    fn the_converted_srd_entries_tie_their_repeat_save_to_concentration_only_when_the_spell_does() {
        let effects = effects_file();
        for (id, ability, tied, count) in [("hold-person", "wis", true, 1), ("hold-monster", "wis", true, 1), ("slow", "wis", true, 4), ("sunburst", "con", false, 1)] {
            let entry = &effects[id];
            assert_eq!(entry["concentration"], tied, "{id}");
            let mut found = vec![];
            until_saves(entry, &mut found);
            assert_eq!(found.len(), count, "{id}");
            for save in &found {
                assert_eq!(save["ability"], ability, "{id}");
                assert!(save.get("dc").is_none(), "{id} takes its landing save's DC");
                assert_eq!(save.get("concentration").and_then(|c| c.as_bool()).unwrap_or(false), tied, "{id}");
            }
            assert!(!entry.to_string().contains("\"minutes\""), "{id} keeps no minute cap");
        }
    }

    #[test]
    fn no_agent_clause_of_a_converted_srd_entry_or_polymorph_repeats_a_save() {
        let effects = effects_file();
        for id in ["hold-person", "hold-monster", "slow", "sunburst", "polymorph"] {
            for clause in effects[id].get("agent_clauses").and_then(|c| c.as_array()).into_iter().flatten() {
                let clause = clause.as_str().unwrap().to_lowercase();
                assert!(!clause.contains("repeat"), "{id}: {clause}");
            }
        }
        assert!(effects["hold-monster"].get("agent_clauses").is_none());
        assert!(effects["sunburst"].get("agent_clauses").is_none());
    }

    #[test]
    fn a_homebrew_entry_without_a_casting_time_fails_to_parse() {
        let mut entry = homebrew_entry();
        entry.as_object_mut().unwrap().remove("casting_time");
        let err = SpellEffect::parse(entry).unwrap_err();
        assert!(err.contains("casting_time"), "{err}");
    }

    #[test]
    fn pasted_source_goes_with_homebrew_only() {
        assert!(SpellEffect::parse(homebrew_entry()).is_ok());
        let mut missing = homebrew_entry();
        missing.as_object_mut().unwrap().remove("pasted_source");
        assert!(SpellEffect::parse(missing).unwrap_err().contains("needs pasted_source"));
        let mut stray = srd_entry();
        stray["pasted_source"] = "text".into();
        assert!(SpellEffect::parse(stray).unwrap_err().contains("not homebrew"));
    }

    fn flagged(mut entry: serde_json::Value, path: &str, note: &str) -> serde_json::Value {
        entry["intake_flags"] = serde_json::json!([{"path": path, "note": note}]);
        entry
    }

    #[test]
    fn intake_flags_go_with_homebrew_only() {
        let spell = SpellEffect::parse(flagged(homebrew_entry(), "scaling", "no cantrip growth")).expect("parses");
        assert_eq!((spell.intake_flags[0].path.as_str(), spell.intake_flags[0].note.as_str()), ("scaling", "no cantrip growth"));
        let err = SpellEffect::parse(flagged(srd_entry(), "level", "inferred")).unwrap_err();
        assert!(err.contains("intake_flags") && err.contains("not homebrew"), "{err}");
    }

    #[test]
    fn a_blank_intake_flag_path_or_note_fails_to_parse() {
        for (path, note, blank) in [("", "inferred", "path"), ("  \n", "inferred", "path"), ("level", "", "note"), ("level", " \t", "note")] {
            let err = SpellEffect::parse(flagged(homebrew_entry(), path, note)).unwrap_err();
            assert!(err.contains(&format!("intake_flags.0 has a blank {blank}")), "{path:?} {note:?}: {err}");
        }
    }

    #[test]
    fn a_saved_homebrew_list_checks_intake_flags() {
        let mut spell = SpellEffect::parse(homebrew_entry()).unwrap();
        spell.intake_flags.push(crate::stat_block::IntakeFlag { path: "level".into(), note: " ".into() });
        let err = check_homebrew_list(std::slice::from_ref(&spell)).unwrap_err();
        assert!(err.contains("blank note"), "{err}");
    }

    #[test]
    fn an_empty_flag_list_is_not_stored_and_a_flag_changes_the_fingerprint() {
        let plain = SpellEffect::parse(homebrew_entry()).unwrap();
        let mut entry = homebrew_entry();
        entry["intake_flags"] = serde_json::json!([]);
        let empty = SpellEffect::parse(entry).unwrap();
        assert!(serde_json::to_value(&empty).unwrap().get("intake_flags").is_none());
        assert_eq!(empty.fingerprint(), plain.fingerprint());
        let marked = SpellEffect::parse(flagged(homebrew_entry(), "level", "inferred")).unwrap();
        assert_ne!(marked.fingerprint(), plain.fingerprint());
    }

    #[test]
    fn an_undeclared_key_fails_to_parse() {
        let mut entry = srd_entry();
        entry["agent_clause"] = serde_json::json!(["typo"]);
        assert!(SpellEffect::parse(entry).unwrap_err().contains("agent_clause"));
    }

    fn capped_entry(level: u8, target_count: Option<u32>, effects: serde_json::Value, scaling: serde_json::Value) -> serde_json::Value {
        let mut entry = serde_json::json!({
            "id": "grasping-light", "name": "Grasping Light", "source": "homebrew", "pasted_source": "Grasping Light, as pasted",
            "level": level, "casting_time": "action", "concentration": false, "effects": effects, "scaling": scaling,
        });
        if let Some(n) = target_count {
            entry["target_count"] = n.into();
        }
        entry
    }

    fn open_save() -> serde_json::Value {
        serde_json::json!({"saving_throw": {"ability": "wis", "dc": 0, "half_on_success": false, "no_damage_on_success": true, "damage": []}})
    }

    fn attack(target_count: u32) -> serde_json::Value {
        serde_json::json!({"attack": {"modifier": 0, "target_count": target_count, "damage": []}})
    }

    fn more_targets(effect_index: usize) -> serde_json::Value {
        serde_json::json!({"effect_index": effect_index, "per_slot": {"extra_targets": {"count": 1}}})
    }

    #[test]
    fn a_summon_over_the_cap_or_with_a_foreign_reference_is_refused() {
        let summon = |count: serde_json::Value| serde_json::json!([{"summon": {"count": count, "stat_block": {"id": "x"}}}]);
        let err = with_effects(homebrew_entry(), summon(serde_json::json!({"calc": "spellcasting_modifier + 2"}))).unwrap_err();
        assert!(err.contains("at most 10"), "{err}");
        let err = with_effects(homebrew_entry(), summon(serde_json::json!({"calc": "strength"}))).unwrap_err();
        assert!(err.contains("not a cast number"), "{err}");
    }

    fn repeating_entry(effects: serde_json::Value) -> serde_json::Value {
        let mut entry = homebrew_entry();
        entry["concentration"] = true.into();
        entry["repeat"] = true.into();
        entry["effects"] = effects;
        entry
    }

    fn strike() -> serde_json::Value {
        serde_json::json!({"attack": {"modifier": 0, "reach": 5, "target_count": 1, "damage": [{"dice": "1d8", "type": "force", "magical": true}]}})
    }

    #[test]
    fn a_repeat_takes_a_concentration_spell_of_attacks_and_saves() {
        let spell = SpellEffect::parse(repeating_entry(serde_json::json!([strike()]))).unwrap();
        assert!(spell.repeat);
        assert_ne!(spell.fingerprint(), SpellEffect::parse({ let mut e = repeating_entry(serde_json::json!([strike()])); e["repeat"] = false.into(); e }).unwrap().fingerprint());
        let off = SpellEffect::parse(homebrew_entry()).unwrap();
        assert!(!off.repeat && !serde_json::to_string(&off).unwrap().contains("repeat"));
    }

    #[test]
    fn a_repeat_is_refused_without_concentration_effects_or_with_other_effects() {
        let mut entry = repeating_entry(serde_json::json!([strike()]));
        entry["concentration"] = false.into();
        assert!(parse_error(entry).contains("concentration"));
        assert!(parse_error(repeating_entry(serde_json::json!([]))).contains("nothing") || parse_error(repeating_entry(serde_json::json!([]))).contains("no effects"));
        let err = parse_error(repeating_entry(serde_json::json!([strike(), {"damage": {"dice": "1d4", "type": "acid", "magical": true}}])));
        assert!(err.contains("effects[1] cannot repeat"), "{err}");
        let mut delayed = repeating_entry(serde_json::json!([strike()]));
        delayed["delayed"] = serde_json::json!([{"delay": "until_end_of_next_turn", "trigger": "always", "effect": {"damage": {"dice": "1d4", "type": "acid", "magical": true}}}]);
        assert!(parse_error(delayed).contains("delayed"));
    }

    #[test]
    fn a_summon_in_a_delayed_effect_is_refused() {
        let mut entry = homebrew_entry();
        entry["effects"] = serde_json::json!([]);
        entry["delayed"] = serde_json::json!([{"delay": "until_end_of_next_turn", "trigger": "always", "effect": {"summon": {"count": 1, "stat_block": {"id": "x"}}}}]);
        let err = SpellEffect::parse(entry).unwrap_err();
        assert!(err.contains("not a delayed effect"), "{err}");
    }

    fn parse_error(entry: serde_json::Value) -> String {
        SpellEffect::parse(entry).unwrap_err()
    }

    #[test]
    fn a_target_count_of_zero_fails_to_parse() {
        let err = parse_error(capped_entry(1, Some(0), serde_json::json!([open_save()]), serde_json::json!([])));
        assert!(err.contains("target_count 0"), "{err}");
    }

    #[test]
    fn an_area_effect_takes_no_spell_level_cap() {
        let area = serde_json::json!({"area": {"area": {"cone": {"size": 15}}, "origin": "self_", "effect": open_save()}});
        let err = parse_error(capped_entry(1, Some(3), serde_json::json!([area]), serde_json::json!([])));
        assert!(err.contains("area effect"), "{err}");
    }

    #[test]
    fn a_cap_below_an_attacks_count_at_any_cast_level_fails_to_parse() {
        let err = parse_error(capped_entry(1, Some(1), serde_json::json!([attack(2)]), serde_json::json!([])));
        assert!(err.contains("at level 1"), "{err}");
        let err = parse_error(capped_entry(1, Some(2), serde_json::json!([attack(1)]), serde_json::json!([more_targets(0)])));
        assert!(err.contains("at level 3"), "{err}");
        let both = serde_json::json!([attack(1), open_save()]);
        assert!(SpellEffect::parse(capped_entry(1, Some(1), both, serde_json::json!([more_targets(0), more_targets(1)]))).is_ok());
    }

    #[test]
    fn extra_targets_on_an_open_effect_needs_a_cap_and_only_once() {
        let err = parse_error(capped_entry(1, None, serde_json::json!([open_save()]), serde_json::json!([more_targets(0)])));
        assert!(err.contains("needs target_count"), "{err}");
        let err = parse_error(capped_entry(1, Some(2), serde_json::json!([open_save(), open_save()]), serde_json::json!([more_targets(0), more_targets(1)])));
        assert!(err.contains("at most one"), "{err}");
        assert!(SpellEffect::parse(capped_entry(1, None, serde_json::json!([attack(1)]), serde_json::json!([more_targets(0)]))).is_ok());
    }

    #[test]
    fn extra_targets_raises_the_cap_per_slot_only_on_an_open_effect() {
        let cap = |entry: serde_json::Value, level: u8| crate::engine::cast_effects(&SpellEffect::parse(entry).unwrap(), level, None).unwrap().target_cap;
        let open = capped_entry(1, Some(3), serde_json::json!([open_save()]), serde_json::json!([more_targets(0)]));
        assert_eq!((cap(open.clone(), 1), cap(open.clone(), 2), cap(open, 9)), (Some(3), Some(4), Some(11)));
        let own = capped_entry(1, Some(9), serde_json::json!([attack(1)]), serde_json::json!([more_targets(0)]));
        assert_eq!(cap(own, 5), Some(9));
    }

    fn index_free_targets() -> serde_json::Value {
        serde_json::json!({"per_slot": {"extra_targets": {"count": 1}}})
    }

    #[test]
    fn an_effectless_entry_raises_its_cap_with_an_index_free_extra_targets_rule() {
        let cap = |level: u8| {
            let entry = capped_entry(3, Some(1), serde_json::json!([]), serde_json::json!([index_free_targets()]));
            crate::engine::cast_effects(&SpellEffect::parse(entry).unwrap(), level, None).unwrap().target_cap
        };
        assert_eq!((cap(3), cap(4), cap(9)), (Some(1), Some(2), Some(7)));
    }

    #[test]
    fn an_index_free_rule_is_refused_anywhere_but_an_effectless_entry_with_extra_targets() {
        let rule = index_free_targets();
        let err = parse_error(capped_entry(3, Some(1), serde_json::json!([open_save()]), serde_json::json!([rule.clone()])));
        assert!(err.contains("exactly one") && err.contains("no effects and no delayed effects"), "{err}");
        let mut delayed = capped_entry(3, Some(1), serde_json::json!([]), serde_json::json!([rule.clone()]));
        delayed["delayed"] = serde_json::json!([{"delay": "instant", "effect": open_save(), "trigger": "always"}]);
        let err = parse_error(delayed);
        assert!(err.contains("exactly one"), "{err}");
        for other in [serde_json::json!({"extra_dice": {"dice": "1d4"}}), serde_json::json!({"extra_modifier": {"amount": 1}}), serde_json::json!({"extra_effects": {"count": 1}})] {
            let err = parse_error(capped_entry(3, Some(1), serde_json::json!([]), serde_json::json!([{"per_slot": other}])));
            assert!(err.contains("extra_targets rule"), "{err}");
        }
        let err = parse_error(capped_entry(3, None, serde_json::json!([]), serde_json::json!([rule.clone()])));
        assert!(err.contains("needs target_count"), "{err}");
        let err = parse_error(capped_entry(3, Some(1), serde_json::json!([]), serde_json::json!([rule.clone(), rule.clone()])));
        assert!(err.contains("at most one"), "{err}");
    }

    #[test]
    fn fly_is_capped_at_one_and_gains_a_target_per_slot_and_teleport_stays_open() {
        let book = catalog().unwrap();
        let cap = |id: &str, level: u8| crate::engine::cast_effects(&book[id], level, None).unwrap().target_cap;
        assert_eq!((cap("fly", 3), cap("fly", 4), cap("fly", 9)), (Some(1), Some(2), Some(7)));
        assert!(book["fly"].upcast_clause.is_none());
        assert_eq!((cap("teleport", 7), cap("etherealness", 7)), (None, None));
    }

    #[test]
    fn srd_caps_follow_the_rules_text() {
        let book = catalog().unwrap();
        for (id, cap) in [("bless", Some(3)), ("bane", Some(3)), ("hold-person", Some(1)), ("chain-lightning", Some(4)), ("magic-missile", Some(1)),
            ("mass-healing-word", Some(6)), ("prayer-of-healing", Some(5)), ("aid", Some(3)), ("heroes-feast", Some(12)), ("revivify", Some(1)),
            ("fireball", None), ("lightning-bolt", None), ("shatter", None), ("burning-hands", None), ("beacon-of-hope", None), ("fly", Some(1)), ("teleport", None), ("etherealness", None)]
        {
            assert_eq!(book[id].target_count, cap, "{id}");
        }
    }

    #[test]
    fn shield_of_faith_blur_and_holy_aura_are_modeled_as_concentration_modifiers() {
        use crate::effect::Duration;
        let book = catalog().unwrap();
        let modifiers = |id: &str| -> Vec<String> {
            book[id].effects.iter().map(|e| match e {
                Effect::TimedModifier(m) => {
                    assert!(matches!(m.duration, Duration::Concentration), "{id}");
                    assert_eq!(m.source_ability.as_deref(), Some(id), "{id}");
                    format!("{:?} {:?} {:?}", m.target, m.change, m.bearer)
                }
                other => panic!("{id}: {other:?}"),
            }).collect()
        };
        assert_eq!(modifiers("shield-of-faith"), ["ArmorClass Add(2) Target"]);
        assert_eq!(book["shield-of-faith"].target_count, Some(1));
        assert_eq!((book["shield-of-faith"].level, book["shield-of-faith"].casting_time), (1, CastingTime::BonusAction));
        assert_eq!(modifiers("blur"), ["AttacksAgainst Disadvantage Actor"]);
        assert_eq!(book["blur"].level, 2);
        assert_eq!(modifiers("holy-aura"), ["SavingThrows { ability: None } Advantage Target", "AttacksAgainst Disadvantage Target"]);
        assert_eq!((book["holy-aura"].level, book["holy-aura"].target_count), (8, None));
        for id in ["shield-of-faith", "blur", "holy-aura"] {
            assert!(book[id].concentration, "{id}");
        }
    }

    #[test]
    fn spells_that_need_an_on_hit_rider_a_resistance_or_lifesteal_have_no_entry_yet() {
        let book = catalog().unwrap();
        for id in ["hex", "hunters-mark", "divine-smite", "stoneskin", "enlarge-reduce", "vampiric-touch"] {
            assert!(!book.contains_key(id), "{id} has an entry; drop it from this list when its vocabulary lands");
        }
    }

    #[test]
    fn agent_clauses_survive_a_round_trip() {
        let mut entry = homebrew_entry();
        entry["agent_clauses"] = serde_json::json!(["The target glows for a minute."]);
        let spell = SpellEffect::parse(entry).expect("parses");
        assert_eq!(spell.agent_clauses, vec!["The target glows for a minute."]);
        let again = SpellEffect::parse(serde_json::to_value(&spell).unwrap()).expect("round trip");
        assert_eq!(again.agent_clauses, spell.agent_clauses);
        assert_eq!(again.pasted_source, spell.pasted_source);
        assert_eq!(again.casting_time, spell.casting_time);
    }

    #[test]
    fn the_schema_names_every_field() {
        let schema = serde_json::to_value(crate::schema::schema_for::<SpellEffect>()).unwrap();
        let props = schema["properties"].as_object().expect("properties");
        for field in [
            "id", "name", "source", "pasted_source", "level", "casting_time", "concentration",
            "target_count", "effects", "scaling", "delayed", "agent_clauses", "upcast_clause", "intake_flags", "notes",
        ] {
            assert!(props.contains_key(field), "schema lacks {field}");
        }
        assert_eq!(schema["additionalProperties"], serde_json::json!(false));
    }

    fn spell_file(dir: &str, name: &str, entry: &serde_json::Value) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bench-spell-book-{}-{dir}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(name);
        std::fs::write(&path, serde_json::to_string(entry).unwrap()).unwrap();
        path
    }

    #[test]
    fn a_book_resolves_homebrew_first_and_falls_back_to_the_srd() {
        let ward = SpellEffect::parse(homebrew_entry()).unwrap();
        let book = SpellBook::new(std::slice::from_ref(&ward)).unwrap();
        assert_eq!(book.get("ward-of-embers").map(|s| s.source.as_str()), Some("homebrew"));
        assert!(book.get("shield").is_some_and(|s| s.source != "homebrew"));
        assert!(book.get("no-such-spell").is_none());
        assert!(SpellBook::srd().unwrap().get("ward-of-embers").is_none());
    }

    #[test]
    fn a_homebrew_entry_wins_over_an_srd_entry_of_the_same_id_in_a_book() {
        let mut entry = homebrew_entry();
        entry["id"] = "shield".into();
        let shadow = SpellEffect::parse(entry).unwrap();
        let book = SpellBook::new(std::slice::from_ref(&shadow)).unwrap();
        assert_eq!(book.get("shield").map(|s| s.source.as_str()), Some("homebrew"));
    }

    #[test]
    fn a_saved_homebrew_list_is_held_to_the_loader_rules() {
        #[derive(Debug, Deserialize)]
        struct Saved {
            #[serde(deserialize_with = "checked_homebrew")]
            spells: Vec<SpellEffect>,
        }
        let load = |entries: Vec<serde_json::Value>| serde_json::from_value::<Saved>(serde_json::json!({ "spells": entries }));
        assert_eq!(load(vec![homebrew_entry()]).unwrap().spells.len(), 1);
        let mut clash = homebrew_entry();
        clash["id"] = "shield".into();
        assert!(load(vec![clash]).unwrap_err().to_string().contains("SRD"));
        assert!(load(vec![homebrew_entry(), homebrew_entry()]).unwrap_err().to_string().contains("twice"));
        let mut srd = srd_entry();
        srd["id"] = "ward-of-embers".into();
        assert!(load(vec![srd]).unwrap_err().to_string().contains("homebrew"));
    }

    #[test]
    fn a_loaded_file_joins_the_book() {
        let path = spell_file("ok", "ward.json", &homebrew_entry());
        let loaded = load_homebrew(&[&path]).unwrap();
        assert_eq!(loaded.len(), 1);
        assert!(SpellBook::new(&loaded).unwrap().contains("ward-of-embers"));
    }

    #[test]
    fn a_homebrew_id_equal_to_an_srd_id_is_refused_naming_file_and_id() {
        let mut entry = homebrew_entry();
        entry["id"] = "shield".into();
        let path = spell_file("clash", "shield.json", &entry);
        let err = load_homebrew(&[&path]).unwrap_err();
        assert!(err.contains("shield.json") && err.contains("shield") && err.contains("SRD"), "{err}");
    }

    #[test]
    fn two_files_with_one_id_are_an_error_naming_both() {
        let one = spell_file("dup", "one.json", &homebrew_entry());
        let two = spell_file("dup", "two.json", &homebrew_entry());
        let err = load_homebrew(&[&one, &two]).unwrap_err();
        assert!(err.contains("two.json") && err.contains("one.json") && err.contains("ward-of-embers"), "{err}");
    }

    #[test]
    fn a_spell_file_that_is_not_homebrew_is_refused() {
        let mut entry = srd_entry();
        entry["id"] = "ward-of-embers".into();
        let path = spell_file("srd", "ward.json", &entry);
        let err = load_homebrew(&[&path]).unwrap_err();
        assert!(err.contains("ward.json") && err.contains("homebrew"), "{err}");
    }

    fn zone_entry(concentration: bool, zone: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "id": "bramble-ring", "name": "Bramble Ring", "source": "homebrew", "pasted_source": "Bramble Ring, as pasted",
            "level": 3, "casting_time": "action", "concentration": concentration, "effects": [{"zone": zone}],
        })
    }

    fn zone_body() -> serde_json::Value {
        serde_json::json!({"area": {"emanation": {"radius": 10}}, "origin": "self_", "on": ["end_turn"], "effect": open_save()})
    }

    #[test]
    fn a_zone_parses_and_loader_checks_refuse_its_misuse() {
        assert!(SpellEffect::parse(zone_entry(true, zone_body())).is_ok());
        let mut timed = zone_body();
        timed["duration"] = serde_json::json!({"rounds": 3});
        assert!(SpellEffect::parse(zone_entry(false, timed)).is_ok(), "a duration frees the spell of concentration");

        let mut empty = zone_body();
        empty["on"] = serde_json::json!([]);
        assert!(parse_error(zone_entry(true, empty)).contains("at least one moment"));

        assert!(parse_error(zone_entry(false, zone_body())).contains("needs concentration: true"));

        let mut area = zone_body();
        area["effect"] = serde_json::json!({"area": {"area": {"sphere": {"radius": 10}}, "origin": "target_point", "effect": open_save()}});
        assert!(parse_error(zone_entry(true, area)).contains("may not be an area or another zone"));

        let mut capped = zone_entry(true, zone_body());
        capped["target_count"] = 2.into();
        assert!(parse_error(capped).contains("takes no spell-level target_count"));

        let mut nested = zone_entry(true, zone_body());
        let inner = nested["effects"][0].clone();
        nested["effects"] = serde_json::json!([{"area": {"area": {"sphere": {"radius": 10}}, "origin": "target_point", "effect": inner}}]);
        assert!(parse_error(nested).contains("only a top-level effect"));

        let mut delayed = zone_entry(true, zone_body());
        delayed["delayed"] = serde_json::json!([{"effect_index": 0, "trigger": "always", "delay": "instant", "effect": delayed["effects"][0].clone()}]);
        assert!(parse_error(delayed).contains("only a top-level effect"));

        let mut on_hit = zone_entry(true, zone_body());
        let inner = on_hit["effects"][0].clone();
        on_hit["effects"] = serde_json::json!([{"attack": {"modifier": 5, "target_count": 1, "damage": [], "on_hit": [inner]}}]);
        let err = parse_error(on_hit);
        assert!(err.contains("only a top-level effect"), "{err}");

        let mut instant = zone_body();
        instant["duration"] = "instant".into();
        assert!(parse_error(zone_entry(true, instant)).contains("use rounds, minutes, hours or days"));
    }

    #[test]
    fn caster_turn_keys_and_break_concentration_load_and_the_loader_refuses_their_misuse() {
        let mut ok = zone_body();
        ok["on"] = serde_json::json!(["source_start_turn", "source_end_turn"]);
        ok["turns"] = serde_json::json!([2, 3]);
        ok["pick"] = 6.into();
        let spell = SpellEffect::parse(zone_entry(true, ok.clone())).unwrap();
        let Effect::Zone(z) = &spell.effects[0] else { panic!("a zone") };
        assert_eq!((z.turns.clone(), z.pick), (vec![2, 3], Some(6)));

        let mut no_source = ok.clone();
        no_source["on"] = serde_json::json!(["end_turn"]);
        assert!(parse_error(zone_entry(true, no_source)).contains("turns need a caster-turn moment"));
        let mut zero_turn = ok.clone();
        zero_turn["turns"] = serde_json::json!([0]);
        assert!(parse_error(zone_entry(true, zero_turn)).contains("count from 1"));
        let mut zero_pick = ok.clone();
        zero_pick["pick"] = 0.into();
        assert!(parse_error(zone_entry(true, zero_pick)).contains("pick must be 1 or more"));

        let mut direct = zone_body();
        direct["effect"] = "break_concentration".into();
        assert!(SpellEffect::parse(zone_entry(true, direct)).is_ok(), "a zone's effect may break concentration");
        let mut in_failure = zone_body();
        in_failure["effect"]["saving_throw"]["on_failure"] = serde_json::json!(["break_concentration"]);
        assert!(SpellEffect::parse(zone_entry(true, in_failure)).is_ok());

        let mut top = zone_entry(true, zone_body());
        top["effects"] = serde_json::json!(["break_concentration"]);
        assert!(parse_error(top).contains("break_concentration belongs in"));
        let mut on_hit = zone_entry(true, zone_body());
        on_hit["effects"] = serde_json::json!([{"attack": {"modifier": 5, "target_count": 1, "damage": [], "on_hit": ["break_concentration"]}}]);
        assert!(parse_error(on_hit).contains("break_concentration belongs in"));
    }

    #[test]
    fn a_movable_zone_loads_only_on_a_placed_zone() {
        let mut placed = zone_body();
        placed["origin"] = "target_point".into();
        placed["area"] = serde_json::json!({"cube": {"size": 30}});
        placed["move"] = "with_caster".into();
        let spell = SpellEffect::parse(zone_entry(true, placed.clone())).unwrap();
        let Effect::Zone(z) = &spell.effects[0] else { panic!("a zone") };
        assert_eq!(z.move_, Some(crate::effect::ZoneMove::WithCaster));
        let back = serde_json::to_value(z).unwrap();
        assert_eq!(back["move"], "with_caster", "the key writes back as move");

        let mut aura = zone_body();
        aura["move"] = "with_caster".into();
        assert!(parse_error(zone_entry(true, aura)).contains("an aura already moves with its bearer"));
        let mut unknown = placed;
        unknown["move"] = "drifts".into();
        assert!(SpellEffect::parse(zone_entry(true, unknown)).is_err());
    }
    fn restraining_save() -> serde_json::Value {
        serde_json::json!({"saving_throw": {"ability": "dex", "dc": 14, "half_on_success": false, "no_damage_on_success": true, "damage": [],
            "on_failure": [{"condition": {"condition": "restrained", "duration": {"until_save": {"ability": "dex", "concentration": true}}}}]}})
    }

    fn placed_hold() -> serde_json::Value {
        let mut zone = zone_body();
        zone["origin"] = "target_point".into();
        zone["area"] = serde_json::json!({"cube": {"size": 20}});
        zone["on"] = serde_json::json!(["enter", "start_turn"]);
        zone["effect"] = restraining_save();
        zone["hold"] = 1.into();
        zone
    }

    #[test]
    fn a_zone_with_a_zero_valued_duration_is_refused_at_load() {
        for unit in ["rounds", "minutes", "hours", "days"] {
            let mut zero = zone_body();
            zero["duration"] = serde_json::json!({ unit: 0 });
            assert!(parse_error(zone_entry(false, zero)).contains("duration must be 1 or more"), "{unit}");
            let mut one = zone_body();
            one["duration"] = serde_json::json!({ unit: 1 });
            SpellEffect::parse(zone_entry(false, one)).unwrap();
        }
    }

    #[test]
    fn a_held_zone_loads_only_on_a_placed_zone_that_can_apply_a_condition() {
        let spell = SpellEffect::parse(zone_entry(true, placed_hold())).unwrap();
        let Effect::Zone(z) = &spell.effects[0] else { panic!("a zone") };
        assert_eq!(z.hold, Some(1));
        assert_eq!(serde_json::to_value(z).unwrap()["hold"], 1, "the key writes back as hold");

        let mut zero = placed_hold();
        zero["hold"] = 0.into();
        assert!(parse_error(zone_entry(true, zero)).contains("hold must be 1 or more"));
        let mut aura = placed_hold();
        aura["origin"] = "self_".into();
        assert!(parse_error(zone_entry(true, aura)).contains("a zone's hold needs origin target_point"));
        let mut plain = placed_hold();
        plain["effect"] = open_save();
        assert!(parse_error(zone_entry(true, plain)).contains("hold needs an effect that can apply a condition"));
        let mut direct = placed_hold();
        direct["effect"] = serde_json::json!({"condition": {"condition": "prone", "duration": "permanent"}});
        assert!(SpellEffect::parse(zone_entry(true, direct)).is_ok(), "a zone's effect may apply a condition itself");
    }

    #[test]
    fn spares_opponents_loads_only_on_a_zone_that_holds_something_for_an_ally() {
        let mut heal = zone_body();
        heal["origin"] = "target_point".into();
        heal["effect"] = serde_json::json!({"heal": {"dice": "4d12"}});
        heal["spares"] = "opponents".into();
        let spell = SpellEffect::parse(zone_entry(true, heal.clone())).unwrap();
        let Effect::Zone(z) = &spell.effects[0] else { panic!("a zone") };
        assert_eq!(z.spares, Some(crate::effect::ZoneSpares::Opponents));
        assert_eq!(serde_json::to_value(z).unwrap()["spares"], "opponents");

        let mut temp = heal.clone();
        temp["effect"] = serde_json::json!({"temp_hp": {"dice": "1d8"}});
        assert!(SpellEffect::parse(zone_entry(true, temp)).is_ok(), "temporary hit points are for an ally");
        let mut buff = heal.clone();
        buff["effect"] = serde_json::json!({"timed_modifier": {"target": "armor_class", "change": {"add": 2}, "duration": "concentration"}});
        assert!(SpellEffect::parse(zone_entry(true, buff)).is_ok(), "a beneficial modifier is for an ally");
        let mut curse = heal.clone();
        curse["effect"] = serde_json::json!({"timed_modifier": {"target": "armor_class", "change": {"add": -2}, "duration": "concentration"}});
        assert!(parse_error(zone_entry(true, curse)).contains("spares opponents needs an effect that holds something for an ally"));
        let mut slowed = heal.clone();
        slowed["effect"] = serde_json::json!({"timed_modifier": {"target": "reactions", "change": "none", "duration": "concentration"}});
        assert!(parse_error(zone_entry(true, slowed)).contains("spares opponents needs an effect that holds something for an ally"), "no reactions is a penalty");
        let mut see = heal.clone();
        see["effect"] = serde_json::json!({"timed_modifier": {"target": "see_invisible", "change": "none", "duration": "concentration"}});
        assert!(SpellEffect::parse(zone_entry(true, see)).is_ok(), "seeing the invisible is for an ally");
        let mut harm = heal;
        harm["effect"] = open_save();
        assert!(parse_error(zone_entry(true, harm)).contains("spares opponents needs an effect that holds something for an ally"));

        let mut unknown = zone_body();
        unknown["spares"] = "allies".into();
        assert!(SpellEffect::parse(zone_entry(true, unknown)).is_err());
    }
}
