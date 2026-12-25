# 188 Legendary Resistance and Magic Resistance: decision report

Auto mode. The main thread wrote the questions and recommendations. A sonnet grilling subagent decided them over two rounds. The user has not confirmed them. "Changed" marks where the subagent altered the recommendation.

| # | Question | Options | Choice |
| --- | --- | --- | --- |
| 1 | Legendary Resistance vocabulary | trait effect with `usage`; number on the block; reaction | Trait effect |
| 2 | Saves it covers | every failed save; only saves against effects | Every failed save, automatic failures included, not death saves |
| 3 | What a use does | full success | Full success; no random draw in the decision (changed: added) |
| 4 | Live choice | prompt; auto-spend; declared flag | Prompt, one window per creature in target order |
| 5 | Batch spend rule | always; removal, stop-acting, 0 HP or `L >= HP / (uses + 1)`; stop-acting only | The threshold rule |
| 6 | Repeat and concentration saves | see 18; never for concentration | As recommended, wording tightened (changed) |
| 7 | The attacker's planner | ignore; price as success; success plus credit | Success plus credit, on the failed share only (changed) |
| 8 | Magic Resistance vocabulary | own effect; widen `roll_modifier`; bare flag | Own effect, Rakshasa included |
| 9 | What counts as magic | spells and their zones, delays and repeats, plus a marked ability | As recommended; key renamed from `magical` to `magical_effect` (changed) |
| 10 | Automatic failure | beats Advantage; loses to Greater success | As recommended |
| 11 | Lair use | assume none; setting | Assume none |
| 12 | Versions and tickets | no bump, three tickets, one regen | Accepted, with a `verify` canary per engine ticket (changed: added) |
| 13 | Records | new ADR, bullet in 0005, glossary at build time | Accepted, plus a note in ADR 0018 |
| 14 | Credit formula | `success + p_fail x L / (uses + 1)` | Accepted, 0 when `L` is negative |
| 15 | "Drops to 0" | average damage after resistance | Accepted, an approximation |
| 16 | "Stops acting" | only what would land | Accepted |
| 17 | Counterspell | `L` is the held cast's `cast_value` | Accepted; the builder checks it is in the same units |
| 18 | Repeat saves | stop-acting group, or a count completing into one | Accepted |
| 19 | Order in one save | skip, Greater, automatic failure, roll, Legendary | Accepted |
| 20 | Origin on instances | optional boolean, absent is not magical | Accepted |
| 21 | Older live saves | no gate, replay test | Accepted |
| 22 | Prompt contents | listed in the Resolution | Accepted, plus queue position (changed: added); the council's round 2 turned that into the list of later holders |
| 23 | Loader checks | traits only, usage needed | Accepted, plus usage of at least 1 (changed: added) |
| 24 | Homebrew costs, Fey Ancestry | clause; out | Accepted |
| 25 | What baselines mean | shift on purpose, before and after recorded | Accepted, plus curve movement (changed: added) |
| 26 | Monster casters against a summon | nothing extra | Accepted |
| 27 | Is the threshold arbitrary | keep, measure, do not tune | Accepted; it is a heuristic |

## Evidence

- `data/fixtures`: 341 blocks, 34 with `legendary-resistance`, 35 with a Magic Resistance trait, 6 with both, all `unmodeled` and `skipped`. Uses are 3, 4 or 6 a day.
- SRD text (`data/srd/2024/5e-SRD-Monsters.json`): "If the X fails a saving throw, it can choose to succeed instead." Magic Resistance: "Advantage on saving throws against spells and other magical effects."
- Magical effect: "An effect is magical if it is created by a spell, a magic item, or a phenomenon that a rule labels as magical." Read from the official PDF, rules glossary, page 185 ([SRD_CC_v5.2.1.pdf](https://media.dndbeyond.com/compendium-images/srd/5.2/SRD_CC_v5.2.1.pdf)). That a concentration save is against damage, not the spell that dealt it, is our reading.
- Solar: 297 average Hit Points (`data/fixtures/solar.json:177`) and 4 uses (`:271`), so its threshold is 297 / 5 = 59.4.
- A word search of the fixtures for "magical" beside a save found only the Harpy's Luring Song, which is unmodeled.
- `data/baseline/spell-panel.json`: at party levels 9 to 17, 13 of 15 single slots have Legendary Resistance, and so do two group slots (mummy lord, vampire).
- Every save roll goes through `save_succeeds` (`bench-core/src/engine/resolve.rs:438`), `roll_repeat_save` (`engine/repeat_save.rs:90`) or `concentration_check` (`engine/concentration.rs`).
- `resolve_aura_save` (`engine/resolve.rs:7`) sets `by_spell` for a stat block aura, so `by_spell` does not mean "from a spell".
- The batch planner already has `stops_acting` and `removes` (`tactics/hold.rs:10`) and `cast_value` (`tactics/reaction.rs:398`).

## Audit

APPROVE in round 5 of 5. Two seats: claude (haiku) and gemini (`gemini-4-neon`). Auto mode skipped the gpt seat because Copilot had 17 credits left and needs more than 20.

| Round | claude | gemini | What changed after it |
| --- | --- | --- | --- |
| 1 | 7 | no verdict (the main thread cancelled it too early) | Magical effect defined from the SRD PDF, versions paragraph made firm, Solar figures cited |
| 2 | 8 | 8 | Prompt lists later holders |
| 3 | DISAPPROVE 7 | APPROVE 8 | Window moved inside `save_succeeds`; later targets described; the natural 20 marked as our ruling; three-valued origin |
| 4 | APPROVE 8 | APPROVE 8 | The same-dice claim now covers only dice before the window; call site cited; which origin each reader uses |
| 5 | APPROVE 8 | APPROVE 9 | nothing |

Declined, all minor and from the claude seat:

- Round 2: the "13 of 15" panel count has no line reference. It is a count over the whole panel file.
- Round 5: the origin a batch resolution passes is left implicit. Batch and live use the same engine resolution code, so the same origin is passed.
- Round 5: how an attack roll reads a stored boolean origin. A stored origin belongs to a repeat save, which makes no attack roll.

## Gates

- Wayfinder user interview: replaced by the grilling subagent (auto mode).
- Commit gate: committed without a question, as the master's brief says. CI skipped. No engine code changed, so there are no tests, no regen and nothing to deslop.
