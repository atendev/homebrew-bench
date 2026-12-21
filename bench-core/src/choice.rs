//! Effect choices (`choose_one`) seen across a stat block: what one use of an ability reaches,
//! and the uses that have no way to name an option.

use crate::effect::{Effect, MultiattackStep};
use crate::encounter::EncounterState;
use crate::spell::SpellBook;
use crate::stat_block::StatBlock;

const DEPTH: usize = 8;

/// What one use of an effect list reaches through its own effects, `use_action`, `cast` and
/// multiattack steps.
#[derive(Debug, Default, Clone)]
pub struct Reach {
    /// The most choices one use can meet.
    pub count: u32,
    /// The option ids of the choice met, empty when none is.
    pub ids: Vec<String>,
    /// The spells that hold a choice.
    pub spells: Vec<String>,
}

impl Reach {
    fn add(&mut self, other: Reach) {
        self.count += other.count;
        if self.ids.is_empty() {
            self.ids = other.ids;
        }
        self.spells.extend(other.spells);
    }

    /// The option a use of `ability` named by `choice` takes: required when the ability reaches a
    /// choice, refused when it reaches none.
    pub fn pick<'a>(&self, ability: &str, choice: Option<&'a str>) -> Result<Option<&'a str>, String> {
        let options = self.ids.join(", ");
        match choice {
            None if self.count == 0 => Ok(None),
            None => Err(format!("{ability} needs a choice, one of: {options}")),
            Some(_) if self.count == 0 => Err(format!("{ability} has no choice to make")),
            Some(id) if self.ids.iter().any(|o| o == id) => Ok(Some(id)),
            Some(id) => Err(format!("{ability} has no option {id}, only: {options}")),
        }
    }
}

pub fn reach(block: &StatBlock, book: &SpellBook, effects: &[Effect]) -> Reach {
    let mut out = Reach::default();
    effects.iter().for_each(|e| out.add(reach_of(block, book, e, DEPTH)));
    out
}

fn reach_of(block: &StatBlock, book: &SpellBook, effect: &Effect, depth: usize) -> Reach {
    let mut out = Reach::default();
    let Some(depth) = depth.checked_sub(1) else { return out };
    match effect {
        Effect::ChooseOne(c) => return Reach { count: 1, ids: c.ids(), spells: Vec::new() },
        Effect::Cast(cast) => out.add(cast_reach(block, book, cast, depth)),
        Effect::UseAction(u) => out.add(action_reach(block, book, &u.action_id, depth)),
        Effect::Multiattack(multi) => out.add(steps_reach(block, book, &multi.steps, depth)),
        _ => effect.children().for_each(|e| out.add(reach_of(block, book, e, depth))),
    }
    out
}

fn cast_reach(block: &StatBlock, book: &SpellBook, cast: &crate::effect::Cast, depth: usize) -> Reach {
    let mut out = Reach::default();
    if let Some(spell) = book.get(&cast.spell_id) {
        spell.effects.iter().for_each(|e| out.add(reach_of(block, book, e, depth)));
        if out.count > 0 {
            out.spells.push(spell.id.clone());
        }
    }
    out
}

fn action_reach(block: &StatBlock, book: &SpellBook, action_id: &str, depth: usize) -> Reach {
    let mut out = Reach::default();
    if let Some(action) = block.actions.iter().find(|a| a.id == action_id) {
        action.effects.iter().for_each(|e| out.add(reach_of(block, book, e, depth)));
    }
    out
}

fn steps_reach(block: &StatBlock, book: &SpellBook, steps: &[MultiattackStep], depth: usize) -> Reach {
    let mut out = Reach::default();
    let slot = |action_id: &str, cast: Option<&crate::effect::Cast>, times: u32| {
        let mut once = match cast {
            Some(cast) => cast_reach(block, book, cast, depth),
            None => action_reach(block, book, action_id, depth),
        };
        once.count *= times;
        if times == 0 { Reach::default() } else { once }
    };
    for step in steps {
        match step {
            MultiattackStep::Action { action_id, count, cast } => out.add(slot(action_id, cast.as_ref(), *count)),
            MultiattackStep::Choice { options, pick } => {
                let mut reached: Vec<Reach> = options.iter().map(|o| slot(&o.action_id, o.cast.as_ref(), o.count)).collect();
                reached.sort_by_key(|r| std::cmp::Reverse(r.count));
                reached.into_iter().take(*pick as usize).for_each(|r| out.add(r));
            }
            MultiattackStep::Alternatives { sets } => {
                if let Some(worst) = sets.iter().map(|set| steps_reach(block, book, set, depth)).max_by_key(|r| r.count) {
                    out.add(worst);
                }
            }
        }
    }
    out
}

/// The first option of the choice `action_id` of `actor_id` reaches: what a use saved before the
/// spell held a choice applied.
pub(crate) fn first_option(state: &EncounterState, actor_id: &str, action_id: &str) -> Option<String> {
    let actor = state.combatants.iter().find(|c| c.id == actor_id)?;
    let block = &state.stat_blocks.iter().find(|s| s.id == actor.stat_block_id)?.stat_block;
    let action = crate::stat_block::sections(block).find(|(_, a)| a.id == action_id)?.1;
    reach(block, &state.spell_book().ok()?, &action.effects).ids.into_iter().next()
}

/// Whether an attack written on the stat block, here or nested, reaches a choice on a hit.
fn on_hit_reaches(block: &StatBlock, book: &SpellBook, effect: &Effect) -> bool {
    match effect {
        Effect::Attack(a) => reach(block, book, &a.on_hit).count > 0,
        _ => effect.children().any(|e| on_hit_reaches(block, book, e)),
    }
}

/// Refuses a choice no live use could name: two in one use, or one reached from a trait, a
/// reaction, a legendary action or a stat block attack's `on_hit`.
pub(crate) fn check_block(block: &StatBlock, book: &SpellBook) -> Result<(), String> {
    for (section, entry) in crate::stat_block::sections(block) {
        let refuse = |why: &str| Err(format!("{}: {} in {section} {why}", block.id, entry.id));
        let reached = reach(block, book, &entry.effects);
        if reached.count > 1 {
            return refuse("reaches more than one choose_one in one use");
        }
        if reached.count > 0 && !matches!(section, "actions" | "bonus_actions") {
            return refuse("reaches a choose_one, and a use from there has no way to name the option");
        }
        if entry.effects.iter().any(|e| on_hit_reaches(block, book, e)) {
            return refuse("reaches a choose_one from an attack's on_hit, which an Opportunity Attack makes with no way to name the option");
        }
    }
    Ok(())
}
