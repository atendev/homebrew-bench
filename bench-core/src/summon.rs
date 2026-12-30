//! The `summon` effect: a creature made by a spell, held as an inline stat block template
//! whose numbers may be formulas over the cast (ADR 0026).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::stat_block::{sections, StatBlock};

/// Most combatants one cast may make.
pub const MAX_SUMMONS: i64 = 10;

/// What a summon needs from its caster to act.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SummonCommand {
    /// Always commanded ("no action required by you").
    #[default]
    Free,
    /// The caster's Bonus Action commands every summon of the cast; until it does, a summon only Dodges.
    BonusAction,
}

/// The `summon` effect.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Summon {
    /// How many combatants: an integer or `{"calc": "<formula>"}`.
    pub count: Value,
    #[serde(default)]
    pub command: SummonCommand,
    /// A stat block whose integer fields may be `{"calc": "<formula>"}`.
    pub stat_block: Value,
    /// The spell that made it; set when the cast resolves, never read from a spell file.
    #[serde(skip)]
    #[schemars(skip)]
    pub spell_id: String,
    /// Set on a pre-cast, whose creature starts where its caster stands; never read from a spell
    /// file.
    #[serde(skip)]
    #[schemars(skip)]
    pub pre_cast: bool,
}

/// The cast numbers a formula may name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Inputs {
    pub cast_level: i64,
    pub spell_attack_bonus: i64,
    pub spell_save_dc: i64,
    pub spellcasting_modifier: i64,
    pub proficiency_bonus: i64,
}

impl Inputs {
    /// The smallest value each input can take.
    pub const LOW: Inputs = Inputs { cast_level: 1, spell_attack_bonus: -3, spell_save_dc: 5, spellcasting_modifier: -5, proficiency_bonus: 2 };
    /// The largest value each input can take: a level 9 slot, a 30 ability score, and the
    /// proficiency bonus of a CR 30 monster (9), so DC 8 + 10 + 9 and attack +19.
    pub const HIGH: Inputs = Inputs { cast_level: 9, spell_attack_bonus: 19, spell_save_dc: 27, spellcasting_modifier: 10, proficiency_bonus: 9 };

    fn corners() -> impl Iterator<Item = Inputs> {
        (0..32u32).map(|bits| {
            let pick = |bit: u32, low: i64, high: i64| if bits >> bit & 1 == 1 { high } else { low };
            Inputs {
                cast_level: pick(0, Self::LOW.cast_level, Self::HIGH.cast_level),
                spell_attack_bonus: pick(1, Self::LOW.spell_attack_bonus, Self::HIGH.spell_attack_bonus),
                spell_save_dc: pick(2, Self::LOW.spell_save_dc, Self::HIGH.spell_save_dc),
                spellcasting_modifier: pick(3, Self::LOW.spellcasting_modifier, Self::HIGH.spellcasting_modifier),
                proficiency_bonus: pick(4, Self::LOW.proficiency_bonus, Self::HIGH.proficiency_bonus),
            }
        })
    }

    fn named(&self, name: &str) -> Option<i64> {
        Some(match name {
            "cast_level" => self.cast_level,
            "spell_attack_bonus" => self.spell_attack_bonus,
            "spell_save_dc" => self.spell_save_dc,
            "spellcasting_modifier" => self.spellcasting_modifier,
            "proficiency_bonus" => self.proficiency_bonus,
            _ => return None,
        })
    }
}

/// Evaluates a formula: integers, the five cast names, `+ - * /` and parentheses. Division
/// rounds down. Any other name, a decimal point or a zero divisor is refused.
pub fn calc(formula: &str, inputs: &Inputs) -> Result<i64, String> {
    let mut parser = Parser { chars: formula.chars().filter(|c| !c.is_whitespace()).collect(), at: 0, inputs };
    let value = parser.expr().map_err(|e| format!("formula \"{formula}\": {e}"))?;
    if parser.at < parser.chars.len() {
        return Err(format!("formula \"{formula}\": unexpected \"{}\"", parser.chars[parser.at]));
    }
    Ok(value)
}

struct Parser<'a> {
    chars: Vec<char>,
    at: usize,
    inputs: &'a Inputs,
}

impl Parser<'_> {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    fn expr(&mut self) -> Result<i64, String> {
        let mut value = self.term()?;
        while let Some(op @ ('+' | '-')) = self.peek() {
            self.at += 1;
            let rhs = self.term()?;
            value = if op == '+' { value.checked_add(rhs) } else { value.checked_sub(rhs) }.ok_or("overflow")?;
        }
        Ok(value)
    }

    fn term(&mut self) -> Result<i64, String> {
        let mut value = self.unary()?;
        while let Some(op @ ('*' | '/')) = self.peek() {
            self.at += 1;
            let rhs = self.unary()?;
            value = if op == '*' {
                value.checked_mul(rhs).ok_or("overflow")?
            } else if rhs == 0 {
                return Err("division by zero".into());
            } else {
                value / rhs - i64::from(value % rhs != 0 && (value < 0) != (rhs < 0))
            };
        }
        Ok(value)
    }

    fn unary(&mut self) -> Result<i64, String> {
        if self.peek() == Some('-') {
            self.at += 1;
            return self.unary().map(|v| -v);
        }
        self.atom()
    }

    fn atom(&mut self) -> Result<i64, String> {
        match self.peek() {
            Some('(') => {
                self.at += 1;
                let value = self.expr()?;
                if self.peek() != Some(')') {
                    return Err("missing \")\"".into());
                }
                self.at += 1;
                Ok(value)
            }
            Some(c) if c.is_ascii_digit() => {
                let start = self.at;
                while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                    self.at += 1;
                }
                if self.peek() == Some('.') {
                    return Err("only integers are allowed".into());
                }
                self.chars[start..self.at].iter().collect::<String>().parse().map_err(|_| "number too large".into())
            }
            Some(c) if c.is_ascii_alphabetic() || c == '_' => {
                let start = self.at;
                while self.peek().is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
                    self.at += 1;
                }
                let name: String = self.chars[start..self.at].iter().collect();
                self.inputs.named(&name).ok_or_else(|| {
                    format!("\"{name}\" is not a cast number (cast_level, spell_attack_bonus, spell_save_dc, spellcasting_modifier, proficiency_bonus)")
                })
            }
            Some(c) => Err(format!("unexpected \"{c}\"")),
            None => Err("the formula ends early".into()),
        }
    }
}

/// An integer, or the object `{"calc": "<formula>"}`, as a number at these inputs.
pub fn number(value: &Value, inputs: &Inputs) -> Result<i64, String> {
    match value {
        Value::Number(n) => n.as_i64().ok_or_else(|| format!("{n} is not an integer")),
        Value::Object(map) if map.len() == 1 && map.get("calc").is_some_and(Value::is_string) => {
            calc(map["calc"].as_str().unwrap_or_default(), inputs)
        }
        other => Err(format!("{other} is not an integer or a {{\"calc\": ...}} formula")),
    }
}

/// The template with every `{"calc": ...}` replaced by its integer at these inputs.
pub fn resolve(template: &Value, inputs: &Inputs) -> Result<Value, String> {
    Ok(match template {
        Value::Object(map) if map.contains_key("calc") => Value::from(number(template, inputs)?),
        Value::Object(map) => Value::Object(map.iter().map(|(k, v)| Ok((k.clone(), resolve(v, inputs)?))).collect::<Result<_, String>>()?),
        Value::Array(list) => Value::Array(list.iter().map(|v| resolve(v, inputs)).collect::<Result<_, String>>()?),
        other => other.clone(),
    })
}

/// Whether any `{"calc": ...}` formula is still in the value.
pub fn has_calc(value: &Value) -> bool {
    match value {
        Value::Object(map) => map.contains_key("calc") || map.values().any(has_calc),
        Value::Array(list) => list.iter().any(has_calc),
        _ => false,
    }
}

/// Whether any `{"calc": ...}` formula in the value names `cast_level`. No other cast number's
/// name contains it.
fn names_cast_level(value: &Value) -> bool {
    match value {
        Value::Object(map) => match map.get("calc") {
            Some(formula) => formula.as_str().is_some_and(|f| f.contains("cast_level")),
            None => map.values().any(names_cast_level),
        },
        Value::Array(list) => list.iter().any(names_cast_level),
        _ => false,
    }
}

fn names_summon(value: &Value) -> bool {
    match value {
        Value::Object(map) => map.contains_key("summon") || map.values().any(names_summon),
        Value::Array(list) => list.iter().any(names_summon),
        _ => false,
    }
}

impl Summon {
    /// Whether a higher slot changes the creatures through `count` or `stat_block`.
    pub(crate) fn scales_with_cast_level(&self) -> bool {
        names_cast_level(&self.count) || names_cast_level(&self.stat_block)
    }

    /// The number of combatants this cast makes: zero when the formula comes out below 1.
    pub fn count_at(&self, inputs: &Inputs) -> Result<usize, String> {
        number(&self.count, inputs).map(|n| n.clamp(0, MAX_SUMMONS) as usize)
    }

    /// The stat block at these inputs.
    pub fn stat_block_at(&self, inputs: &Inputs) -> Result<StatBlock, String> {
        let resolved = resolve(&self.stat_block, inputs)?;
        serde_json::from_value(resolved).map_err(|e| e.to_string())
    }

    /// The loader's rules: every formula reads, the count never passes 10 at the largest input
    /// of any cast number (checked at every low and high corner), and the stat block reads at
    /// both extremes with no `unmodeled` ability and no agent clause, since nothing asks about a
    /// template's abilities. No slot is below the spell's own level, so that is the stat block's lowest
    /// `cast_level`. `spell_level` is None for a summon written in a stat block, which is used
    /// with no cast numbers and so takes no formula.
    pub fn check(&self, spell_level: Option<u8>) -> Result<(), String> {
        if spell_level.is_none() && (has_calc(&self.count) || has_calc(&self.stat_block)) {
            return Err("a summon in a stat block takes no formula, since no cast gives it numbers; write the number".into());
        }
        for inputs in Inputs::corners() {
            let count = number(&self.count, &inputs).map_err(|e| format!("summon count: {e}"))?;
            if count > MAX_SUMMONS {
                return Err(format!("summon count reaches {count} (cast_level {}, spellcasting_modifier {}, proficiency_bonus {}); a cast makes at most {MAX_SUMMONS}", inputs.cast_level, inputs.spellcasting_modifier, inputs.proficiency_bonus));
            }
        }
        if number(&self.count, &Inputs::HIGH)? < 1 {
            return Err("summon count is below 1 at the largest inputs, so the summon never makes a creature".into());
        }
        if names_summon(&self.stat_block) {
            return Err("a summon's stat block can't summon".into());
        }
        let lowest = Inputs { cast_level: i64::from(spell_level.unwrap_or(0)).max(Inputs::LOW.cast_level), ..Inputs::LOW };
        for inputs in [lowest, Inputs::HIGH] {
            let block = self.stat_block_at(&inputs).map_err(|e| format!("summon stat_block: {e}"))?;
            if block.hit_points.average < 1 {
                return Err(format!("summon stat_block has {} hit points at cast_level {}; a summon needs at least 1", block.hit_points.average, inputs.cast_level));
            }
            let unplayable = sections(&block).find(|(_, a)| a.needs_resolution());
            if let Some((_, ability)) = unplayable {
                let holder = if spell_level.is_some() { "spell's" } else { "summoning ability's" };
                return Err(format!(
                    "summon stat_block: ability {} is unmodeled or has agent_clauses; make it modeled and put the leftover sentence in the {holder} agent_clauses",
                    ability.id
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn at(level: i64, modifier: i64) -> Inputs {
        Inputs { cast_level: level, spell_attack_bonus: 7, spell_save_dc: 15, spellcasting_modifier: modifier, proficiency_bonus: 3 }
    }

    #[test]
    fn formulas_read_cast_numbers_and_round_down() {
        let i = at(5, 3);
        assert_eq!(calc("10 + 10 * cast_level", &i), Ok(60));
        assert_eq!(calc("cast_level / 2", &i), Ok(2));
        assert_eq!(calc("(cast_level - 3) * spellcasting_modifier", &i), Ok(6));
        assert_eq!(calc("spell_save_dc + proficiency_bonus + spell_attack_bonus", &i), Ok(25));
        assert_eq!(calc("-7 / 2", &i), Ok(-4));
    }

    #[test]
    fn other_references_and_non_integers_are_refused() {
        let i = at(5, 3);
        assert!(calc("strength", &i).unwrap_err().contains("not a cast number"));
        assert!(calc("2.5 * cast_level", &i).unwrap_err().contains("integers"));
        assert!(calc("cast_level / 0", &i).unwrap_err().contains("zero"));
        assert!(calc("cast_level +", &i).is_err());
        assert!(calc("cast_level )", &i).is_err());
    }

    fn summon(count: Value) -> Summon {
        serde_json::from_value(json!({
            "count": count,
            "command": "bonus_action",
            "stat_block": {
                "id": "drake", "name": "Drake", "source": "homebrew", "schema_version": "1", "size": "medium",
                "type": "dragon", "alignment": "neutral", "armor_class": [{"value": {"calc": "10 + cast_level"}}],
                "hit_points": {"average": {"calc": "50 + 10 * (cast_level - 5)"}, "dice": "1d8"},
                "speeds": {"walk": {"feet": 30, "hover": false}}, "ability_scores": {"strength": 10, "dexterity": 10, "constitution": 10, "intelligence": 10, "wisdom": 10, "charisma": 10},
                "initiative": 0, "proficiency_bonus": {"calc": "proficiency_bonus"}, "senses": {"passive_perception": 10}
            }
        }))
        .unwrap()
    }

    #[test]
    fn count_is_capped_at_the_largest_inputs() {
        assert!(summon(json!(3)).count_at(&at(5, 3)).is_ok());
        assert_eq!(summon(json!({"calc": "spellcasting_modifier"})).count_at(&at(5, 3)), Ok(3));
        assert_eq!(summon(json!({"calc": "spellcasting_modifier"})).count_at(&at(5, -2)), Ok(0));
        let err = summon(json!({"calc": "spellcasting_modifier + 1"})).check(Some(0)).unwrap_err();
        assert!(err.contains("at most 10"), "{err}");
        let err = summon(json!({"calc": "cast_level + proficiency_bonus"})).check(Some(0)).unwrap_err();
        assert!(err.contains("at most 10"), "{err}");
        assert!(summon(json!({"calc": "spellcasting_modifier"})).check(Some(0)).is_ok());
    }

    #[test]
    fn count_that_never_reaches_one_is_refused() {
        assert!(summon(json!(0)).check(Some(0)).unwrap_err().contains("below 1"));
    }

    #[test]
    fn a_template_ability_that_needs_an_assumption_is_refused() {
        let clause = json!({"id": "gore", "name": "Gore", "kind": "modeled", "agent_clauses": ["The target is dazed."]});
        let unmodeled = json!({"id": "gore", "name": "Gore"});
        for (section, ability) in [("actions", &clause), ("traits", &unmodeled)] {
            let mut drake = summon(json!(1));
            drake.stat_block[section] = json!([ability]);
            let err = drake.check(Some(0)).unwrap_err();
            assert!(err.contains("gore") && err.contains("agent_clauses"), "{err}");
        }
        let mut drake = summon(json!(1));
        drake.stat_block["traits"] = json!([{"id": "scales", "name": "Scales", "kind": "inert"}]);
        assert_eq!(drake.check(Some(0)), Ok(()));
    }

    #[test]
    fn template_resolves_its_formulas_into_a_stat_block() {
        let block = summon(json!(1)).stat_block_at(&at(7, 3)).unwrap();
        assert_eq!(block.hit_points.average, 70);
        assert_eq!(block.proficiency_bonus, 3);
    }
}
