# 091 Build summoned combatants: decision report

Task ticket, auto mode, built over four threads (three handoffs). Source decision: ticket 081. Council: two-seat auto mode (claude haiku, gemini-4-neon); gpt skipped because Copilot credits were 18, at or under the 20 floor. Verdict: APPROVE at round 3 (claude 8, gemini 9, gpt skipped). Round 1: claude DISAPPROVE 5, gemini no reply. Round 2: claude DISAPPROVE 6, gemini DISAPPROVE 7.

## Build decisions

| # | Question | Options | Choice | Made by |
|---|---|---|---|---|
| 1 | Where the summon rules live | inside engine.rs; new `summon` module | New `bench-core/src/summon.rs` holds the template, formulas, cap and load checks; engine.rs resolves the effect | implementer |
| 2 | Formula syntax | free arithmetic; `{calc}` over named cast numbers | `{calc}` over cast level, spell attack bonus, save DC, spellcasting modifier, PB; division rounds down; any other reference or non-integer is a load error (081) | 081, implementer |
| 3 | Cap check | at cast time only; at load at the largest inputs plus a clamp at cast | Both. The loader evaluates the count at level 9, modifier 10, PB 9 and refuses over 10; the engine still clamps at cast | 081, implementer |
| 4 | New end state | reuse Dead; new `Vanished` | `Vanished`, terminal, at 0 HP; conditions and engagements cleared; every end-state match handles it | 081, implementer |
| 5 | When a summon vanishes | 0 HP only; 0 HP plus spell end plus summoner gone | 0 HP, concentration loss of its spell, summoner dead, down by death saves, or removed live. Round 1 found the death-save and nested paths missing; fixed | 081, council seat (claude r1) |
| 6 | Which summons a concentration loss ends | all of the summoner's; those of that spell | Those carrying that spell id. `Summon.spell_id` is stamped at cast through every nesting `check_summons` reads | implementer, council seat (claude r1) |
| 7 | `command` | free for all; per entry | `free` always commanded; `bonus_action` needs the summoner's built-in `command` Bonus Action, which lasts one summon turn; an uncommanded summon may only `dodge` | 081, implementer |
| 8 | Dodge | give it a condition; logged no-op that spends the action | No-op that spends the action, recorded in the ADR as a later-ticket option | implementer |
| 9 | Win check and casualties | count summons; ignore | A side with only summons left loses; summons are never casualties; role-keyed warnings skip summons | 081, implementer |
| 10 | RNG | separate stream; encounter stream | Encounter stream. Placing a summon draws nothing. Test `a_fight_with_no_summon_draws_as_it_did_before_summons` pins the no-summon draw, captured at base 8bfe789 | 081, implementer |
| 11 | Live control | one rule; per side | User drives party summons (user dice under `--pc-dice ask`), agent drives monster summons; digest shows `summoner`, `summon_spell`, `summon_command`, `commanded` | 081, implementer |
| 12 | Per-cast credit | per summon; to the cast | Credited to the spell that made it; party-side tally, as the diagnostic already is (monster casts are not tallied) | 081, implementer |
| 13 | Version bump | bump engine; none | None. No shipped entry uses `summon`, so baselines do not move; precedent ticket 085 | implementer |
| 14 | ADR number | 0025; next free | 0026, because 084 took 0025 | implementer |

## Decisions from the audit

| # | Raised by | Problem | Outcome |
|---|---|---|---|
| 1 | claude r1 (blocking) | Batch never plays `command` | Rebutted: ticket 092 "Batch policy for summons" owns it (081 build order item 2) |
| 2 | claude r1 (blocking) | `tag_summon` only entered Area | Fixed in 354b15d: mirrors `check_summons`, test added |
| 3 | claude r1 (minor) | Non-concentration spell duration not tracked | Declined: recorded in ADR 0026 "Spell end" as a known limit |
| 4 | claude r1 (minor) | Death-save death skipped `vanish_summons` | Fixed, test added |
| 5 | claude r1 (minor) | Misplaced `heal_amount` doc comment | Fixed |
| 6 | claude r1 (minor) | Dead `let _ = Inputs::LOW` | Fixed |
| 7 | claude r2 (blocking) | Loader skipped summons inside `delayed` effects | Fixed: the loader refuses a summon in a delayed effect; ADR 0026 "Where a summon may sit"; test added |
| 8 | claude r2 (blocking) | Delayed summons get an empty spell id, so no concentration vanish and no cast credit | Fixed by the same refusal, since such a summon can no longer load |
| 9 | claude r2 (minor) | Uncommanded summon dodges in batch only because `choose` returns None | Rebutted: Dodge is a logged no-op that spends the action, so no plan and Dodge are the same effect; command planning is ticket 092 |
| 10 | claude r2 (minor) | Built-in `command` shadowed any actor's own action named `command` | Fixed: with no summons to command, the stat block's own action resolves; test added |
| 11 | claude r2 (minor) | Monster-side summons get no per-cast credit | Rebutted: the per-cast tally is party-side by design; monster casts are never tallied |
| 12 | claude r2 (minor) | No test evidence in the diff | Rebutted: 928 pass before the round 2 fixes; bench-core lib 858 pass after |
| 13 | gemini r2 (blocking) | `summon_action` blocked every summon from reactions on another combatant's turn | Fixed: a reaction of the summon's own stat block skips the active-turn guard and the uncommanded refusal; test added |
| 14 | gemini r2 (blocking) | Disengage and Escape bypassed the uncommanded rule in live and batch | Fixed: `refuse_uncommanded` in `disengage` and `escape`, and `choose_escape` returns None for an uncommanded summon; test added |
| 15 | gemini r2 (minor) | Delayed summons unchecked | Fixed, see 7 |
| 16 | gemini r2 (minor) | A template with 0 or fewer hit points would be created Dead | Fixed: `Summon::check` refuses it at the lowest and highest inputs, and the cast refuses it; test added |
| 17 | gemini r2 (minor) | CHANGELOG claimed abilities may carry a summon | Fixed: now says spell entry |
| 18 | claude r3 (minor) | ADR command bullet and reaction bullet disagree | Fixed: the command bullet now says reactions are excepted |
| 19 | claude r3 (minor) | Two new tests only assert the absence of one error | Declined: each pins the guard it covers; reaction and own-action resolution have no effects to check |
| 20 | claude r3 (minor) | CHANGELOG omits the new refusals | Declined: the ADR holds the rules; the entry stays a summary, and no shipped entry uses summon, so the engine version stays 0.1.78 |
| 21 | gemini r3 | none | Approved at 9 |

## Evidence

- Workspace tests after the last fix: 933 pass (`nice -n 19 cargo test`): 40 + 10 + 5 + 858 + 10 + 10, none failed.
- bench-core lib: 858 pass after the round 2 fixes, including 33 summon tests and the no-summon RNG pin.
- Docs: ADR 0026, CONTEXT.md terms (Summon, Summoned combatant, Vanished, Commanded), CHANGELOG entry.
- No baseline regen. No CI run started.

## Known limits left for later tickets

- Batch never takes the `command` Bonus Action, so a `bonus_action` summon in batch only dodges until ticket 092 lands.
- A non-concentration spell's own duration is not tracked.
