use serde::{Deserialize, Serialize};
use super::AreaClass;

/// Stable policy identifier written into logs, reports and fingerprints.
pub const POLICY_ID: &str = "homebrew-bench.tactics";
/// Policy version. Bump it whenever scoring changes, so baselines go stale.
pub const POLICY_VERSION: u32 = 19;

/// Value of one AC point against one round of incoming attack-roll damage. A
/// d20 lands in an n-point band 5n% of the time, near 0.1n of the expected
/// damage (ADR 0012). The reaction reserve prices Shield and Parry with it.
pub const AC_POINT_VALUE: f64 = 0.1;

/// Rounds a timed modifier is valued over at most (ADR 0012). A concentration or longer duration
/// counts as the whole horizon, cut to the rounds the fight is expected to last and, for
/// concentration, weighted round by round by the chance the caster keeps it.
pub const BUFF_HORIZON: u32 = 2;

/// Share of a bearer's incoming damage that Advantage on saving throws is worth per round
/// (ADR 0012).
pub const SAVE_ADVANTAGE_VALUE: f64 = 0.3;

/// Value of one point of save bonus against one round of incoming save damage: half of
/// `AC_POINT_VALUE`, since a successful save usually still takes half damage (ADR 0012).
pub const SAVE_POINT_VALUE: f64 = 0.05;

/// Attack-roll points that Disadvantage on an opponent's attack rolls is worth (ADR 0012).
pub const ATTACK_DISADVANTAGE_POINTS: f64 = 5.0;

/// Score weights. Resource cost is 0.0 because a batch fight is one encounter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Weights {
    pub expected_damage: f64,
    pub control: f64,
    pub survival: f64,
    pub resource_cost: f64,
}

/// Assumed creatures caught by an area of each size class.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct AreaCounts {
    pub single: u32,
    pub small: u32,
    pub medium: u32,
    pub large: u32,
}

/// Every policy input a standing assumption may override.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PolicyConstants {
    pub weights: Weights,
    /// Living allies are healed only below this fraction of their maximum HP.
    pub heal_threshold: f64,
    /// Non-healers use consumables below this fraction of their maximum HP.
    pub consumable_threshold: f64,
    pub area_counts: AreaCounts,
    /// Downed opponents are legal targets.
    pub target_downed: bool,
}

impl Default for PolicyConstants {
    fn default() -> Self {
        Self {
            weights: Weights { expected_damage: 1.0, control: 1.0, survival: 1.0, resource_cost: 0.0 },
            heal_threshold: 0.5,
            consumable_threshold: 0.25,
            area_counts: AreaCounts { single: 1, small: 2, medium: 3, large: 4 },
            target_downed: false,
        }
    }
}

impl PolicyConstants {
    /// Apply one standing assumption. Returns `Ok(false)` when the path is not
    /// under `policy.`, so callers can route it elsewhere.
    pub fn apply(&mut self, path: &str, value: &serde_json::Value) -> Result<bool, String> {
        let Some(rest) = path.strip_prefix("policy.") else { return Ok(false) };
        let number = || value.as_f64().ok_or_else(|| format!("{path} needs a number"));
        let count = || {
            value.as_u64().filter(|n| *n >= 1).map(|n| n as u32).ok_or_else(|| format!("{path} needs a whole number of at least 1"))
        };
        match rest {
            "weights.expected_damage" => self.weights.expected_damage = number()?,
            "weights.control" => self.weights.control = number()?,
            "weights.survival" => self.weights.survival = number()?,
            "weights.resource_cost" => self.weights.resource_cost = number()?,
            "heal_threshold" => self.heal_threshold = number()?,
            "consumable_threshold" => self.consumable_threshold = number()?,
            "area_counts.single" => self.area_counts.single = count()?,
            "area_counts.small" => self.area_counts.small = count()?,
            "area_counts.medium" => self.area_counts.medium = count()?,
            "area_counts.large" => self.area_counts.large = count()?,
            "target_downed" => self.target_downed = value.as_bool().ok_or_else(|| format!("{path} needs true or false"))?,
            _ => return Err(format!("{path} is not a policy constant")),
        }
        Ok(true)
    }
}

/// Hash of the policy id, version and constants, for baseline fingerprints.
pub fn fingerprint(constants: &PolicyConstants) -> String {
    let value = serde_json::json!({ "id": POLICY_ID, "version": POLICY_VERSION, "constants": constants });
    crate::encounter::tamper_hash(&value)
}

impl Weights {
    /// The weighted sum of a plan's damage, control and survival, before any resource cost.
    pub fn value(&self, damage: f64, control: f64, survival: f64) -> f64 {
        self.expected_damage * damage + self.control * control + self.survival * survival
    }

    /// A plan's score: its weighted value less the weighted resource cost.
    pub fn score(&self, damage: f64, control: f64, survival: f64, cost: f64) -> f64 {
        self.value(damage, control, survival) - self.resource_cost * cost
    }
}

impl AreaCounts {
    pub(super) fn of(&self, class: AreaClass) -> usize {
        let count = match class {
            AreaClass::Small => self.small,
            AreaClass::Medium => self.medium,
            AreaClass::Large => self.large,
        };
        count as usize
    }
}
