# Decision report: Actions a spell grants while it lasts (090)

Run in auto mode as a child of wayfinder-master, over two threads (handoff 1 after council round 1). The main thread wrote the questions, options and recommendations. A grilling subagent (`sonnet`) decided them in two rounds and accepted every recommendation, adding amendments that are folded into the Resolution. A council audited the resolution. Skipped gates: the user interview (auto mode), the step 5 commit question (the master's brief says to commit every time), and CI (the repo has no CI workflow; the master runs CI on the merged batch).

## Facts gathered by the main thread

- ADR 0030 repeat grant: `repeat: true` on a concentration spell whose effects are only `attack` or `saving_throw`. The grant arms at `finish_turn`, gives a Bonus Action `repeat` at the cast level with no slot, and clears when concentration ends. `repeat_plan` and `repeat_gain` plan it. Used by Spiritual Weapon, Arcane Hand, Arcane Sword and Conjure Fey.
- ADR 0025 zones: a placed zone keeps the roster from the cast's area pick, and in batch no creature joins after the cast ("Placed zone roster"). Moments `appear`, `enter`, `start_turn`, `end_turn`, once per turn per creature. `move: "with_caster"` re-picks at the caster's turn start through `tactics::zone_repick` and `repick_zone`. 0025 reserves `move` for 090's Moonbeam.
- SRD 2024 texts: Call Lightning and Sunbeam repeat on a Magic action; Vampiric Touch repeats its attack on a Magic action; Moonbeam moves on a Magic action "on later turns"; Flaming Sphere moves on a Bonus Action and "stops moving for the turn" when it rams a creature, with no damage at creation.
- Sunbeam is in the set with its repeat as an agent clause. Moonbeam comes in 088 with its move as an agent clause. 128 (Build Vampiric Touch lifesteal) is open.

## Decisions

| # | Question | Options | Choice | Made by |
| --- | --- | --- | --- | --- |
| 1 | Scope | broad list; curated combat set | Action repeats: Call Lightning, Sunbeam, Vampiric Touch. Granted moves: Moonbeam, Flaming Sphere. Ten groups out with a stated reason each (Produce Flame and Flame Blade, Eyebite to fog; Heat Metal, Telekinesis stay agent clauses; others owned by 080, 081, 100, on-hit riders or out of scope) | Grilling subagent, accepting the recommendation |
| 2 | How a repeat names its action | `repeat: "bonus_action" \| "action"`; bool-or-string; sibling `repeat_with` | String enum. The four `repeat: true` entries and `engine/tests/repeat.rs` migrate; the loader refuses `true` with a message naming both values | Subagent accepted |
| 3 | May a repeat be an `area` | no; yes for attack/save areas | Yes, inner effect `attack` or `saving_throw`, never a zone or delayed effect. Fresh area pick each repeat; `self_` origin from the caster's position then; live names targets up to the size-class count | Subagent accepted, added the `self_` origin rule |
| 4 | How a zone move names its action | widen `move`; new `granted_move` key; repeat the zone effect | `move: "with_caster" \| "action" \| "bonus_action"`, placed zones only, refused on an aura. Runs the `with_caster` re-pick on the spent action | Subagent accepted |
| 5 | Flaming Sphere's ram | `enter`; new `moved_into` moment | `moved_into`: fires on at most one creature per move, the first the re-pick adds; never on a walk-in or a `zone enter` command. Flaming Sphere: `on: ["moved_into", "end_turn"]`, no `appear` | Subagent accepted, added the cap of one |
| 6 | Lifetime | any spell; concentration only | Concentration only, loader refuses both keys otherwise. A move grant also ends with its zone. At most one grant per caster | Subagent accepted |
| 7 | Arming | cast turn; next turn; per-spell `from` knob | Every grant arms at `finish_turn`. Flaming Sphere's cast-turn ram is a recorded understatement | Subagent accepted |
| 8 | Planning an action repeat | gross gain; netted gain | Action plan competing with action plans. `repeat_gain` nets out the best slot-free action plan that keeps concentration, floored at 0, times `repeat_rounds`. Bonus Action repeats keep 0030's gross gain | Subagent accepted, added the single shared baseline |
| 9 | Planning a granted move | no plan; scored move plan | `zone_repick`; worth 0 if the roster is unchanged; else fired value on added members plus the per-round roster delta times `repeat_rounds`. Competes only within its action kind. No move gain at cast | Subagent accepted |
| 10 | Live mode | reuse `zone enter`; new command | `repeat` spends its named action; new `bench zone move <cast> <creatures...>`, first named creature takes `moved_into` | Subagent accepted |
| 11 | Records | new ADR; amend 0030 and 0025 | Amend 0030 and 0025 and CONTEXT Repeat grant and Movable zone in the builds. New ADR only if a build finds an amendment too large | Subagent accepted |
| 12 | Move distance (council round 1) | model distance; known limit | Known limit: no grid (082, ADR 0003), so a move re-picks from the whole fight. Homebrew distance gets an intake flag | Main thread, fixing the claude seat's blocking problem |
| 13 | Evidence for "roster only shrinks" (council round 1) | drop; cite | Cite ADR 0025 "Placed zone roster" | Main thread, fixing the claude seat's minor problem |
| 14 | Can a move ram a creature already on the roster (council round 2) | added members only; kept member when none is added | `moved_into` rams the first added member, else the first kept member (the sphere rolls off and back). An unchanged roster keeps the ram's value in the move plan. Moonbeam's slide-off-and-back on a kept member stays a known limit | Main thread, fixing the gemini seat's blocking problem |
| 15 | Live `zone move` and kept members (council round 2) | added only; first named creature | First named creature takes `moved_into`, kept or added, matching batch | Main thread, fixing the gemini seat's blocking problem |
| 16 | More than one granted move per spell (council round 2) | allow; refuse | Loader refuses `repeat` plus a granted move, and zones of one spell with different `move` values; one action moves every movable zone of the spell (amended in round 4, decision 19) | Main thread, fixing the gemini seat's minor problem |
| 17 | `moved_into` with no move (council round 2) | accept; refuse | Loader refuses it on a zone with no `move` key and on an aura | Main thread, fixing the gemini seat's minor problem |
| 18 | Can the ram hit an ally (council round 3) | pick order; opponents only | Opponents only: the first added opponent, else the first kept opponent; never an ally | Main thread, fixing the gemini seat's minor problem |
| 19 | Do a spell's movable zones move as one roster (council round 4) | shared roster; each re-picked on its own | Each zone is re-picked on its own on the one spent action, as ADR 0025's `with_caster` already does, and each fires its own `moved_into` | Main thread, fixing the claude seat's minor problem |

## Builds surfaced

1. Build action and area repeats (no open blockers; 128 re-blocked on it).
2. Build granted zone moves (blocked by 088 for Moonbeam only).
3. Skill: spell-granted actions at intake (blocked by 1 and 2).

## Fog

Produce Flame and Flame Blade (cast readies an attack usable on the cast turn). Eyebite's choose-one condition and its no-retarget-after-save rule.

## Audit

- Round 1 (two-seat auto: claude and gemini; gpt skipped, Copilot credits 18 <= 20). Claude DISAPPROVE 7 with one blocking and one minor problem, both fixed (decisions 12 and 13). Gemini gave no verdict: it stalled on a shell approval, and its retry was cancelled at the handoff.
- Round 2 (two-seat auto, same skip reason). Claude APPROVE 9, no problems. Gemini, now briefed for file-read tools only, DISAPPROVE 6 with two blocking and two minor problems, all fixed (decisions 14 to 17).
- Round 3 (gemini only, the dissenter). Gemini APPROVE 8 with one minor problem, fixed (decision 18).
- Round 4 (confirming, both seats). Gemini APPROVE 9, no problems. Claude APPROVE 8 with one minor problem, fixed (decision 19).
- Round 5 (confirming, both seats). Gemini APPROVE 9, no problems. Claude APPROVE 8 with one minor problem, declined.
- Verdict: `COUNCIL APPROVE | round 5 | auto (two-seat) | claude 8 | gemini 9 | gpt skipped` (gpt skipped all rounds: Copilot credits 18 <= 20).

Declined minor problems:
- Claude seat, round 5: "each zone's re-pick fires its own `moved_into`" could overstate a ram on the same creature by two zones of one spell in one turn. Declined: the Resolution already puts `moved_into` under the once-per-turn record, which skips the second firing, and only a homebrew spell with two movable zones could reach the case.
