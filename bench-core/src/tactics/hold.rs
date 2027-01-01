use super::*;
use crate::effect::{ConditionEffect, ModifierTarget, OnDamage, TimedModifier};
use crate::encounter::ConditionInstance;
use crate::rules_vintage::RulesVintage;

/// What taking `target` out of the fight is worth.
pub(super) fn removal_value(target: &Combatant) -> Value {
    Value { damage: f64::from(target.hp + target.temp_hp), ..Default::default() }
}

/// The share of a creature's next-turn threat `condition` removes, when `attack_share` of that
/// threat is attack rolls, `takes_actions` says it also loses its actions and `charm` is the
/// price of a Charmed one.
fn threat_factor(condition: Condition, takes_actions: bool, attack_share: f64, charm: f64) -> f64 {
    let only_attacks = matches!(condition, Condition::Restrained | Condition::Blinded | Condition::Frightened | Condition::Poisoned);
    let factor = if condition == Condition::Charmed { charm } else { condition_factor(condition) * if only_attacks { attack_share } else { 1.0 } };
    factor.max(if takes_actions { NO_ACTION_FACTOR } else { 0.0 })
}

pub(super) fn stops_acting(c: &ConditionEffect) -> bool {
    query::STOPS_ACTING.contains(&c.condition) || takes_actions(c)
}

impl<'a> Ctx<'a> {
    /// Whether landing `effects` takes `target` out of the fight for good: a `dies` that applies
    /// on a target with no ward, or a `vanishes` that reaches it.
    pub(super) fn removes(&self, effects: &[Effect], target: &Combatant) -> bool {
        effects.iter().any(|effect| match effect {
            Effect::Dies => self.state.ward_on(&target.id).is_none(),
            Effect::Vanishes(vanishes) => self.block(target).is_some_and(|b| vanishes.reaches(&b.creature_type)),
            Effect::HitPointBands(bands) => self.removes(bands.applying(target.hp), target),
            _ => false,
        })
    }

    /// What the effects one roll lands are worth (ADR 0012): its conditions, those inside its
    /// option lists and Hit Point bands counted, are worth the highest of them, and everything
    /// else is summed. A list that removes the target is worth that alone. `save_dc` is the DC of the save that lands them, which a repeat save
    /// with no `dc` takes.
    pub(super) fn landed_value(&self, actor: &Combatant, block: &StatBlock, effects: &[Effect], save_dc: Option<i32>, target: &Combatant, depth: u8, footing: Footing) -> Value {
        let (mut total, control) = self.roll_parts(actor, block, effects, save_dc, target, depth, footing);
        total.control += control;
        total
    }

    /// The summed value of one roll's effects but for its conditions, and the highest condition.
    #[allow(clippy::too_many_arguments)]
    fn roll_parts(&self, actor: &Combatant, block: &StatBlock, effects: &[Effect], save_dc: Option<i32>, target: &Combatant, depth: u8, footing: Footing) -> (Value, f64) {
        // Read here, before `removes` can return without reaching the band itself.
        let band_kill = effects.iter().any(|e| matches!(e, Effect::HitPointBands(b) if b.kills(target.hp)));
        if self.removes(effects, target) {
            return (Value { band_kill, ..removal_value(target) }, 0.0);
        }
        let mut total = Value { band_kill, ..Value::default() };
        let mut control = 0.0f64;
        let mut advantage = 0.0f64;
        let (mut grip, mut grip_advantage) = (0.0f64, 0.0f64);
        for effect in effects {
            match effect {
                Effect::Condition(c) => {
                    let value = self.condition_value(footing.by(actor), c, save_dc, target, depth);
                    control = control.max(value.control);
                    advantage = advantage.max(value.later);
                }
                Effect::Grapple(g) => {
                    if crate::engine::grapple_refusal(self.state, &actor.id, footing.ability.unwrap_or_default(), target, g).is_none() {
                        for c in g.conditions() {
                            let value = self.condition_value(footing.by(actor), &c, save_dc, target, depth);
                            grip = grip.max(value.control);
                            grip_advantage = grip_advantage.max(value.later);
                        }
                        if let Some(each_turn) = &g.each_turn {
                            let ticks = self.grapple_ticks_value(actor, target, g, each_turn);
                            total.later += ticks;
                            total.grip_later += ticks;
                        }
                    }
                }
                Effect::TimedModifier(TimedModifier { target: ModifierTarget::BehaviorTable { die, rows }, .. }) => {
                    control = control.max(self.table_control(behavior::table_factor(*die, rows), target, depth));
                }
                Effect::HitPointBands(bands) => {
                    let applying = bands.applying(target.hp);
                    let (value, highest) = self.roll_parts(actor, block, applying, save_dc, target, depth, footing);
                    total.add(value);
                    // Only a save's failure list has a `save_dc`.
                    let landed = Footing { through_hit: footing.through_hit || save_dc.is_none(), ..footing };
                    total.add(self.rider_value(footing.by(actor), applying, target, depth, landed));
                    control = control.max(highest);
                }
                Effect::ChooseOne(choice) => {
                    let (value, highest) = choice
                        .options
                        .iter()
                        .map(|option| self.roll_parts(actor, block, &option.effects, save_dc, target, depth, footing))
                        .max_by(|a, b| (a.0.worth() + a.1).total_cmp(&(b.0.worth() + b.1)))
                        .unwrap_or_default();
                    total.add(value);
                    control = control.max(highest);
                }
                _ => total.add(self.effect_value(actor, block, effect, target, depth, footing).0),
            }
        }
        total.grip_control += (grip - control).max(0.0);
        total.grip_later += (grip_advantage - advantage).max(0.0);
        total.later += advantage.max(grip_advantage);
        (total, control.max(grip))
    }

    /// Control: per round counted ([`Self::condition_rounds`]), the share of `target`'s threat the
    /// condition takes times the chance it stands, less the share a condition the target already
    /// carries takes. Damage: what a landed Restrained or Blinded adds to
    /// the actor's side's attacks (ADR 0012).
    pub(super) fn condition_value(&self, by: Scored, c: &ConditionEffect, save_dc: Option<i32>, target: &Combatant, depth: u8) -> Value {
        let immune = self.block(target).map_or(true, |b| b.condition_immunities.contains(&c.condition));
        if immune || depth > 3 || self.threat_nesting.get() >= MAX_THREAT_NESTING {
            return Value::default();
        }
        let charmed = c.condition == Condition::Charmed;
        let alone = charmed && self.only_charmers_left(target, Some(by.actor.id.as_str()));
        let survives = if charmed { self.survives_damage(target, c.ends_on_damage, &c.duration, save_dc, by.magic) } else { 1.0 };
        let turns = c.while_.iter().any(|w| w.target == ModifierTarget::Controlled);
        // A creature already controlled has nothing left to turn.
        if turns && self.controlled(target) {
            return Value::default();
        }
        // A controlled creature gives none of its threat to its own side (ADR 0038).
        let charm = if turns { 1.0 } else { Self::charm_price(alone, survives) };
        let whole = threat_factor(c.condition, takes_actions(c), 1.0, charm);
        if whole == 0.0 {
            return Value::default();
        }
        let share = self.attack_share(target);
        let factor = threat_factor(c.condition, takes_actions(c), share, charm);
        let carried = self.carried_factor(target, share);
        // A target that rolls no attacks still grants them Advantage, so both reads must be covered.
        let turned = if turns && can_act(target) { self.turned_damage(target) } else { 0.0 };
        if turned == 0.0 && factor <= carried && whole <= self.carried_factor(target, 1.0) {
            return Value::default();
        }
        let extra = self.condition_rounds(by.actor, &c.duration) - 1.0;
        let hold = self.hold_chance(by, c, save_dc, target);
        let (first, second) = if self.reads_second_turn() {
            (0.0, hold * hold)
        } else if extra > 0.0 {
            (hold, hold * hold * self.second_round_chance(by, &c.duration, save_dc, target))
        } else {
            (hold, 0.0)
        };
        // With only charmers left, the next damage that would end the charm is theirs to hold back.
        let second = if alone { second * survives } else { second };
        let advantage = self.advantage_damage(by, c, target, first, second, extra);
        let threat = self.threat(target);
        let taken = |chance: f64| (factor * chance - carried).max(0.0);
        let control = if threat == 0.0 { 0.0 } else { (taken(first) + extra * taken(second)) * threat };
        let control = control + (first + extra * second) * turned;
        Value { control, later: advantage, ..Default::default() }
    }

    /// The best expected damage `bearer`'s next action does a creature of its own side that it can
    /// reach or shoot: what controlling it adds to preventing its threat. 0 when none stands.
    pub(super) fn turned_damage(&self, bearer: &Combatant) -> f64 {
        let Some(block) = self.block(bearer) else { return 0.0 };
        let walk = query::walk_speed(self.state, bearer);
        self.nested(|| {
            let mut best = 0.0f64;
            let usable = |a: &&AbilityEntry| !a.effects.is_empty() && query::ability_ready(self.state, &bearer.id, a) && !self.casts_concentration(block, a);
            for a in block.actions.iter().filter(usable) {
                let melee = needs_engaged(block, &self.book, &a.effects, 0);
                let reached = |other: &&Combatant| {
                    !melee
                        || match self.band(bearer, other) {
                            RangeBand::Engaged => true,
                            RangeBand::Near => walk >= 5,
                            RangeBand::Far => walk >= 35,
                        }
                };
                let own = self.state.combatants.iter().filter(|o| o.id != bearer.id && o.side_id == bearer.side_id && o.end_state == EndState::Active);
                for other in own.filter(reached) {
                    let damage = self.ability_value(bearer, block, a, other, 0, Footing::of(a)).0.total_damage();
                    best = best.max(damage.min(hit_points(other)));
                }
            }
            best
        })
    }

    /// The chance a condition `by` lands is still held for a second turn, apart from damage:
    /// the caster keeps concentration, and `target` fails the repeat save ending its first turn.
    fn second_round_chance(&self, by: Scored, duration: &Duration, save_dc: Option<i32>, target: &Combatant) -> f64 {
        // Nested, or the foes' conditions this reads would ask for it again.
        let keep = if duration.held_by_concentration() { self.nested(|| self.concentration_keep(by.actor)) } else { 1.0 };
        let fails = match *duration {
            Duration::UntilSave { ability, dc, turn_end: true, .. } => 1.0 - self.save_success(target, ability, dc.or(save_dc).unwrap_or(10), by.magic),
            _ => 1.0,
        };
        keep * fails
    }

    /// The share of `target`'s threat a behavior table takes, less what the target already lost.
    fn table_control(&self, factor: f64, target: &Combatant, depth: u8) -> f64 {
        // A table counts one turn, so the second adds nothing.
        if depth > 3 || self.threat_nesting.get() >= MAX_THREAT_NESTING || self.reads_second_turn() {
            return 0.0;
        }
        (factor - self.carried_factor(target, self.attack_share(target))).max(0.0) * self.threat(target)
    }

    /// The part of `target`'s likely action's attack and save damage that needs an attack roll.
    /// The whole when it deals neither.
    fn attack_share(&self, target: &Combatant) -> f64 {
        self.attack_share_of(target, self.threat_parts(target).likely)
    }

    /// [`Self::attack_share`] with the likely action given, for a copy the threat cache does not hold.
    pub(super) fn attack_share_of(&self, target: &Combatant, likely: Option<usize>) -> f64 {
        let (Some(block), Some(likely)) = (self.block(target), likely) else { return 1.0 };
        let likely = &block.actions[likely];
        let (attacks, saves) = self.nested(|| {
            let barred = self.barred_charmers(target, block, &likely.effects);
            self.opponents(target).filter(|o| o.end_state == EndState::Active && !barred.contains(&o.id.as_str())).fold((0.0, 0.0), |(attacks, saves), foe| {
                let rolls = |kind| self.roll_value(target, block, &likely.effects, foe, kind, 0, Footing::of(likely)).0;
                (attacks + rolls(Rolls::Attacks(AttackFilter::Any)), saves + rolls(Rolls::Saves(None)))
            })
        });
        if attacks + saves > 0.0 {
            attacks / (attacks + saves)
        } else {
            1.0
        }
    }

    /// The expected attack damage Advantage against a Restrained or Blinded `target` adds for the actor's side.
    /// Counted only on the actor's top-ranked opponent, which its allies focus too, and never
    /// inside a `threat` read or a read of a foe's damage. Its second round also stops at the hit
    /// that drops `target`.
    fn advantage_damage(&self, by: Scored, c: &ConditionEffect, target: &Combatant, hold: f64, second: f64, extra: f64) -> f64 {
        if !matches!(c.condition, Condition::Restrained | Condition::Blinded) || self.in_read() || !self.is_top_target(by.actor, target) {
            return 0.0;
        }
        let extra = if extra > 0.0 { extra.min(self.rounds_to_drop(by.actor, target) - 1.0).max(0.0) } else { 0.0 };
        (hold + extra * second) * self.advantage_per_round(target)
    }

    /// Whether this read is inside a `threat` read or a read of a foe's damage.
    pub(super) fn in_read(&self) -> bool {
        self.threat_nesting.get() > 0 || self.reading_rolls.get()
    }

    /// Whether `target` is `actor`'s top-ranked opponent, the only one Advantage against counts on.
    pub(super) fn is_top_target(&self, actor: &Combatant, target: &Combatant) -> bool {
        self.ranked_opponents(actor, None).first().is_some_and(|t| t.id == target.id)
    }

    /// What one round of an Advantage source granted on attacks against `target` adds to the
    /// expected attack damage of its opponents, and how much of that is `actor`'s own (ADR 0012).
    pub(super) fn granted_advantage_per_round(&self, actor: &Combatant, target: &Combatant) -> (f64, f64) {
        let attacks = Rolls::Attacks(AttackFilter::Any);
        let (mut side, mut own) = (0.0, 0.0);
        for foe in self.opponents(target).filter(|o| can_act(o)) {
            let gain = self.foe_rolls_with(foe, target, attacks, true).0 - self.foe_rolls(foe, target, attacks).0;
            side += gain;
            if foe.id == actor.id {
                own = gain;
            }
        }
        (side, own)
    }

    /// What one round of Advantage on its own attack rolls adds to the expected damage of
    /// `bearer`'s best action against its top-ranked opponent; 0 when a save does more anyway.
    pub(super) fn own_advantage_per_round(&self, bearer: &Combatant) -> f64 {
        let Some(foe) = self.ranked_opponents(bearer, None).into_iter().next() else { return 0.0 };
        let attacks = Rolls::Attacks(AttackFilter::Any);
        let saves = self.foe_rolls(bearer, foe, Rolls::Saves(None)).0;
        let granted = self.foe_rolls_with(bearer, foe, attacks, true).0;
        granted.max(saves) - self.foe_rolls(bearer, foe, attacks).0.max(saves)
    }

    /// What one round of Advantage on attacks against a Restrained or Blinded `target` adds for its opponents.
    pub(super) fn advantage_per_round(&self, target: &Combatant) -> f64 {
        AC_POINT_VALUE * ATTACK_DISADVANTAGE_POINTS * self.incoming_rolls(target, Rolls::Attacks(AttackFilter::Any)).0
    }

    /// The share of `target`'s threat a `condition` it carries takes.
    pub(super) fn carried_condition_factor(&self, target: &Combatant, c: &ConditionInstance, attack_share: f64) -> f64 {
        let no_actions = self.state.active_modifiers.iter().any(|m| {
            m.while_condition == Some(c.condition) && m.target == ModifierTarget::Actions && m.bearer() == Some(target.id.as_str())
        });
        let turned = self.state.active_modifiers.iter().any(|m| {
            m.target == ModifierTarget::Controlled && m.while_condition == Some(c.condition) && m.source == c.source && m.bearer() == Some(target.id.as_str())
        });
        if turned {
            return 1.0;
        }
        let charm = if c.condition == Condition::Charmed { self.carried_charm_price(target, c) } else { 0.0 };
        threat_factor(c.condition, no_actions, attack_share, charm)
    }

    /// The highest factor among the conditions and behavior tables `target` carries, from any source.
    fn carried_factor(&self, target: &Combatant, attack_share: f64) -> f64 {
        target
            .conditions
            .iter()
            .map(|c| self.carried_condition_factor(target, c, attack_share))
            .chain(self.state.modifiers_on(&target.id).filter_map(|m| match &m.target {
                ModifierTarget::BehaviorTable { die, rows } => Some(behavior::table_factor(*die, rows)),
                _ => None,
            }))
            .fold(0.0, f64::max)
    }

    /// The chance a condition that damage can end still stands when `target`'s next turn starts:
    /// `exp(-N * (1 - q))`, `q` the chance it survives one damage event and `N` the expected
    /// events before then. 1 for any other condition, and inside a `threat` read.
    fn hold_chance(&self, by: Scored, c: &ConditionEffect, save_dc: Option<i32>, target: &Combatant) -> f64 {
        if self.threat_nesting.get() > 0 {
            return 1.0;
        }
        let survives = self.survives_damage(target, c.ends_on_damage, &c.duration, save_dc, by.magic);
        if survives >= 1.0 {
            return 1.0;
        }
        (-self.damage_events(by.actor, target) * (1.0 - survives)).exp()
    }

    /// The chance a condition on `target` survives one damage event; 1 when damage cannot end it.
    pub(super) fn survives_damage(&self, target: &Combatant, ends_on_damage: bool, duration: &Duration, save_dc: Option<i32>, magic: Magic) -> f64 {
        match *duration {
            _ if ends_on_damage => 0.0,
            Duration::UntilSave { ability, dc, on_damage: Some(trigger), .. } if self.state.settings.rules_vintage >= RulesVintage::DamageRepeatSaves => {
                // The engine rolls a repeat save with no DC at 10.
                let fails = 1.0 - self.save_success(target, ability, dc.or(save_dc).unwrap_or(10), magic);
                match trigger {
                    OnDamage::Normal => fails,
                    OnDamage::Advantage => fails * fails,
                }
            }
            _ => 1.0,
        }
    }

    /// The expected damage events on `target` from the actor's side, the actor excluded, walking
    /// the initiative order from the actor to the target's next turn.
    pub(super) fn damage_events(&self, actor: &Combatant, target: &Combatant) -> f64 {
        let order = &self.state.initiative_order;
        let Some(at) = order.iter().position(|id| *id == actor.id) else { return 0.0 };
        let focused = !self.opponents(actor).any(|o| o.id != target.id && self.fights_on(o));
        order
            .iter()
            .cycle()
            .skip(at + 1)
            .take(order.len() - 1)
            .take_while(|id| **id != target.id)
            .filter_map(|id| self.combatant(id))
            .filter(|c| self.with(actor, c) && can_act(c))
            .map(|ally| self.events_from(ally, focused, target))
            .sum()
    }

    /// The damage events `ally`'s likely action puts on `target`: its expected attack hits and
    /// one for a damaging save if `target` is focused, else one if it is a damaging area save.
    fn events_from(&self, ally: &Combatant, focused: bool, target: &Combatant) -> f64 {
        let (Some(block), Some(likely)) = (self.block(ally), self.threat_parts(ally).likely) else { return 0.0 };
        let likely = &block.actions[likely];
        let open = self.threat_nesting.get();
        self.threat_nesting.set(open + 1);
        let rolls = |kind| self.roll_value(ally, block, &likely.effects, target, kind, 0, Footing::of(likely));
        let save = |kind| if rolls(kind).0 > 0.0 { 1.0 } else { 0.0 };
        let events = if focused {
            let (damage, per_hit) = rolls(Rolls::Attacks(AttackFilter::Any));
            let hits = if per_hit > 0.0 { damage / per_hit } else { 0.0 };
            hits + save(Rolls::Saves(None))
        } else {
            save(area_save_rolls(likely))
        };
        self.threat_nesting.set(open);
        events
    }
}
