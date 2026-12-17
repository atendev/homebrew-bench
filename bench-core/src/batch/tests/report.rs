use super::*;

#[test]
fn bands_and_effective_cr() {
    assert_eq!(Band::of(0.96, 0.01), Band::Low);
    assert_eq!(Band::of(0.96, 0.05), Band::Moderate);
    assert_eq!(Band::of(0.7, 0.0), Band::High);
    let s = spec(fixture("ogre"), vec![1, 2], 2);
    let report = run(&s).unwrap();
    assert!(!report.summary.effective_cr.is_empty());
}

#[test]
fn html_follows_prototype_order_with_unique_ids() {
    let report = run(&spec(fixture("ogre"), vec![1, 2], 2)).unwrap();
    let html = &report.html;
    let order = ["id=\"headline\"", "id=\"levels\"", "id=\"cr\"", "id=\"findings\"", "id=\"assumptions\"", "id=\"repro\"", "id=\"method\"", "<footer>"];
    let positions: Vec<usize> = order.iter().map(|m| html.find(m).unwrap_or_else(|| panic!("{m} missing"))).collect();
    assert!(positions.windows(2).all(|w| w[0] < w[1]));
    let mut ids: Vec<&str> = html.match_indices(" id=\"").map(|(i, _)| html[i + 5..].split('"').next().unwrap()).collect();
    let n = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), n, "duplicate ids");
    assert!(html.contains("<html lang=\"en\">") && html.contains("<main>") && !html.contains("<script"));
    assert_eq!(html.matches("<caption>").count(), html.matches("<table>").count());
}

