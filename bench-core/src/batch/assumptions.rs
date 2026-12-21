//! Standing assumptions: splitting them into policy constants and ability resolutions, checking a run's
//! resolutions against the monster and spells, and the findings a report lists for them.

use std::collections::BTreeMap;

use super::{BatchError, BatchSpec, Finding, HomebrewSpellRow, SPELL_PATH};
use crate::effect::Lighting;
use crate::encounter::StandingAssumption;
use crate::spell::SpellEffect;
use crate::effect::Effect;
use crate::spell::SpellBook;
use crate::stat_block::{check_block_casts, AbilityEntry, AbilityKind, DefaultResolution, StatBlock};
use crate::tactics::PolicyConstants;

/// Split standing assumptions into policy constants and ability resolutions.
pub fn resolve_assumptions(assumptions: &[StandingAssumption]) -> Result<(PolicyConstants, BTreeMap<String, String>), BatchError> {
    let mut constants = PolicyConstants::default();
    let mut abilities = BTreeMap::new();
    for a in assumptions {
        if constants.apply(&a.path, &a.value).map_err(BatchError::Invalid)? {
            continue;
        }
        let value = a.value.as_str().map_or_else(|| a.value.to_string(), str::to_string);
        if let Some(rest) = a.path.strip_prefix(SPELL_PATH) {
            if spell_clause_path(rest).is_none() {
                return Err(BatchError::Invalid(format!(
                    "`{}` is not a spell clause path; use `spells.<id>.agent_clauses.<n>` or `spells.<id>.upcast_clause`",
                    a.path
                )));
            }
            if value.trim().is_empty() {
                return Err(BatchError::Invalid(format!("`{}` has an empty value; say how to play the clause, or use `ignored`", a.path)));
            }
            abilities.insert(a.path.clone(), value);
            continue;
        }
        match a.path.strip_prefix("abilities.") {
            Some(id) if !id.is_empty() => {
                if id.starts_with(SPELL_PATH) {
                    return Err(BatchError::Invalid(format!("`{}` names no ability; spell clauses take the path `{id}` without the `abilities.` prefix", a.path)));
                }
                abilities.insert(id.to_string(), value);
            }
            _ => {
                return Err(BatchError::Invalid(format!(
                    "`{}` is not a batch assumption path; use `policy.<constant>`, `abilities.<id>`, `spells.<id>.agent_clauses.<n>` or `spells.<id>.upcast_clause`",
                    a.path
                )))
            }
        }
    }
    Ok((constants, abilities))
}

/// Whether `rest` (a path after `spells.`) is `<id>.agent_clauses.<n>` or `<id>.upcast_clause`.
pub(super) fn spell_clause_path(rest: &str) -> Option<()> {
    let (head, last) = rest.rsplit_once('.')?;
    let id = if last == "upcast_clause" {
        head
    } else {
        last.parse::<usize>().ok()?;
        head.strip_suffix(".agent_clauses")?
    };
    (!id.is_empty()).then_some(())
}

/// One finding per resolved homebrew clause. Every clause must already have a resolution.
pub(crate) fn spell_clause_findings(spells: &[SpellEffect], resolutions: &BTreeMap<String, String>) -> Vec<Finding> {
    spell_clauses(spells)
        .into_iter()
        .map(|(path, clause)| {
            let value = &resolutions[&path];
            let name = spells.iter().find(|s| path.starts_with(&format!("{SPELL_PATH}{}.", s.id))).map_or(String::new(), |s| s.name.clone());
            let kind = if value == "ignored" { "ignored" } else { "assumed" };
            Finding { ability_id: path, name, kind: kind.into(), note: format!("Clause \"{clause}\" resolved by standing assumption: {value}.") }
        })
        .collect()
}

pub(crate) fn homebrew_spell_rows(spells: &[SpellEffect]) -> Vec<HomebrewSpellRow> {
    spells.iter().map(|s| HomebrewSpellRow { id: s.id.clone(), name: s.name.clone(), level: s.level, fingerprint: s.fingerprint(), intake_flags: s.intake_flags.clone() }).collect()
}

/// Every clause of the loaded homebrew entries, as its assumption path and the clause text.
pub(crate) fn spell_clauses(spells: &[SpellEffect]) -> Vec<(String, &str)> {
    let mut out = Vec::new();
    for spell in spells {
        for (n, clause) in spell.agent_clauses.iter().enumerate() {
            out.push((format!("{SPELL_PATH}{}.agent_clauses.{n}", spell.id), clause.as_str()));
        }
        if let Some(clause) = &spell.upcast_clause {
            out.push((format!("{SPELL_PATH}{}.upcast_clause", spell.id), clause.as_str()));
        }
    }
    out
}

/// Paths of homebrew clauses with no standing assumption. A homebrew entry never has a default (ADR 0021).
pub fn unresolved_spell_clauses(spells: &[SpellEffect], resolutions: &BTreeMap<String, String>) -> Vec<String> {
    spell_clauses(spells).into_iter().map(|(path, _)| path).filter(|path| !resolutions.contains_key(path)).collect()
}

pub(super) fn all_abilities(block: &StatBlock) -> impl Iterator<Item = &AbilityEntry> {
    block
        .traits
        .iter()
        .chain(&block.actions)
        .chain(&block.bonus_actions)
        .chain(&block.reactions)
        .chain(&block.legendary_actions)
}

/// Whether an assumption has anything to resolve on this ability: the engine cannot play it
/// (`unmodeled`) or it carries agent clauses.
pub(super) fn has_something_to_resolve(ability: &AbilityEntry) -> bool {
    ability.kind == AbilityKind::Unmodeled || !ability.agent_clauses.is_empty()
}

/// Refuses an `abilities.<id>` assumption that names no ability of the monster or one with
/// nothing to resolve. Spell clause paths are checked apart.
pub fn check_ability_assumptions(monster: &StatBlock, resolutions: &BTreeMap<String, String>) -> Result<(), BatchError> {
    for id in resolutions.keys().filter(|k| !k.starts_with(SPELL_PATH)) {
        let Some(ability) = all_abilities(monster).find(|a| &a.id == id) else {
            return Err(BatchError::Invalid(format!("`abilities.{id}` names no ability of {}", monster.name)));
        };
        if !has_something_to_resolve(ability) {
            let kind = match ability.kind {
                AbilityKind::Modeled => "modeled",
                AbilityKind::PartlyModeled => "partly_modeled",
                AbilityKind::Inert => "inert",
                AbilityKind::Unmodeled => "unmodeled",
            };
            return Err(BatchError::Invalid(format!(
                "`abilities.{id}` names {}'s {}, a `{kind}` ability with no agent clauses; an assumption only resolves what the engine can't play. To fight without it, edit a copy of the stat block.",
                monster.name, ability.name
            )));
        }
    }
    Ok(())
}

/// Ids of abilities batch refuses: unmodeled or carrying agent clauses, with
/// no imported default resolution and no standing assumption.
pub fn unresolved(monster: &StatBlock, resolutions: &BTreeMap<String, String>) -> Vec<String> {
    all_abilities(monster)
        .filter(|a| has_something_to_resolve(a))
        .filter(|a| a.default_resolution.is_none() && !resolutions.contains_key(&a.id))
        .map(|a| a.id.clone())
        .collect()
}

pub(super) fn findings(monster: &StatBlock, resolutions: &BTreeMap<String, String>, lighting: Lighting) -> Vec<Finding> {
    let mut out = Vec::new();
    for a in all_abilities(monster) {
        let (kind, note) = if let Some(value) = resolutions.get(&a.id) {
            let kind = if value == "ignored" { "ignored" } else { "assumed" };
            let note = if kind == "ignored" && !a.effects.is_empty() && !a.agent_clauses.is_empty() {
                format!("Modeled effects run; agent judgment left out: {}", a.agent_clauses.join(" "))
            } else {
                format!("Resolved by standing assumption: {value}.")
            };
            (kind, note)
        } else if let Some(line) = lighting_line(a, lighting) {
            let kind = if a.default_resolution == Some(DefaultResolution::Skipped) { "skipped" } else { "lighting" };
            match a.agent_clauses.is_empty() {
                true => (kind, line),
                false => (kind, format!("{line} Agent judgment left out: {}", a.agent_clauses.join(" "))),
            }
        } else if let Some(resolution) = a.default_resolution {
            match resolution {
                DefaultResolution::Skipped => ("skipped", "Not modeled in phase 1; results may understate or overstate the monster.".into()),
                DefaultResolution::Neutral => ("neutral", "SRD default: no combat effect.".into()),
                DefaultResolution::BaseForm => ("base_form", "SRD default: the monster stays in its stat-block form.".into()),
            }
        } else if a.kind == AbilityKind::Inert {
            ("inert", "No combat effect in this encounter.".into())
        } else if !a.agent_clauses.is_empty() {
            ("agent_clause", format!("Modeled effects run; agent judgment left out: {}", a.agent_clauses.join(" ")))
        } else {
            continue;
        };
        out.push(Finding { ability_id: a.id.clone(), name: a.name.clone(), kind: kind.into(), note });
    }
    out
}

pub(super) fn lighting_line(ability: &AbilityEntry, lighting: Lighting) -> Option<String> {
    let required = ability.effects.iter().find_map(|e| match e {
        Effect::RollModifier(m) => Some(m.lighting),
        _ => None,
    })?;
    let on = if lighting.meets(required) { "on" } else { "off" };
    Some(format!("Applies in {}; {on} in this run.", light_words(required)))
}

pub(super) fn light_words(lighting: Lighting) -> &'static str {
    match lighting {
        Lighting::Unspecified => "unspecified light",
        Lighting::DimLight => "Dim Light",
        Lighting::BrightLight => "Bright Light",
        Lighting::Sunlight => "sunlight",
        Lighting::Darkness => "Darkness",
    }
}

pub(super) fn lighting_row(lighting: Lighting) -> &'static str {
    match lighting {
        Lighting::Unspecified => "unspecified, lighting traits off",
        Lighting::DimLight => "dim light",
        Lighting::BrightLight => "bright light",
        Lighting::Sunlight => "sunlight (also Bright Light)",
        Lighting::Darkness => "darkness (nonmagical), a creature without Darkvision, Blindsight or Truesight sees no one; spell targeting not gated by sight",
    }
}

pub(crate) fn check_spell_clause_paths(spells: &[SpellEffect], resolutions: &BTreeMap<String, String>) -> Result<(), BatchError> {
    let clauses = spell_clauses(spells);
    match resolutions.keys().find(|k| k.starts_with(SPELL_PATH) && !clauses.iter().any(|(p, _)| p == *k)) {
        Some(path) => Err(BatchError::Invalid(format!("`{path}` names no clause of a loaded homebrew spell; pass the spell's file with `--spell`"))),
        None => Ok(()),
    }
}

pub(super) fn prepare(spec: &BatchSpec) -> Result<(PolicyConstants, BTreeMap<String, String>), BatchError> {
    if spec.fights == 0 || spec.max_rounds == 0 || spec.monster_copies == 0 {
        return Err(BatchError::Invalid("fights, max rounds and monster copies must be at least 1".into()));
    }
    let (constants, resolutions) = resolve_assumptions(&spec.assumptions)?;
    check_spell_clause_paths(&spec.homebrew_spells, &resolutions)?;
    check_ability_assumptions(&spec.monster, &resolutions)?;
    let mut refused = unresolved(&spec.monster, &resolutions);
    refused.extend(unresolved_spell_clauses(&spec.homebrew_spells, &resolutions));
    if !refused.is_empty() {
        return Err(BatchError::Unresolved(refused));
    }
    let missing: Vec<String> = spec.levels.iter().filter(|l| !spec.party.contains_key(l)).map(u8::to_string).collect();
    if !missing.is_empty() {
        return Err(BatchError::NotFound(format!("party `{}` has no stat blocks for level {}", spec.party_name, missing.join(", "))));
    }
    let book = SpellBook::new(&spec.homebrew_spells).map_err(|e| BatchError::Invalid(e.to_string()))?;
    let party = spec.levels.iter().flat_map(|l| &spec.party[l]);
    std::iter::once(&spec.monster).chain(party).try_for_each(|b| check_block_casts(b, &book)).map_err(BatchError::Invalid)?;
    Ok((constants, resolutions))
}
