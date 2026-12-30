//! Which measured fixtures make up a panel level.

use super::{control_spell_level, in_band, Member, PanelLevel, BAND_CENTER, PER_SHAPE};

/// Members in the band, nearest `BAND_CENTER` first, then by id.
fn ranked(pool: &[Member]) -> Vec<&Member> {
    let mut out: Vec<&Member> = pool.iter().filter(|m| in_band(m.win_rate)).collect();
    out.sort_by(|a, b| (a.win_rate - BAND_CENTER).abs().total_cmp(&(b.win_rate - BAND_CENTER).abs()).then_with(|| a.id.cmp(&b.id)));
    out
}

/// Up to `PER_SHAPE` of `pool`: the members of `prior` still in it, then the rest in `pool`'s order.
fn keep_and_fill<'a>(pool: &[&'a Member], prior: &[Member]) -> Vec<&'a Member> {
    let mut chosen = pool.to_vec();
    chosen.sort_by_key(|m| !prior.iter().any(|p| p.id == m.id));
    chosen.truncate(PER_SHAPE);
    chosen
}

/// `pool`'s members that are in `chosen`, in `pool`'s order.
fn in_order(pool: &[&Member], chosen: &[&Member]) -> Vec<Member> {
    pool.iter().filter(|m| chosen.iter().any(|c| c.id == m.id)).map(|m| (*m).clone()).collect()
}

/// The panel at one party level from the control measurements of every fixture in each shape.
/// Each shape holds up to `PER_SHAPE` members in the band: those of `prior` still in it, then the
/// nearest its middle. When no single member casts, the best-placed spellcaster in the band replaces
/// the new member farthest from the middle, or the farthest kept one if none is new. A group
/// member's CR is below every single member's.
pub fn select(party_level: u8, singles: &[Member], groups: &[Member], prior: Option<&PanelLevel>) -> PanelLevel {
    let pool = ranked(singles);
    let mut chosen = keep_and_fill(&pool, prior.map_or(&[], |p| &p.single));
    if !chosen.iter().any(|m| m.spellcaster) {
        if let Some(caster) = pool.iter().find(|m| m.spellcaster) {
            // A caster left out means the shape is full, and its last member is the one to give way.
            chosen.pop();
            chosen.push(caster);
        }
    }
    let single = in_order(&pool, &chosen);
    let spellcasting_fixture = single.iter().find(|m| m.spellcaster).map(|m| m.id.clone());
    let lowest = single.iter().map(|m| m.cr).fold(f64::INFINITY, f64::min);
    let lower: Vec<&Member> = ranked(groups).into_iter().filter(|m| m.cr < lowest).collect();
    let group = in_order(&lower, &keep_and_fill(&lower, prior.map_or(&[], |p| &p.group)));
    PanelLevel { party_level, control_spell_level: control_spell_level(party_level), single, group, spellcasting_fixture, cells: Vec::new() }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{lower, member};
    use super::*;

    #[test]
    fn selection_keeps_members_in_the_band_nearest_its_middle() {
        let pool = vec![
            member("a", 0.39, false),
            member("b", 0.40, false),
            member("c", 0.62, false),
            member("d", 0.80, false),
            member("e", 0.81, false),
            member("f", 0.55, false),
            member("g", 0.58, false),
        ];
        let level = select(5, &pool, &lower(&pool), None);
        let ids = |ms: &[Member]| ms.iter().map(|m| m.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(&level.single), vec!["c", "g", "f", "b", "d"]);
        assert_eq!(ids(&level.group), vec!["c", "g", "f", "b", "d"]);
        assert_eq!(level.control_spell_level, 3);
        let edges = select(5, &[member("a", 0.39, false), member("b", 0.40, false), member("d", 0.80, false), member("e", 0.81, false)], &[], None);
        assert_eq!(ids(&edges.single), vec!["b", "d"], "the band's ends count");
        assert!(edges.group.is_empty());
    }

    fn ids(members: &[Member]) -> Vec<&str> {
        members.iter().map(|m| m.id.as_str()).collect()
    }

    fn pool(rates: &[(&str, f64)]) -> Vec<Member> {
        rates.iter().map(|(id, rate)| member(id, *rate, false)).collect()
    }

    #[test]
    fn a_member_keeps_its_place_while_its_cell_is_in_the_band() {
        let before = pool(&[("a", 0.75), ("b", 0.70), ("c", 0.68), ("d", 0.66), ("e", 0.64), ("f", 0.62)]);
        let first = select(5, &before, &lower(&before), None);
        let after = pool(&[("a", 0.75), ("b", 0.85), ("c", 0.68), ("d", 0.66), ("e", 0.64), ("f", 0.62), ("new", 0.60), ("near", 0.61)]);
        let kept = select(5, &after, &lower(&after), Some(&first));
        assert_eq!(ids(&kept.single), vec!["new", "f", "e", "d", "c", "a"], "only b's place is filled, nearest 60% first");
        assert_eq!(ids(&kept.group), ids(&kept.single));
        assert_eq!(select(5, &after, &lower(&after), Some(&kept)), kept, "unchanged cells give the same panel");
        assert_eq!(ids(&select(5, &after, &[], None).single), vec!["new", "near", "f", "e", "d", "c"], "without the old members the nearest six are picked");
    }

    #[test]
    fn a_missing_caster_replaces_the_farthest_new_member_or_else_the_farthest_kept_one() {
        let six = pool(&[("a", 0.60), ("b", 0.61), ("c", 0.62), ("d", 0.63), ("e", 0.64), ("f", 0.65)]);
        let first = select(5, &six, &[], None);
        let mut with_mage = six.clone();
        with_mage.push(member("mage", 0.79, true));
        assert_eq!(ids(&select(5, &with_mage, &[], Some(&first)).single), vec!["a", "b", "c", "d", "e", "mage"], "no member is new, so the farthest kept one gives way");
        with_mage[0].win_rate = 0.90;
        with_mage.push(member("g", 0.70, false));
        assert_eq!(ids(&select(5, &with_mage, &[], Some(&first)).single), vec!["b", "c", "d", "e", "f", "mage"], "the new g gives way before any kept member");
    }

    #[test]
    fn a_kept_group_member_must_still_sit_below_every_single_members_cr() {
        let at = |id: &str, cr: f64| Member { cr, ..member(id, 0.60, false) };
        let first = select(7, &[at("big", 8.0)], &[at("low", 3.0), at("mid", 5.0)], None);
        let next = select(7, &[at("small", 4.0)], &[at("low", 3.0), at("mid", 5.0)], Some(&first));
        assert_eq!(ids(&next.group), vec!["low"]);
    }

    #[test]
    fn group_members_sit_below_every_single_members_cr() {
        let at = |id: &str, cr: f64| Member { cr, ..member(id, 0.60, false) };
        let level = select(7, &[at("big", 8.0), at("bigger", 11.0)], &[at("low", 3.0), at("even", 8.0), at("high", 12.0)], None);
        assert_eq!(level.group.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), vec!["low"]);
        let no_singles = select(7, &[], &[at("high", 12.0)], None);
        assert_eq!(no_singles.group.len(), 1, "with no single member there is no CR to stay under");
    }

    #[test]
    fn selection_keeps_a_spellcaster_in_the_band_or_records_there_is_none() {
        let mut pool: Vec<Member> = ["a", "b", "c", "d", "e", "f"].iter().zip(0..).map(|(id, i)| member(id, 0.60 + f64::from(i) / 100.0, false)).collect();
        pool.extend([member("mage", 0.75, true), member("lich", 0.90, true)]);
        let level = select(9, &pool, &[], None);
        assert_eq!(level.single.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), vec!["a", "b", "c", "d", "e", "mage"]);
        assert_eq!(level.spellcasting_fixture.as_deref(), Some("mage"));
        let none = select(9, &pool[..3], &[], None);
        assert_eq!(none.spellcasting_fixture, None);
        let text = serde_json::to_string(&none).unwrap();
        assert!(text.contains(r#""spellcasting_fixture":null"#), "the absence is written out: {text}");
    }
}
