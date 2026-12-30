//! The static HTML report page.

use super::{lighting_row, proficiency, srd_xp, thousands, Summary};
use crate::baseline::cr_word;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn num(x: f64) -> String {
    format!("{x:.1}")
}

const STYLE: &str = ":root { color-scheme: light; --ink:#18212b; --muted:#5d6873; --line:#d7dde3; --panel:#f5f7f9; --blue:#075985; --warn:#7c2d12; --good:#166534; }
    * { box-sizing:border-box; }
    body { margin:0; color:var(--ink); background:#fff; font:16px/1.5 system-ui,-apple-system,BlinkMacSystemFont,\"Segoe UI\",sans-serif; }
    main { max-width:1180px; margin:auto; padding:2rem 1rem 4rem; }
    h1,h2,h3 { line-height:1.2; margin:0 0 .75rem; }
    h1 { font-size:clamp(2rem,4vw,3.2rem); }
    h2 { margin-top:2.5rem; border-bottom:2px solid var(--line); padding-bottom:.45rem; }
    h3 { margin-top:1.5rem; }
    p { max-width:78ch; }
    a { color:var(--blue); text-underline-offset:3px; }
    a:focus-visible { outline:3px solid #f59e0b; outline-offset:3px; }
    .eyebrow { color:var(--muted); text-transform:uppercase; letter-spacing:.08em; font-weight:700; font-size:.8rem; }
    .grid { display:grid; grid-template-columns:repeat(auto-fit,minmax(210px,1fr)); gap:1rem; }
    .card { border:1px solid var(--line); border-radius:8px; padding:1rem; background:var(--panel); }
    .card strong { display:block; font-size:1.45rem; }
    .good { color:var(--good); }
    .warn { color:var(--warn); font-weight:700; }
    table { width:100%; border-collapse:collapse; margin:1rem 0; font-variant-numeric:tabular-nums; }
    caption { text-align:left; font-weight:700; margin-bottom:.5rem; }
    th,td { border:1px solid var(--line); padding:.55rem .65rem; text-align:left; vertical-align:top; }
    th { background:#e9eef2; }
    tbody tr:nth-child(even) { background:#fafbfc; }
    .scroll { overflow-x:auto; }
    code { background:#edf1f4; padding:.1rem .3rem; border-radius:3px; }
    .two { display:grid; grid-template-columns:repeat(auto-fit,minmax(320px,1fr)); gap:1.5rem; }
    dt { font-weight:700; margin-top:.7rem; }
    dd { margin-left:0; color:var(--muted); }
    footer { border-top:1px solid var(--line); margin-top:3rem; padding-top:1rem; color:var(--muted); font-size:.9rem; }";

/// The static report page, in the section order of `docs/prototypes/report-format.html`.
pub fn render_html(s: &Summary) -> String {
    let mut h = String::new();
    document_head(&mut h, s);
    headline(&mut h, s);
    results_by_level(&mut h, s);
    cr_reference(&mut h, s);
    findings(&mut h, s);
    standing_assumptions(&mut h, s);
    reproducibility(&mut h, s);
    method(&mut h, s);
    footer(&mut h);
    h
}

fn document_head(h: &mut String, s: &Summary) {
    let name = esc(&s.monster_name);
    h.push_str(&format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n  <meta charset=\"utf-8\">\n  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n  <title>Batch report: {name}</title>\n  <style>\n    {STYLE}\n  </style>\n</head>\n<body>\n<main>\n"
    ));
    let levels_text = match (s.levels.first(), s.levels.last()) {
        (Some(a), Some(b)) if a.level != b.level => format!("party levels {} through {}", a.level, b.level),
        (Some(a), _) => format!("party level {}", a.level),
        _ => "no party levels".into(),
    };
    h.push_str(&format!(
        "  <header>\n    <p class=\"eyebrow\">Homebrew Bench batch report</p>\n    <h1>{name}</h1>\n    <p>One {name} against the {} party, {} fights per level, for {levels_text}.</p>\n  </header>\n\n",
        esc(&s.party),
        s.fights_per_level
    ));
}

fn headline(h: &mut String, s: &Summary) {
    let rep = s.representative_level.and_then(|l| s.levels.iter().find(|c| c.level == l));
    let claimed = s.claimed_cr.map_or("None".to_string(), cr_word);
    let xp = s.claimed_cr.and_then(srd_xp).map_or("No SRD XP reference".to_string(), |xp| format!("SRD XP reference: {}", thousands(xp)));
    let comparison = match (s.claimed_cr, s.effective_cr.parse::<f64>().ok()) {
        (Some(c), Some(e)) if e > c.max(1.0) => "Above claimed CR",
        (Some(c), Some(e)) if e < c.max(1.0) => "Below claimed CR",
        (Some(_), Some(_)) => "Matches claimed CR",
        (Some(_), None) if s.effective_cr.starts_with("over") => "Above claimed CR",
        (Some(_), None) => "Below claimed CR",
        _ => "No claimed CR",
    };
    let comparison = match s.comparison.as_ref().map(|c| c.verdict_kind.as_str()) {
        Some("harder") => "Harder than fixtures",
        Some("easier") => "Easier than fixtures",
        Some("no_threat") => "No threat at this level",
        Some("matches") => "Matches fixtures",
        _ => comparison,
    };
    let rep_text = rep.map_or("No representative level".to_string(), |c| format!("At party level {}, this reads {}.", c.level, c.band.word()));
    let band = rep.map_or("—", |c| c.band.word());
    h.push_str("  <section aria-labelledby=\"headline\">\n    <h2 id=\"headline\">Headline reading</h2>\n    <div class=\"grid\">\n");
    h.push_str(&format!("      <div class=\"card\"><span class=\"eyebrow\">Claimed CR</span><strong>{claimed}</strong><span>{xp}</span></div>\n"));
    h.push_str(&format!("      <div class=\"card\"><span class=\"eyebrow\">Effective CR</span><strong>{}</strong><span>Lowest whole level reading Low</span></div>\n", esc(&s.effective_cr)));
    h.push_str(&format!("      <div class=\"card\"><span class=\"eyebrow\">Claimed-CR comparison</span><strong>{comparison}</strong><span>{rep_text}</span></div>\n"));
    h.push_str(&format!("      <div class=\"card\"><span class=\"eyebrow\">Representative band</span><strong>{band}</strong><span>Project calibration, not an SRD threshold</span></div>\n    </div>\n"));
    for w in &s.warnings {
        h.push_str(&format!("    <p class=\"warn\">Warning: {}</p>\n", esc(w)));
    }
    h.push_str("  </section>\n\n");
}

fn results_by_level(h: &mut String, s: &Summary) {
    let name = esc(&s.monster_name);
    h.push_str(&format!(
        "  <section aria-labelledby=\"levels\">\n    <h2 id=\"levels\">Results by party level</h2>\n    <p>Each row represents {} fights. Median is the primary statistic. Mean follows in parentheses. P10–P90 gives the spread. DPR means total monster damage divided by encounter rounds. Stalemates hit the {}-round cap and count as neither wins nor losses.</p>\n    <div class=\"scroll\">\n      <table>\n        <caption>Results for {name} by party level</caption>\n        <thead><tr><th scope=\"col\">Level</th><th scope=\"col\">Wins</th><th scope=\"col\">Deaths</th><th scope=\"col\">Win rate</th><th scope=\"col\">Rounds</th><th scope=\"col\">Monster DPR</th><th scope=\"col\">Band</th><th scope=\"col\">Flags</th></tr></thead>\n        <tbody>\n",
        s.fights_per_level, s.max_rounds
    ));
    let effective_level: Option<u8> = s.effective_cr.parse().ok().or((s.effective_cr == "around 1 or trivial").then_some(1));
    for c in &s.levels {
        let mut flags = c.flags.clone();
        if Some(c.level) == effective_level {
            flags.push("Effective CR".into());
        }
        let flags = if flags.is_empty() { "—".to_string() } else { esc(&flags.join(", ")) };
        h.push_str(&format!(
            "          <tr><th scope=\"row\">{}</th><td>{} / {}</td><td>{} / {}</td><td>{:.0}%</td><td>{} ({})<br>P10–P90: {}–{}</td><td>{} ({})<br>P10–P90: {}–{}</td><td>{}</td><td>{flags}</td></tr>\n",
            c.level, c.wins, c.fights, c.deaths, c.fights, c.win_rate * 100.0,
            num(c.rounds.median), num(c.rounds.mean), num(c.rounds.p10), num(c.rounds.p90),
            num(c.monster_dpr.median), num(c.monster_dpr.mean), num(c.monster_dpr.p10), num(c.monster_dpr.p90),
            c.band.word()
        ));
    }
    h.push_str("        </tbody>\n      </table>\n    </div>\n  </section>\n\n");
}

fn cr_reference(h: &mut String, s: &Summary) {
    h.push_str("  <section aria-labelledby=\"cr\">\n    <h2 id=\"cr\">CR comparison and reference facts</h2>\n    <div class=\"two\">\n      <div>\n        <h3 id=\"cr-project\">Project-derived reading</h3>\n        <dl>\n");
    h.push_str("          <dt>Difficulty bands</dt><dd>Low: at least 95% party wins and deaths in under 2% of fights. Moderate: at least 75% wins and deaths in under 15%. High: anything riskier. These are Homebrew Bench calibration thresholds.</dd>\n");
    h.push_str("          <dt>Effective CR</dt><dd>Lowest whole party level reading Low. A monster already Low at level 1 reads around 1 or trivial; one never Low by level 20 reads over 20. New dice can move this by a level.</dd>\n");
    match &s.comparison {
        None => h.push_str("          <dt>Baseline</dt><dd>No baseline curve was supplied, so this report compares against party level only. Rounds and DPR flag anomalies; they do not grade CR.</dd>\n"),
        Some(c) => {
            let note = c.band_edge_note.as_ref().map_or(String::new(), |n| format!(" {}", esc(n)));
            h.push_str(&format!("          <dt>Claimed-CR verdict</dt><dd>{}{note}</dd>\n", esc(&c.verdict)));
            if c.anomalies.is_empty() {
                h.push_str("          <dt>Rounds and damage per round</dt><dd>No level falls outside the fixture spread. These never grade CR.</dd>\n");
            } else {
                let items: Vec<String> = c.anomalies.iter().map(|a| format!("<li>{}</li>", esc(a))).collect();
                h.push_str(&format!("          <dt>Rounds and damage per round</dt><dd>Outside the fixture spread, which flags an anomaly and never grades CR:<ul>{}</ul></dd>\n", items.join("")));
            }
            if !c.thin_cells.is_empty() {
                h.push_str(&format!("          <dt>Thin data</dt><dd>{}</dd>\n", esc(&c.thin_cells.join("; "))));
            }
            h.push_str(&format!("          <dt>Basis</dt><dd>{}</dd>\n", esc(c.basis.trim_start_matches("Basis: "))));
            if !c.stale.is_empty() {
                h.push_str(&format!("          <dt>Stale baseline</dt><dd class=\"warn\">{}</dd>\n", esc(&c.stale.join("; "))));
            }
        }
    }
    h.push_str("        </dl>\n      </div>\n      <div>\n        <h3 id=\"cr-srd\">SRD reference facts</h3>\n        <dl>\n");
    match s.claimed_cr {
        Some(cr) => h.push_str(&format!(
            "          <dt>Claimed CR {}</dt><dd>{}. Monster proficiency bonus: +{}.</dd>\n",
            cr_word(cr),
            srd_xp(cr).map_or("No SRD XP entry".to_string(), |xp| format!("{} XP", thousands(xp))),
            proficiency(cr)
        )),
        None => h.push_str("          <dt>Claimed CR</dt><dd>The stat block states no challenge rating.</dd>\n"),
    }
    if let (Some(level), Some([low, moderate, high])) = (s.srd.level, s.srd.budget) {
        h.push_str(&format!(
            "          <dt>Encounter budget at level {level}</dt><dd>For four characters the SRD budget is {} XP Low, {} Moderate, {} High.{}</dd>\n",
            thousands(low), thousands(moderate), thousands(high), s.srd.within.as_ref().map_or(String::new(), |w| format!(" {}", esc(w)))
        ));
    }
    h.push_str("          <dt>SRD anchor</dt><dd>The SRD says a single monster generally presents a low-difficulty challenge for a party of four characters whose level equals its Challenge Rating. The XP budget above is a separate SRD measure, and the two need not agree.</dd>\n        </dl>\n      </div>\n    </div>\n  </section>\n\n");
}

fn findings(h: &mut String, s: &Summary) {
    h.push_str("  <section aria-labelledby=\"findings\">\n    <h2 id=\"findings\">Wording and coverage findings</h2>\n");
    if s.findings.is_empty() {
        h.push_str("    <p>Every ability is fully modeled.</p>\n");
    } else {
        h.push_str("    <ul>\n");
        for f in &s.findings {
            let label = match f.kind.as_str() {
                "skipped" => "Skipped mechanic",
                "agent_clause" => "Agent clause",
                "inert" => "Inert ability",
                "lighting" => "Lighting trait",
                "ignored" => "Left out by assumption",
                "assumed" => "Resolved by assumption",
                _ => "Resolved wording",
            };
            h.push_str(&format!("      <li><strong>{label}:</strong> {} — {}</li>\n", esc(&f.name), esc(&f.note)));
        }
        h.push_str("    </ul>\n");
    }
    if s.findings.iter().any(|f| f.kind == "skipped") {
        h.push_str("    <p class=\"warn\">The verdict remains available, but skipped mechanics qualify it.</p>\n");
    }
    h.push_str("  </section>\n\n");
}

fn standing_assumptions(h: &mut String, s: &Summary) {
    let name = esc(&s.monster_name);
    h.push_str("  <section aria-labelledby=\"assumptions\">\n    <h2 id=\"assumptions\">Standing assumptions</h2>\n    <table>\n      <caption>Inputs held constant for every fight</caption>\n      <thead><tr><th scope=\"col\">Input</th><th scope=\"col\">Value</th></tr></thead>\n      <tbody>\n");
    let rows = [
        ("Party", format!("{} party; no magic items", s.party)),
        ("Ruleset", "SRD 5.2.1".into()),
        ("Tactics", format!("{} v{}, fingerprint <code>{}</code>", s.policy.id, s.policy.version, s.policy.fingerprint)),
        ("Encounter", format!("One {name} against the party; both sides start near; abstract engagement and range bands; {}-round cap", s.max_rounds)),
        ("Randomness", format!("Master seed <code>{}</code>; {} derived fight seeds per level", s.master_seed, s.fights_per_level)),
        ("Lighting", format!("{} (set by <code>--lighting</code>)", lighting_row(s.lighting))),
    ];
    for (k, v) in rows {
        h.push_str(&format!("        <tr><th scope=\"row\">{k}</th><td>{}</td></tr>\n", if matches!(k, "Tactics" | "Randomness" | "Lighting") { v } else { esc(&v) }));
    }
    for spell in &s.homebrew_spells {
        let items: String = spell.intake_flags.iter().map(|f| format!("<li>Intake flag <code>{}</code>: {}</li>", esc(&f.path), esc(&f.note))).collect();
        let flags = if items.is_empty() { items } else { format!("<ul>{items}</ul>") };
        h.push_str(&format!(
            "        <tr><th scope=\"row\">Homebrew spell <code>{}</code></th><td>{}, level {}; entry fingerprint <code>{}</code>{flags}</td></tr>\n",
            esc(&spell.id), esc(&spell.name), spell.level, esc(&spell.fingerprint)
        ));
    }
    if s.standing_assumptions.is_empty() {
        h.push_str("        <tr><th scope=\"row\">Overrides</th><td>None.</td></tr>\n");
    }
    for a in &s.standing_assumptions {
        h.push_str(&format!("        <tr><th scope=\"row\"><code>{}</code></th><td>{} ({})</td></tr>\n", esc(&a.path), esc(&a.value.to_string()), esc(&a.reason)));
    }
    h.push_str("      </tbody>\n    </table>\n  </section>\n\n");
}

fn reproducibility(h: &mut String, s: &Summary) {
    h.push_str("  <section aria-labelledby=\"repro\">\n    <h2 id=\"repro\">Reproducibility and sampled logs</h2>\n    <p>Samples use the hybrid rule: one representative result, one high-variance result, and one casualty or edge result. Each row carries the fight index, its seed and the command that replays it.</p>\n    <table>\n      <caption>Sampled logs</caption>\n      <thead><tr><th scope=\"col\">Selection</th><th scope=\"col\">Level</th><th scope=\"col\">Fight index</th><th scope=\"col\">Seed</th><th scope=\"col\">Replay</th><th scope=\"col\">Log</th></tr></thead>\n      <tbody>\n");
    for sample in &s.samples {
        h.push_str(&format!(
            "        <tr><th scope=\"row\">{}</th><td>{}</td><td>{}</td><td>{}</td><td><code>{}</code></td><td><a href=\"{}\">Read log</a></td></tr>\n",
            sample.selection, sample.level, sample.index, sample.seed, esc(&sample.replay), esc(&sample.file)
        ));
    }
    h.push_str("      </tbody>\n    </table>\n  </section>\n\n");
}

fn method(h: &mut String, s: &Summary) {
    let name = esc(&s.monster_name);
    h.push_str(&format!(
        "  <section aria-labelledby=\"method\">\n    <h2 id=\"method\">Method and limitations</h2>\n    <p>Every fight is one {name} against the party at one level, played by the deterministic batch tactics policy for both sides with engine-rolled dice. A fight ends when one side is down or at the round cap. When the monster wins, downed PCs count as deaths. Policy v{} values an effect that raises AC, saving throws or attack rolls by the damage it prevents or adds over up to two rounds, no more than the fight is expected to last, weighted by the chance the caster keeps concentration, on the ally it helps most, Haste's extra action as one more attack less a lost turn when lethargy is likely, a push as the melee it denies, and a teleport as the Opportunity Attacks it avoids, spends a Disengage only to step out of melee without provoking, gives other unscored effects no value, reads Advantage, Disadvantage and automatic save failures from the same sources the engine rolls with, values a summon cast as the damage its summons deal per round over the buff horizon (soak and control unvalued) and the command Bonus Action as the damage it frees, takes Shield or Parry only when it turns a hit into a miss and an Opportunity Attack only when it is worth more than the reaction held back, and agent clauses on any stat block are left out. Engine {}.</p>\n  </section>\n\n",
        s.policy.version, esc(&s.engine_version)
    ));
}

fn footer(h: &mut String) {
    h.push_str("  <footer>\n    <p>This work includes material from the System Reference Document 5.2.1 (\"SRD 5.2.1\") by Wizards of the Coast LLC, available at <a href=\"https://www.dndbeyond.com/srd\">https://www.dndbeyond.com/srd</a>. The SRD 5.2.1 is licensed under the <a href=\"https://creativecommons.org/licenses/by/4.0/legalcode\">Creative Commons Attribution 4.0 International License</a>. The SRD-derived material is modified here by reformatting and restructuring into a report. The difficulty bands and results above are Homebrew Bench analysis, not SRD tables.</p>\n  </footer>\n</main>\n</body>\n</html>\n");
}
