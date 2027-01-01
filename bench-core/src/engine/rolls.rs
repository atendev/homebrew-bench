use super::*;
use crate::rules_vintage::RulesVintage;

/// Roll disposition for an attack roll with `attack` from every source (PHB Appendix C and ch. 1,
/// read through ADR 0017): the actor's and target's conditions, Invisible on either side as sight
/// allows, a ranged attack in close combat, the actor's timed modifiers, and lighting roll
/// modifiers on its traits. "Within 5 feet" is the actor's engagement as the state holds it.
pub(crate) fn disposition(state: &EncounterState, actor: &Combatant, target: &Combatant, attack: &Attack) -> RollDisposition {
    disposition_with(state, actor, target, attack, Within::Held, None)
}

/// Who is within 5 feet of an attacker when it rolls (ADR 0017: engagement, never range bands).
/// The batch policy scores a plan from where the plan leaves the attacker.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Within<'a> {
    /// Engagement as the state holds it, recorded on either side.
    Held,
    /// Engagement as held, plus the combatant with this id (the attacker moves in to engage it).
    HeldAnd(&'a str),
    /// Nobody: the attacker steps out of every engagement first.
    Nobody,
}

impl Within<'_> {
    pub(super) fn reaches(self, actor: &Combatant, other: &Combatant) -> bool {
        match self {
            Within::Held => within_5_feet(actor, other),
            Within::HeldAnd(id) => other.id == id || within_5_feet(actor, other),
            Within::Nobody => false,
        }
    }
}

/// `disposition` with "within 5 feet" read from `within` instead of the state's engagement, for
/// both the target's Prone and the close-combat rule. `extra` is one more source, combined with
/// the rest.
pub(crate) fn disposition_with(state: &EncounterState, actor: &Combatant, target: &Combatant, attack: &Attack, within: Within, extra: Option<RollDisposition>) -> RollDisposition {
    use RollDisposition::{Advantage, Disadvantage};
    let has = |c: &Combatant, f: fn(Condition) -> bool| c.conditions.iter().any(|i| f(i.condition));
    let grappled_away = actor
        .conditions
        .iter()
        .any(|i| i.condition == Condition::Grappled && i.source.as_deref() != Some(target.id.as_str()));
    let frightened = actor.conditions.iter().any(|i| {
        i.condition == Condition::Frightened
            && match &i.source {
                None => true,
                Some(source) => state.combatants.iter().find(|c| &c.id == source).is_some_and(|c| sees(state, actor, c)),
            }
    });
    let conditions = [
        (has(actor, |c| matches!(c, Condition::Blinded | Condition::Poisoned | Condition::Prone | Condition::Restrained)), Disadvantage),
        (grappled_away || frightened, Disadvantage),
        (has(target, |c| matches!(c, Condition::Blinded | Condition::Paralyzed | Condition::Petrified | Condition::Restrained | Condition::Stunned)), Advantage),
        (counts_as_unconscious(target), Advantage),
        (counts_as_prone(target), if within.reaches(actor, target) { Advantage } else { Disadvantage }),
        (!sees(state, actor, target), Disadvantage),
        (!sees(state, target, actor), Advantage),
        (in_close_combat(state, actor, target, attack, within), Disadvantage),
        (dodging(state, target) && sees(state, target, actor), Disadvantage),
    ];
    combined_disposition(
        conditions
            .into_iter()
            .filter_map(|(applies, d)| applies.then_some(d))
            .chain(modifier_dispositions(state, actor, ModifierTarget::AttackRolls))
            .chain(modifier_dispositions(state, target, ModifierTarget::AttacksAgainst))
            .chain(dispositions(state.modifiers_on(&actor.id).filter(|m| m.source.as_deref() == Some(target.id.as_str())), ModifierTarget::AttackRollsAgainstSource))
            .chain(lighting_modifiers(state, actor, Roll::Attack).into_iter().map(|(d, _)| d))
            .chain(extra),
    )
}

pub(super) const CLOSE_COMBAT: &str = "ranged attack in close combat";

/// "Ranged Attacks in Close Combat" (PHB ch. 1, p. 25): a ranged attack roll has Disadvantage while
/// an enemy within 5 feet of the attacker can see it and isn't Incapacitated. An enemy is a
/// combatant on another side; a dead or downed one can't act, so it never counts.
pub(super) fn in_close_combat(state: &EncounterState, actor: &Combatant, target: &Combatant, attack: &Attack, within: Within) -> bool {
    attack.is_ranged(within.reaches(actor, target))
        && state
            .combatants
            .iter()
            .any(|e| e.id != actor.id && e.side_id != state.acting_side(actor) && within.reaches(actor, e) && can_act(e) && sees(state, e, actor))
}

/// "Within 5 feet" (ADR 0017): either combatant holds the other in its engagement list.
/// Range bands are not read, because a missing band defaults to engaged.
pub(super) fn within_5_feet(a: &Combatant, b: &Combatant) -> bool {
    a.engagement.contains(&b.id) || b.engagement.contains(&a.id)
}

/// Whether `c` has the benefit of a Dodge: it loses it while Incapacitated or at Speed 0.
fn dodging(state: &EncounterState, c: &Combatant) -> bool {
    c.action_economy.dodging && can_act(c) && !speed_is_zero(state, c)
}

/// A creature with no walking speed of its own, as a flyer may be, has Speed 0 only when it is
/// held or a modifier sets it there.
pub(super) fn speed_is_zero(state: &EncounterState, c: &Combatant) -> bool {
    if walk_speed(state, c) > 0 {
        return false;
    }
    let speeds = state.stat_blocks.iter().find(|s| s.id == c.stat_block_id).map(|s| &s.stat_block.speeds);
    let flies_only = speeds.is_some_and(|s| s.get("walk").map_or(true, |w| w.feet == 0) && s.values().any(|v| v.feet > 0));
    !flies_only
        || held_at_speed_0(state, c)
        || state.modifiers_on(&c.id).any(|m| m.target == ModifierTarget::Speed && matches!(m.change, ModifierChange::Set(0)))
}

/// Whether what holds `c` gives it Speed 0, whatever its Speed modifiers say.
fn held_at_speed_0(state: &EncounterState, c: &Combatant) -> bool {
    c.conditions.iter().any(|x| matches!(x.condition, Condition::Grappled | Condition::Restrained))
        || state.settings.rules_vintage >= RulesVintage::HeldSpeedZero
            && (counts_as_unconscious(c) || c.conditions.iter().any(|x| matches!(x.condition, Condition::Paralyzed | Condition::Petrified)))
}

/// The one sight rule (ADR 0017): `observer` sees `observed` unless `observed` is Invisible and
/// `observer` has no Blindsight, Truesight or See Invisible, `observer` is Blinded without Blindsight, or the
/// lighting is `darkness` and `observer` has no Darkvision, Blindsight or Truesight. Sense ranges are
/// ignored and Tremorsense doesn't see. Each refusal names one reason, in that order.
pub(super) fn sees(state: &EncounterState, observer: &Combatant, observed: &Combatant) -> bool {
    unseen_reason(state, observer, observed).is_none()
}

pub(super) fn unseen_reason(state: &EncounterState, observer: &Combatant, observed: &Combatant) -> Option<String> {
    let has = |c: &Combatant, condition: Condition| c.conditions.iter().any(|x| x.condition == condition);
    // Nothing below can refuse sight without one of these, so the senses aren't looked up.
    if !has(observed, Condition::Invisible) && !has(observer, Condition::Blinded) && state.settings.lighting != Lighting::Darkness {
        return None;
    }
    let block = stat_block(state, observer).ok();
    let blindsight = block.is_some_and(|b| b.senses.blindsight.is_some());
    let truesight = block.is_some_and(|b| b.senses.truesight.is_some());
    let see_invisible = || block.is_some_and(StatBlock::has_see_invisible) || state.modifiers_on(&observer.id).any(|m| m.target == ModifierTarget::SeeInvisible);
    if has(observed, Condition::Invisible) && !blindsight && !truesight && !see_invisible() {
        return Some(format!("{} cannot see {}, who is invisible", observer.id, observed.id));
    }
    Some(match blind_to_all(state, observer)? {
        Blind::Blinded => format!("{} is blinded and cannot see {}", observer.id, observed.id),
        Blind::Darkness => format!("{} cannot see {} in darkness", observer.id, observed.id),
    })
}

/// Why a creature can't see anything.
pub(super) enum Blind {
    Blinded,
    Darkness,
}

/// The part of the sight rule that needs no one to look at: Blinded without Blindsight, or in
/// darkness with no Darkvision, Blindsight or Truesight.
pub(super) fn blind_to_all(state: &EncounterState, observer: &Combatant) -> Option<Blind> {
    let blinded = observer.conditions.iter().any(|x| x.condition == Condition::Blinded);
    let dark = state.settings.lighting == Lighting::Darkness;
    if !blinded && !dark {
        return None;
    }
    let senses = stat_block(state, observer).ok().map(|b| &b.senses);
    let blindsight = senses.is_some_and(|s| s.blindsight.is_some());
    if blinded && !blindsight {
        return Some(Blind::Blinded);
    }
    let pierces = blindsight || senses.is_some_and(|s| s.truesight.is_some() || s.darkvision.is_some());
    (dark && !pierces).then_some(Blind::Darkness)
}

/// A combatant counts as Unconscious for attacks when it has the condition or is down
/// (`end_state` Unconscious or Stable). Nothing is stored in `conditions` (ADR 0017).
pub(crate) fn counts_as_unconscious(c: &Combatant) -> bool {
    matches!(c.end_state, EndState::Unconscious | EndState::Stable) || c.conditions.iter().any(|i| i.condition == Condition::Unconscious)
}

/// Prone for attacks: the Prone condition, or anything that counts as Unconscious.
pub(super) fn counts_as_prone(c: &Combatant) -> bool {
    counts_as_unconscious(c) || c.conditions.iter().any(|i| i.condition == Condition::Prone)
}

/// Why a hit on `target` is a Critical Hit whatever the roll: the target is Paralyzed or counts as
/// Unconscious and the attacker is within 5 feet of it.
pub(super) fn automatic_critical(actor: &Combatant, target: &Combatant) -> Option<&'static str> {
    if !within_5_feet(actor, target) {
        return None;
    }
    if target.conditions.iter().any(|i| i.condition == Condition::Paralyzed) {
        Some("paralyzed")
    } else if counts_as_unconscious(target) {
        Some("unconscious")
    } else {
        None
    }
}

/// The event message when `saver` fails a save with `ability` without rolling: Paralyzed, Petrified,
/// Stunned and Unconscious (or downed, as for attacks) fail Strength and Dexterity saves.
pub(crate) fn automatic_save_failure(saver: &Combatant, ability: Ability) -> Option<String> {
    let word = match ability {
        Ability::Str => "Strength",
        Ability::Dex => "Dexterity",
        _ => return None,
    };
    let has = |condition: Condition| saver.conditions.iter().any(|i| i.condition == condition);
    let why = [(Condition::Paralyzed, "paralyzed"), (Condition::Petrified, "petrified"), (Condition::Stunned, "stunned")]
        .into_iter()
        .find(|(c, _)| has(*c))
        .map(|(_, why)| why)
        .or(counts_as_unconscious(saver).then_some("unconscious"))?;
    Some(format!("{} fails the save automatically ({why}, {word})", saver.id))
}

pub(super) fn save_d20(state: &mut EncounterState, stream: &mut Stream, saver_id: &str, ability: Ability, magical: bool, extra: Option<(RollDisposition, String)>) -> Result<(u32, String), EngineError> {
    let saver = &state.combatants[index_of(state, saver_id)?];
    let mut sources = save_sources(state, saver, ability, magical);
    sources.extend(extra);
    Ok(d20_keeping(state, stream, saver_id, sources))
}

/// The d20 of a death save and its note. Only sources that reach every saving throw apply, from the
/// `DeathSaveModifiers` vintage.
pub(super) fn death_save_d20(state: &mut EncounterState, stream: &mut Stream, saver_id: &str) -> Result<(u32, String), EngineError> {
    let saver = &state.combatants[index_of(state, saver_id)?];
    let mut sources = vec![];
    if state.settings.rules_vintage >= RulesVintage::DeathSaveModifiers {
        sources = lighting_sources(state, saver, Roll::DeathSave);
        sources.extend(timed_sources(state, saver, Roll::DeathSave));
    }
    Ok(d20_keeping(state, stream, saver_id, sources))
}

/// One d20 for `roller`, or two with the kept one picked by `sources`, and the note naming them.
fn d20_keeping(state: &mut EncounterState, stream: &mut Stream, roller: &str, sources: Vec<(RollDisposition, String)>) -> (u32, String) {
    let advantage = combined_disposition(sources.iter().map(|(d, _)| *d));
    let note = disposition_note(advantage, sources);
    let first = stream.roll_die(20);
    let first = player_roll(state, roller, 20, first);
    let roll = match advantage {
        RollDisposition::Normal => first,
        kept => {
            let second = stream.roll_die(20);
            let second = player_roll_in(state, roller, 20, second, false);
            if kept == RollDisposition::Advantage { first.max(second) } else { first.min(second) }
        }
    };
    (roll, note)
}

pub(crate) fn save_disposition(state: &EncounterState, target: &Combatant, ability: Ability, magical: bool) -> RollDisposition {
    save_disposition_with(state, target, ability, magical, None)
}

/// `save_disposition` with one more Advantage or Disadvantage source.
pub(crate) fn save_disposition_with(state: &EncounterState, target: &Combatant, ability: Ability, magical: bool, extra: Option<RollDisposition>) -> RollDisposition {
    combined_disposition(save_sources(state, target, ability, magical).into_iter().map(|(d, _)| d).chain(extra))
}

/// Every Advantage and Disadvantage source on a save, named for the event note: lighting traits,
/// Restrained on Dexterity, and the saver's timed modifiers. Legacy modifiers (saved before 0.1.6)
/// give none, as on 0.1.5.
pub(super) fn save_sources(state: &EncounterState, target: &Combatant, ability: Ability, magical: bool) -> Vec<(RollDisposition, String)> {
    let mut sources = lighting_sources(state, target, Roll::Save(ability));
    if magical && stat_block(state, target).is_ok_and(|b| b.magic_resistance().is_some_and(|m| m.saves == MagicResistanceSaves::Advantage)) {
        sources.push((RollDisposition::Advantage, "Magic Resistance".into()));
    }
    if ability == Ability::Dex && dodging(state, target) {
        sources.push((RollDisposition::Advantage, "Dodge".into()));
    }
    if ability == Ability::Dex && target.conditions.iter().any(|i| i.condition == Condition::Restrained) {
        sources.push((RollDisposition::Disadvantage, "restrained".into()));
    }
    sources.extend(timed_sources(state, target, Roll::Save(ability)));
    sources
}

/// The Advantage and Disadvantage `combatant`'s timed modifiers give `roll`, named for the event note.
pub(super) fn timed_sources<'a>(state: &'a EncounterState, combatant: &'a Combatant, roll: Roll) -> impl Iterator<Item = (RollDisposition, String)> + 'a {
    let timed = state.modifiers_on(&combatant.id).filter(move |m| !m.is_legacy() && reaches(&m.target, roll));
    timed.filter_map(|m| {
        let name = m.source_ability.clone().unwrap_or_else(|| "timed modifier".into());
        match m.change {
            ModifierChange::Advantage => Some((RollDisposition::Advantage, name)),
            ModifierChange::Disadvantage => Some((RollDisposition::Disadvantage, name)),
            _ => None,
        }
    })
}

#[derive(Debug, Clone, Copy)]
pub(super) enum Roll {
    Attack,
    Save(Ability),
    Check(Ability),
    DeathSave,
}

pub(super) fn lighting_modifiers<'a>(state: &'a EncounterState, combatant: &Combatant, roll: Roll) -> Vec<(RollDisposition, &'a str)> {
    let lighting = state.settings.lighting;
    if lighting == Lighting::Unspecified {
        return vec![];
    }
    let Ok(block) = stat_block(state, combatant) else { return vec![] };
    block
        .traits
        .iter()
        .flat_map(|t| t.effects.iter().map(move |e| (t, e)))
        .filter_map(|(t, e)| match e {
            Effect::RollModifier(m) if lighting.meets(m.lighting) && reaches(&m.target, roll) => Some((m.disposition, t.name.as_str())),
            _ => None,
        })
        .collect()
}

pub(super) fn reaches(target: &ModifierTarget, roll: Roll) -> bool {
    match (target, roll) {
        (ModifierTarget::AttackRolls, Roll::Attack) => true,
        (ModifierTarget::SavingThrows { ability }, Roll::Save(rolled)) => ability.map_or(true, |a| a == rolled),
        (ModifierTarget::AbilityChecks { ability }, Roll::Check(rolled)) => ability.map_or(true, |a| a == rolled),
        (ModifierTarget::SavingThrows { ability: None }, Roll::DeathSave) => true,
        _ => false,
    }
}

pub(super) fn lighting_sources(state: &EncounterState, combatant: &Combatant, roll: Roll) -> Vec<(RollDisposition, String)> {
    let light = state.settings.lighting.as_str().replace('_', " ");
    lighting_modifiers(state, combatant, roll).into_iter().map(|(d, name)| (d, format!("{name}, {light}"))).collect()
}

/// The event note for a roll made with `combined`: each distinct source that points the same way,
/// as ` (Advantage: Sun Glow, sunlight)`. A straight roll gets no note, even when sources cancelled.
pub(super) fn disposition_note(combined: RollDisposition, sources: Vec<(RollDisposition, String)>) -> String {
    let word = match combined {
        RollDisposition::Advantage => "Advantage",
        RollDisposition::Disadvantage => "Disadvantage",
        RollDisposition::Normal => return String::new(),
    };
    let mut named: Vec<String> = vec![];
    for (_, name) in sources.into_iter().filter(|(d, _)| *d == combined) {
        if !named.contains(&name) {
            named.push(name);
        }
    }
    named.into_iter().map(|name| format!(" ({word}: {name})")).collect()
}

/// The PHB rule for Advantage and Disadvantage (glossary "Advantage", p. 359): a roll has at most one
/// of each however many sources grant them, and having both makes it a straight roll.
pub(super) fn combined_disposition(sources: impl IntoIterator<Item = RollDisposition>) -> RollDisposition {
    let (mut advantage, mut disadvantage) = (false, false);
    for source in sources {
        match source {
            RollDisposition::Advantage => advantage = true,
            RollDisposition::Disadvantage => disadvantage = true,
            RollDisposition::Normal => {}
        }
    }
    match (advantage, disadvantage) {
        (true, false) => RollDisposition::Advantage,
        (false, true) => RollDisposition::Disadvantage,
        _ => RollDisposition::Normal,
    }
}

pub(super) fn modifier_dispositions<'a>(
    state: &'a EncounterState,
    combatant: &'a Combatant,
    target: ModifierTarget,
) -> impl Iterator<Item = RollDisposition> + 'a {
    dispositions(state.modifiers_on(&combatant.id), target)
}

fn dispositions<'a>(modifiers: impl Iterator<Item = &'a ActiveModifier> + 'a, target: ModifierTarget) -> impl Iterator<Item = RollDisposition> + 'a {
    modifiers
        .filter(move |m| m.target == target)
        .filter_map(|m| match m.change {
            ModifierChange::Advantage => Some(RollDisposition::Advantage),
            ModifierChange::Disadvantage => Some(RollDisposition::Disadvantage),
            _ => None,
        })
}

/// Compute extra attack modifier from timed modifiers.
pub(super) fn attack_modifier(state: &EncounterState, actor: &Combatant) -> Result<i32, EngineError> {
    Ok(added(state, &actor.id, |t| *t == ModifierTarget::AttackRolls))
}

/// Compute save modifier from timed modifiers.
pub(crate) fn save_modifier(state: &EncounterState, target: &Combatant, ability: Ability) -> i32 {
    added(state, &target.id, |t| reaches(t, Roll::Save(ability)))
}

/// The number added to a concentration or repeat save before its dice: the stat block's save
/// total or ability modifier, plus the flat timed bonuses a spell save reads, which join only
/// with `flat_save_bonuses`.
pub(super) fn lasting_save_modifier(state: &EncounterState, saver: &Combatant, ability: Ability) -> Result<i32, EngineError> {
    let block = stat_block(state, saver)?;
    let base = block.saving_throws.get(&ability).copied().unwrap_or_else(|| block.ability_scores.modifier(ability));
    let flat = if state.settings.rules_vintage >= RulesVintage::FlatSaveBonuses { save_modifier(state, saver, ability) } else { 0 };
    Ok(base + flat)
}

/// Compute AC modifier from timed modifiers.
pub(super) fn ac_modifier(state: &EncounterState, target: &Combatant) -> i32 {
    added(state, &target.id, |t| *t == ModifierTarget::ArmorClass)
}

pub(super) fn mean_added(state: &EncounterState, bearer: &str, on: impl Fn(&ModifierTarget) -> bool) -> f64 {
    state.modifiers_on(bearer).filter(|m| on(&m.target)).map(|m| m.change.mean_bonus()).sum()
}

/// Rolls each die modifier on `bearer` whose target `on` accepts, one per modifier in
/// `active_modifiers` order, for a roll whose d20s are already drawn. The bearer rolls, so a PC
/// bearer in ask mode is prompted. Returns the signed total and the event note, as
/// ` (+1d4 Bless: 3)`; nothing is drawn when no die applies.
pub(super) fn bonus_dice(state: &mut EncounterState, stream: &mut Stream, bearer: &str, on: impl Fn(&ModifierTarget) -> bool) -> Result<(i32, String), EngineError> {
    let dice: Vec<(i32, String, String)> = state
        .modifiers_on(bearer)
        .filter(|m| !m.is_legacy() && on(&m.target))
        .filter_map(|m| {
            let (sign, dice) = m.change.die()?;
            Some((sign, dice.to_string(), m.source_ability.clone().unwrap_or_else(|| "timed modifier".into())))
        })
        .collect();
    let (mut total, mut note) = (0, String::new());
    for (sign, dice, name) in dice {
        let rolled = roll_dice(state, stream, bearer, &dice)? as i32;
        total += sign * rolled;
        note.push_str(&format!(" ({}{dice} {name}: {rolled})", if sign > 0 { '+' } else { '-' }));
    }
    Ok((total, note))
}

pub(super) fn save_dice(state: &mut EncounterState, stream: &mut Stream, saver_id: &str, ability: Ability) -> Result<(i32, String), EngineError> {
    bonus_dice(state, stream, saver_id, |t| reaches(t, Roll::Save(ability)))
}

/// One save roll: the d20, the bonus dice, and the total with `modifier`.
pub(super) struct SaveRoll {
    pub(super) roll: u32,
    pub(super) total: i32,
    pub(super) notes: String,
    pub(super) marked: bool,
}

pub(super) fn roll_save(state: &mut EncounterState, stream: &mut Stream, saver_id: &str, ability: Ability, modifier: i32, magical: bool) -> Result<SaveRoll, EngineError> {
    roll_save_with(state, stream, saver_id, ability, modifier, magical, None)
}

/// `roll_save` with one more Advantage or Disadvantage source.
pub(super) fn roll_save_with(state: &mut EncounterState, stream: &mut Stream, saver_id: &str, ability: Ability, modifier: i32, magical: bool, extra: Option<(RollDisposition, String)>) -> Result<SaveRoll, EngineError> {
    let (roll, note) = save_d20(state, stream, saver_id, ability, magical, extra)?;
    let (die, die_note) = save_dice(state, stream, saver_id, ability)?;
    let marked = state.player_dice.all_entered_since(saver_id);
    Ok(SaveRoll { roll, total: roll as i32 + modifier + die, notes: format!("{note}{die_note}"), marked })
}

pub(super) fn added(state: &EncounterState, bearer: &str, on: impl Fn(&ModifierTarget) -> bool) -> i32 {
    state
        .modifiers_on(bearer)
        .filter(|m| on(&m.target))
        .map(|m| match m.change {
            ModifierChange::Add(n) => n,
            _ => 0,
        })
        .sum()
}

/// Walk speed after the Speed modifiers on the combatant: the lowest `set` wins outright;
/// otherwise the stat block's walk speed plus every `add`, doubled once per `double` and then
/// halved once per `halve` (rounding down), never below 0. Grappled and Restrained give 0, and so,
/// from the `HeldSpeedZero` rules vintage, do Paralyzed, Petrified and Unconscious (or downed).
/// Legacy modifiers (saved before 0.1.6) change no Speed, as before.
pub(crate) fn walk_speed(state: &EncounterState, c: &Combatant) -> u32 {
    if held_at_speed_0(state, c) {
        return 0;
    }
    let base = state.stat_blocks.iter().find(|s| s.id == c.stat_block_id).and_then(|s| s.stat_block.speeds.get("walk")).map_or(0, |s| s.feet);
    let speed: Vec<&ModifierChange> = state.modifiers_on(&c.id).filter(|m| m.target == ModifierTarget::Speed && !m.is_legacy()).map(|m| &m.change).collect();
    if let Some(set) = speed.iter().filter_map(|m| match m { ModifierChange::Set(n) => Some(*n), _ => None }).min() {
        return set;
    }
    let mut feet = i64::from(base) + speed.iter().map(|m| match m { ModifierChange::Add(n) => i64::from(*n), _ => 0 }).sum::<i64>();
    for change in &speed {
        if matches!(change, ModifierChange::Double) {
            feet *= 2;
        }
    }
    for change in &speed {
        if matches!(change, ModifierChange::Halve) {
            feet = feet.div_euclid(2);
        }
    }
    feet.clamp(0, i64::from(u32::MAX)) as u32
}
