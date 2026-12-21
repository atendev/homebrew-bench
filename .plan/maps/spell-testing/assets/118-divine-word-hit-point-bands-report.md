# 118 Divine Word hit point bands: decision report

Auto mode. The main thread wrote two rounds of questions with recommendations. A grilling subagent (opus) decided them. The council audited the resolution. Gate: wayfinder-runner council audit (the repo's AGENTS.md defines no ticket loop). No engine code, no regen.

## Evidence

- SRD 5.2.1 PDF p. 125 has the 31-40 row (Blinded and Deafened, 10 minutes). `data/srd/2024/5e-SRD-Spells.json` drops it.
- Power Word Kill and Power Word Stun are in `data/spells/effects.json` with `effects: []`.
- Slaying Bow (Solar), Nightmare (Incubus) and Death Glare (Sea Hag) hold the threshold as an agent clause and always deal the "otherwise" damage.
- `resolve_save` runs `on_failure` (`bench-core/src/engine/resolve.rs:368`) before the save's own damage (`:381`).
- `area_pick` (`bench-core/src/tactics/area.rs:19`) counts allies engaged with a picked enemy as caught; an area has no key against it.
- `Deafened` exists (`bench-core/src/stat_block.rs:49`). A `rounds: 1` modifier ends when its source's next turn starts (`CONTEXT.md`, Round duration), which is Power Word Stun's "Speed 0" wording.
- No file under `data/` writes a number in `hp_gate`.

## Decisions

| # | Question | Options | Choice | Maker |
|---|---|---|---|---|
| 1 | Worth adding? | General; Divine Word only; no | General: six SRD spells and monster actions, two of them in the party's kit | main thread rec, subagent accepted |
| 2 | Shape | Real `hp_gate`; `hit_point_bands` wrapper; a key per effect | Wrapper with `bands` and `otherwise` | accepted |
| 3 | Reading rule | as written | Current Hit Points, read once when the element resolves; first fitting band only | accepted; subagent added the non-empty and `max` >= 1 rules and the skipped targets |
| 4 | Death | `dies` plus `drop_to_zero`; `dies` only; huge damage | `dies` only for now | subagent changed it: `drop_to_zero` has no user until Death Glare can require a Frightened target |
| 5 | `hp_gate` | Read; delete; refuse | Refuse when written, `null` parses | accepted |
| 6 | Placement | as written | Top level, `on_hit`, `on_failure`, area; not zones, `on_end`, `delayed` or a nested band | accepted; main thread added `delayed` to the refused list |
| 7 | A save with `damage` and bands | Allow, damage first; refuse | Refuse; write `on_failure: [damage, hit_point_bands]` | subagent rejected the rec: the engine lands `on_failure` first |
| 8 | Tree walkers | Several lists per effect | `child_list` and `children_mut` change together, with a same-nodes test | accepted |
| 9 | Massive-damage path leaves `hp` above 0? | Fix; leave | Leave: its callers run only at 0 or below | subagent withdrew its own round 1 point |
| 10 | Where `dies` may stand | Bands only; also `on_failure` | Also `on_failure`, because homebrew uses "fail or die" | subagent rejected the rec |
| 11 | Death Glare | Convert; defer | Defer to a grilling ticket | accepted |
| 12 | Repeat-save DC in a band | as written | Enclosing save's DC, or the caster's DC in a spell entry with no save around the bands (top level or under an area); written otherwise | accepted |
| 13 | Upcast scaling into a band | Support; refuse | Refuse | accepted |
| 14 | Planner | Value the current band; hold until weak | Current band, no holding | accepted |
| 15 | Policy version | Bump; no bump | No bump. The arm is reachable only through rows whose own fingerprints change; a bump forces the full rebuild | subagent rejected the rec |
| 16 | Divine Word | Model; leave out | Model, with `spares: chosen` on areas | accepted; subagent corrected the key's name and split Slow into its own sweep |
| 17 | Trip to the home plane | Clause; new effect | Clause, plus a grilling ticket | accepted |
| 18 | Death Ward | Clause; build | Clause, plus a grilling ticket | accepted |
| 19 | Bloodied and percentage thresholds | Refuse the block; clause | Agent clause with the reason | subagent changed it |
| 20 | Old saves | Setting; none | None; the double-apply cost is recorded | accepted |
| 21 | Build split | as written | Three builds plus the area sweep; Nightmare moved to the first build | subagent moved Nightmare |
| 22 | Records | New ADR; ADR 0005 bullet | Bullet in the first build, glossary term now | accepted |

Skipped gates: no user interview and no commit question (auto mode, wayfinder-master child). The Jev audit ran in the parent. CI is left to the master.

## Audit

- Seats: auto mode, two-seat. GPT skipped (Copilot credits 17 <= 20).
- Round 1: Claude APPROVE 8 with three minor problems, Gemini APPROVE 8 with two. One was shared: Build Divine Word lacked its regen mark. The others: the count of six ignored three magic items, and the repeat-save DC rule did not say what happens under an area or in `otherwise`. All fixed.
- Round 2, confirming the fixed hunks: Claude APPROVE 9, Gemini APPROVE 9, no problems.
- Verdict: COUNCIL APPROVE | round 2 | claude 9 | gemini 9 | gpt skipped.
- Declined minor problems: none.
