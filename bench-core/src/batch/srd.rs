//! SRD 5.2.1 fact tables behind the report's claimed-CR block.

use super::SrdFacts;

/// SRD 5.2.1 XP budget per character at a party level: Low, Moderate, High.
fn budget_per_character(level: u8) -> Option<[u64; 3]> {
    const TABLE: [[u64; 3]; 20] = [
        [50, 75, 100], [100, 150, 200], [150, 225, 400], [250, 375, 500], [500, 750, 1100], [600, 1000, 1400],
        [750, 1300, 1700], [1000, 1700, 2100], [1300, 2000, 2600], [1600, 2300, 3100], [1900, 2900, 4100],
        [2200, 3700, 4700], [2600, 4200, 5400], [2900, 4900, 6200], [3300, 5400, 7800], [3800, 6100, 9800],
        [4500, 7200, 11700], [5000, 8700, 14200], [5500, 10700, 17200], [6400, 13200, 22000],
    ];
    TABLE.get(usize::from(level).checked_sub(1)?).copied()
}

pub(super) fn srd_facts(cr: Option<f64>, level: Option<u8>) -> SrdFacts {
    let xp = cr.and_then(srd_xp);
    let budget = level.and_then(budget_per_character).map(|b| b.map(|x| x * 4));
    let within = match (xp, budget) {
        (Some(xp), Some([low, moderate, high])) => Some(
            match xp {
                x if x <= low => "The claimed CR's XP fits the Low budget.",
                x if x <= moderate => "The claimed CR's XP fits the Moderate budget but not Low.",
                x if x <= high => "The claimed CR's XP fits the High budget but not Moderate.",
                _ => "The claimed CR's XP is over the High budget.",
            }
            .to_string(),
        ),
        _ => None,
    };
    SrdFacts { xp, proficiency_bonus: cr.map(proficiency), level, budget, within }
}

/// SRD 5.2.1 XP by challenge rating.
pub(super) fn srd_xp(cr: f64) -> Option<u64> {
    const TABLE: [(f64, u64); 34] = [
        (0.0, 10), (0.125, 25), (0.25, 50), (0.5, 100), (1.0, 200), (2.0, 450), (3.0, 700), (4.0, 1100),
        (5.0, 1800), (6.0, 2300), (7.0, 2900), (8.0, 3900), (9.0, 5000), (10.0, 5900), (11.0, 7200),
        (12.0, 8400), (13.0, 10000), (14.0, 11500), (15.0, 13000), (16.0, 15000), (17.0, 18000),
        (18.0, 20000), (19.0, 22000), (20.0, 25000), (21.0, 33000), (22.0, 41000), (23.0, 50000),
        (24.0, 62000), (25.0, 75000), (26.0, 90000), (27.0, 105000), (28.0, 120000), (29.0, 135000), (30.0, 155000),
    ];
    TABLE.iter().find(|(c, _)| (c - cr).abs() < 1e-9).map(|(_, xp)| *xp)
}

pub(super) fn proficiency(cr: f64) -> u32 {
    match cr {
        c if c < 5.0 => 2,
        c if c < 9.0 => 3,
        c if c < 13.0 => 4,
        c if c < 17.0 => 5,
        c if c < 21.0 => 6,
        c if c < 25.0 => 7,
        c if c < 29.0 => 8,
        _ => 9,
    }
}

pub(super) fn thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}
