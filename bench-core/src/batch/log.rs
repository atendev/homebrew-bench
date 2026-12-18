//! The fight log and the per-fight tallies (casts, plan failures) kept while it is written.

use std::collections::BTreeMap;

use super::assumptions::all_abilities;
use super::{BatchSpec, CastTally, Outcome, PlanFailure};
use crate::encounter::{EncounterState, PARTY_SIDE};
use crate::engine::{self, EngineEvent};
use crate::stat_block::DefaultResolution;
use crate::tactics::{self, PolicyConstants};

pub(super) fn heal_amount(message: &str) -> i32 {
    message.rsplit_once(" regains ").and_then(|(_, rest)| rest.strip_suffix(" HP")).and_then(|n| n.parse::<i32>().ok()).unwrap_or(0)
}

/// What each combatant is called in a plan-failure warning: (id, label, role-keyed). A
/// party member whose stat block id names a role no other member names is its
/// capitalized role; everyone else, the monster included, is its name.
pub(super) fn failure_labels(state: &EncounterState) -> Vec<(String, String, bool)> {
    let role_of = |c: &crate::encounter::Combatant| (c.side_id == PARTY_SIDE && c.summon.is_none()).then(|| crate::party::role_rank(&c.stat_block_id)).flatten();
    state
        .combatants
        .iter()
        .map(|c| match role_of(c).filter(|&rank| state.combatants.iter().filter(|o| role_of(o) == Some(rank)).count() == 1) {
            Some(rank) => {
                let role = crate::party::ARCHETYPES[rank];
                (c.id.clone(), format!("{}{}", role[..1].to_uppercase(), &role[1..]), true)
            }
            None => (c.id.clone(), c.name.clone(), false),
        })
        .collect()
}

/// Replace each combatant id in `text` with its label, longest id first, on whole
/// tokens: the characters on either side are the text's edge or not a letter, digit or `-`.
pub(super) fn replace_ids(text: &str, labels: &[(String, String, bool)]) -> String {
    let mut order: Vec<&(String, String, bool)> = labels.iter().filter(|(id, _, _)| !id.is_empty()).collect();
    order.sort_by_key(|(id, _, _)| std::cmp::Reverse(id.len()));
    let in_token = |c: char| c.is_alphanumeric() || c == '-';
    let mut out = String::new();
    let mut prev: Option<char> = None;
    let mut i = 0;
    while i < text.len() {
        let rest = &text[i..];
        let hit = order.iter().find(|(id, _, _)| rest.starts_with(id.as_str()) && !prev.is_some_and(in_token) && !rest[id.len()..].chars().next().is_some_and(in_token));
        if let Some((id, label, _)) = hit {
            out.push_str(label);
            prev = id.chars().last();
            i += id.len();
        } else {
            let c = rest.chars().next().unwrap();
            out.push(c);
            prev = Some(c);
            i += c.len_utf8();
        }
    }
    out
}

pub(super) struct Log {
    pub(super) lines: Option<Vec<String>>,
    pub(super) failures: Vec<PlanFailure>,
    pub(super) casts: BTreeMap<String, CastTally>,
    /// The caster and id count of the plan whose events are being logged.
    pub(super) plan_ids: Option<(String, u32)>,
}

/// The event kinds a zone's effect resolution emits after its `zone` event. `tally_casts` keeps crediting the zone's spell through them, up to a second `save`: a firing resolves against one creature, so a second save is another spell's.
const ZONE_EFFECT_KINDS: [&str; 18] = [
    "save", "damage", "heal", "condition", "condition_kept", "no_effect", "rider", "temp_hp", "modifier", "forced_move", "dies", "unconscious", "concentration", "repeat_save", "summon", "area", "revive", "destabilize",
];

impl Log {
    pub(super) fn new(enabled: bool) -> Self {
        Self { lines: enabled.then(Vec::new), failures: Vec::new(), casts: BTreeMap::new(), plan_ids: None }
    }

    /// Record a refused plan against whichever ability raised the error. `lost` starts
    /// false; the caller sets it once it knows no plan ran in that slot.
    pub(super) fn plan_failed(&mut self, state: &mut EncounterState, plan: &tactics::Plan, error: &engine::EngineError, during: &'static str) {
        let fault = state.reactions.fault.take();
        let (actor_id, ability_id) = match &fault {
            Some(f) => (f.reactor_id.as_str(), f.ability_id.as_str()),
            None => (plan.actor_id.as_str(), plan.action_id.as_str()),
        };
        let combatant = state.combatants.iter().find(|c| c.id == actor_id);
        let block = combatant.and_then(|c| state.stat_blocks.iter().find(|s| s.id == c.stat_block_id)).map(|s| &s.stat_block);
        let action = block
            .and_then(|b| b.traits.iter().chain(&b.actions).chain(&b.bonus_actions).chain(&b.reactions).chain(&b.legendary_actions).find(|a| a.id == ability_id))
            .map_or_else(|| ability_id.to_string(), |a| a.name.clone());
        let labels = failure_labels(state);
        let (label, role_keyed) = labels.iter().find(|(id, _, _)| id == actor_id).map_or_else(|| (actor_id.to_string(), false), |(_, l, r)| (l.clone(), *r));
        self.failures.push(PlanFailure {
            combatant: label,
            role_keyed,
            action,
            error: replace_ids(&error.to_string(), &labels),
            during,
            as_reaction: fault.is_some(),
            lost: false,
        });
    }

    pub(super) fn line(&mut self, text: String) {
        if let Some(lines) = &mut self.lines {
            lines.push(text);
        }
    }

    pub(super) fn line_with(&mut self, text: impl FnOnce() -> String) {
        if let Some(lines) = &mut self.lines {
            lines.push(text());
        }
    }

    pub(super) fn header(&mut self, spec: &BatchSpec, constants: &PolicyConstants, level: u8, index: u64, seed: u64) {
        if self.lines.is_none() {
            return;
        }
        self.line("HOMEBREW BENCH BATCH FIGHT LOG".into());
        self.line(format!("Monster: {} ({})", spec.monster.name, spec.monster.id));
        self.line(format!("Party: {} at level {level}", spec.party_name));
        self.line(format!("Fight index: {index}"));
        self.line(format!("Master seed: {}", spec.master_seed));
        self.line(format!("Fight seed: {seed}"));
        self.line(format!("Engine: {}", crate::ENGINE_VERSION));
        self.line(format!("Policy: {} v{} ({})", tactics::POLICY_ID, tactics::POLICY_VERSION, tactics::fingerprint(constants)));
        for spell in &spec.homebrew_spells {
            self.line(format!("Homebrew spell: {} ({}, level {}, {})", spell.name, spell.id, spell.level, spell.log_stamp()));
        }
        self.line("STANDING ASSUMPTIONS".into());
        self.line("  standard batch rules: one monster against the party, both sides start near, round cap counts as a stalemate".into());
        self.line(format!("  lighting = {}", spec.lighting.as_str()));
        if spec.assumptions.is_empty() {
            self.line("  none beyond policy defaults".into());
        }
        for a in &spec.assumptions {
            self.line(format!("  {} = {} ({})", a.path, a.value, a.reason));
        }
        self.line(String::new());
    }

    /// Count each party cast, and credit it with the damage and healing its caster's events show before the next cast.
    /// A zone's firing credits the spell that cast the zone, wherever it falls.
    /// A countered cast is marked and credited with nothing.
    pub(super) fn tally_casts(&mut self, state: &EncounterState, events: &[EngineEvent]) {
        let mut current: Option<(&str, &str)> = None;
        let mut zone: Option<(&str, &str)> = None;
        let mut saved = false;
        for e in events {
            if let Some((source, spell)) = zone {
                let second_save = e.kind == "save" && std::mem::replace(&mut saved, true);
                if !second_save && e.actor_id.as_deref() == Some(source) && ZONE_EFFECT_KINDS.contains(&e.kind.as_str()) {
                    let tally = self.casts.entry(spell.to_string()).or_default();
                    match e.kind.as_str() {
                        "damage" => tally.damage += e.damage.unwrap_or(0),
                        "heal" => tally.healing += heal_amount(&e.message),
                        _ => {}
                    }
                    continue;
                }
                zone = None;
            }
            if e.kind == "spell_countered" {
                if let Some((_, spell)) = current.filter(|(caster, _)| e.target_id.as_deref() == Some(*caster)) {
                    self.casts.entry(spell.to_string()).or_default().countered += 1;
                    current = None;
                }
                continue;
            }
            let Some(actor) = e.actor_id.as_deref().filter(|id| state.combatants.iter().any(|c| c.id == *id && c.side_id == PARTY_SIDE)) else { continue };
            if e.kind == "zone" {
                zone = e.message.strip_prefix("ZONE ").and_then(|rest| rest.split_once(" (")).map(|(spell, _)| (actor, spell));
                saved = false;
                continue;
            }
            let summoned = state.combatants.iter().find(|c| c.id == actor).and_then(|c| c.summon.as_ref()).filter(|l| !l.spell_id.is_empty());
            if let Some(link) = summoned {
                let tally = self.casts.entry(link.spell_id.clone()).or_default();
                match e.kind.as_str() {
                    "damage" => tally.damage += e.damage.unwrap_or(0),
                    "heal" => tally.healing += heal_amount(&e.message),
                    _ => {}
                }
                continue;
            }
            if e.kind == "repeat" {
                current = e.message.rsplit_once(" repeats ").map(|(_, spell)| (actor, spell));
                continue;
            }
            if e.kind == "cast" {
                current = e.message.rsplit_once(" casts ").map(|(_, spell)| (actor, spell));
                if let Some((_, spell)) = current {
                    let ids = self.plan_ids.as_ref().filter(|(caster, _)| caster == actor).map_or(1, |(_, n)| *n);
                    let tally = self.casts.entry(spell.to_string()).or_default();
                    tally.casts += 1;
                    tally.ids += ids;
                }
                continue;
            }
            let Some((_, spell)) = current.filter(|(caster, _)| *caster == actor) else { continue };
            let tally = self.casts.entry(spell.to_string()).or_default();
            match e.kind.as_str() {
                "damage" => tally.damage += e.damage.unwrap_or(0),
                "heal" => tally.healing += heal_amount(&e.message),
                _ => {}
            }
        }
    }

    pub(super) fn events(&mut self, state: &EncounterState, events: &[EngineEvent], damage: &mut i32) {
        self.tally_casts(state, events);
        for e in events {
            let monster_source = e
                .actor_id
                .as_deref()
                .and_then(|id| state.combatants.iter().find(|c| c.id == id))
                .is_some_and(|c| c.side_id != PARTY_SIDE);
            if e.kind == "damage" && monster_source {
                *damage += e.damage.unwrap_or(0);
            }
            if self.lines.is_some() && !matches!(e.kind.as_str(), "end_turn" | "start_turn") {
                self.line(format!("    {}", e.message));
            }
        }
    }

    pub(super) fn result(&mut self, outcome: Outcome, rounds: u32, damage: i32, deaths: u32, spec: &BatchSpec) {
        if self.lines.is_none() {
            return;
        }
        self.line(String::new());
        self.line("RESULT".into());
        self.line(format!(
            "  {} after {rounds} rounds.",
            match outcome {
                Outcome::PartyWin => "Party victory",
                Outcome::MonsterWin => "Monster victory",
                Outcome::Stalemate => "Stalemate at the round cap",
            }
        ));
        self.line(format!("  Monster damage per round: {:.1}.", f64::from(damage) / f64::from(rounds.max(1))));
        self.line(format!("  PC deaths: {deaths}."));
        for a in all_abilities(&spec.monster).filter(|a| a.default_resolution == Some(DefaultResolution::Skipped)) {
            self.line(format!("  Skipped mechanic warning: {} may change this result.", a.name));
        }
    }

    pub(super) fn finish(self) -> Option<String> {
        self.lines.map(|l| l.join("\n") + "\n")
    }
}
