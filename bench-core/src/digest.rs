//! State digest returned with every live response, and its public view.

use serde::Serialize;
use serde_json::Value;

use crate::encounter::{Combatant, EncounterState, EndState};
use crate::engine;

/// Public stand-in for a monster's hit points.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum WoundedState {
    #[serde(rename = "unhurt")]
    Unhurt,
    #[serde(rename = "wounded")]
    Wounded,
    #[serde(rename = "bloodied")]
    Bloodied,
    #[serde(rename = "at death's door")]
    AtDeathsDoor,
}

impl WoundedState {
    /// Unhurt at full, wounded below full, bloodied at half or less, at
    /// death's door at a quarter or less.
    pub fn of(hp: i32, max_hp: i32) -> Self {
        let max_hp = max_hp.max(1);
        if hp >= max_hp {
            Self::Unhurt
        } else if hp * 4 <= max_hp {
            Self::AtDeathsDoor
        } else if hp * 2 <= max_hp {
            Self::Bloodied
        } else {
            Self::Wounded
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Self::Unhurt => "unhurt",
            Self::Wounded => "wounded",
            Self::Bloodied => "bloodied",
            Self::AtDeathsDoor => "at death's door",
        }
    }
}

/// Wounded state of a combatant.
pub fn wounded(c: &Combatant) -> WoundedState {
    WoundedState::of(c.hp, c.max_hp)
}

/// The state digest: everything the agent needs to narrate the next step. `public` replaces monster
/// numbers with wounded states and leaves out what only the DM sees.
/// `legendary` lists the creatures that may take a legendary action when the
/// active turn ends, with their uses left and ready actions.
pub fn digest(state: &EncounterState, public: bool) -> Value {
    let combatants: Vec<Value> = state
        .combatants
        .iter()
        .map(|c| {
            let ac = state
                .stat_blocks
                .iter()
                .find(|s| s.id == c.stat_block_id)
                .and_then(|s| s.stat_block.armor_class.first().map(|a| a.value));
            let mut v = serde_json::json!({
                "id": c.id,
                "name": c.name,
                "side": c.side_id,
                "ac": ac,
                "conditions": c.conditions,
                "concentration": c.concentration,
                "engagement": c.engagement,
                "ranges": c.ranges,
                "end_state": c.end_state,
            });
            let obj = v.as_object_mut().expect("object");
            let charmers = engine::charmers(state, c);
            if !charmers.is_empty() {
                obj.insert("cant_target".into(), Value::from(charmers));
            }
            if let Some(control) = state.control_of(&c.id) {
                let spell = c.conditions.iter().find(|x| Some(x.condition) == control.while_condition && x.source == control.source).and_then(|x| x.source_ability.clone());
                obj.insert("controlled_by".into(), serde_json::json!({"controller": control.source, "spell": spell}));
            }
            if let Some(link) = &c.summon {
                obj.insert("summoner".into(), Value::from(link.summoner.clone()));
                obj.insert("summon_spell".into(), Value::from(link.spell_id.clone()));
                obj.insert("summon_command".into(), serde_json::to_value(link.command).unwrap_or_default());
                obj.insert("commanded".into(), Value::from(link.commanded));
            }
            if let Some(grant) = &c.repeat {
                obj.insert("repeat".into(), serde_json::json!({"spell": grant.spell_id, "level": grant.level, "ready": grant.armed}));
            }
            let movable = state.zones.iter().filter(|z| z.source == c.id).find_map(|z| crate::engine::move_cost(&z.zone).map(|cost| (z, cost)));
            if let Some((zone, cost)) = movable {
                obj.insert("zone_move".into(), serde_json::json!({"spell": zone.spell_id, "cost": cost, "ready": zone.armed}));
            }
            if public && !state.is_party(&c.id) {
                if c.end_state != EndState::Vanished {
                    obj.insert("wounded".into(), Value::from(wounded(c).word()));
                }
            } else {
                obj.insert("hp".into(), Value::from(c.hp));
                obj.insert("temp_hp".into(), Value::from(c.temp_hp));
                obj.insert("max_hp".into(), Value::from(c.max_hp));
                obj.insert("resources".into(), serde_json::to_value(&c.resources).unwrap_or_default());
                obj.insert("action_economy".into(), serde_json::to_value(&c.action_economy).unwrap_or_default());
                obj.insert("death_saves".into(), serde_json::to_value(&c.death_saves).unwrap_or_default());
            }
            v
        })
        .collect();
    let hidden_window = |p: &&crate::encounter::PendingPrompt| public && p.is_window() && !state.asks_party(p);
    let pending = state.pending.as_ref().filter(|p| !hidden_window(p)).map(|p| {
        if public && !state.asks_party(p) {
            serde_json::json!({"id": p.id, "kind": p.kind, "actor_id": p.actor_id})
        } else {
            serde_json::to_value(p).unwrap_or_default()
        }
    });
    let mut digest = serde_json::json!({
        "encounter": state.id,
        "round": state.round,
        "lighting": state.settings.lighting,
        "active_turn": state.active_turn,
        "initiative_order": state.initiative_order,
        "combatants": combatants,
        "pending": pending,
        "ended": state.ended,
    });
    if !public {
        digest["legendary"] = serde_json::to_value(engine::legendary_holders(state)).unwrap_or_default();
    }
    if let Some(turn) = state.turn_behavior.as_ref().filter(|t| state.active_turn.as_deref() == Some(t.bearer.as_str())) {
        let mut turn = turn.clone();
        if turn.row.is_some() && engine::turn_behavior(state, &turn.bearer).is_none() {
            turn = crate::encounter::TurnBehavior { row: None, target: None, note: Some("the effect ended".into()), ..turn };
        }
        digest["turn_behavior"] = serde_json::to_value(turn).expect("a turn behavior serializes");
    }
    let shown = state.active_turn.as_deref().filter(|id| !public || state.is_party(id));
    if let Some(uses) = shown.and_then(|id| engine::extra_action_uses(state, id)) {
        let uses: Vec<&str> = if uses.is_empty() { vec!["any"] } else { uses.iter().map(|u| u.as_str()).collect() };
        digest["extra_action"] = Value::from(uses);
    }
    digest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wounded_state_thresholds() {
        assert_eq!(WoundedState::of(20, 20), WoundedState::Unhurt);
        assert_eq!(WoundedState::of(19, 20), WoundedState::Wounded);
        assert_eq!(WoundedState::of(11, 20), WoundedState::Wounded);
        assert_eq!(WoundedState::of(10, 20), WoundedState::Bloodied);
        assert_eq!(WoundedState::of(6, 20), WoundedState::Bloodied);
        assert_eq!(WoundedState::of(5, 20), WoundedState::AtDeathsDoor);
        assert_eq!(WoundedState::of(0, 20), WoundedState::AtDeathsDoor);
        assert_eq!(WoundedState::of(7, 7), WoundedState::Unhurt);
        assert_eq!(WoundedState::of(3, 7), WoundedState::Bloodied);
        assert_eq!(WoundedState::of(1, 7), WoundedState::AtDeathsDoor);
    }
}
