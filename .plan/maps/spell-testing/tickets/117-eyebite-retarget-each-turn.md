---
id: 117
title: Eyebite retarget each turn
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: true
---

## Question

Is a retarget each turn with a choice of effects, as Eyebite works, worth adding to the closed effect vocabulary, and how would the effect express it?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [078 Build save-or-suck condition spells](078-build-save-or-suck-condition-spells.md) (report: ../assets/078-build-save-or-suck-condition-spells-report.md, Surfaced). The piece is missing from the vocabulary; Eyebite was left out of the six modelled spells and a test pins its absence.

## Resolution

**Yes.** Eyebite is modelled in full. The retarget each turn is ticket 090's action repeat (`repeat: "action"`, built by [143](143-build-action-and-area-repeats.md)). Two pieces are new: `choose_one`, an **effect choice**, and the **saver bar**, which gives the dormant `immunity_after_success` key a meaning. Resolved in auto mode: a grilling subagent answered two rounds. Decision report: [../assets/117-eyebite-retarget-each-turn-report.md](../assets/117-eyebite-retarget-each-turn-report.md).

Why add it: Eyebite needs it, Bestow Curse ([120](120-bestow-curse-choice-of-curses.md)) asks for the same shape, and "choose one of the following" is common in homebrew. An Asleep-only entry plays badly against a lone monster, where the party's next hit wakes it.

**Shape.** The entry sets `concentration: true` and `repeat: "action"`, and holds one save:

```json
{"saving_throw": {
  "ability": "wis", "dc": 0, "immunity_after_success": true, "damage": [],
  "on_failure": [{"choose_one": {"options": [
    {"id": "asleep",   "effects": [{"condition": {"condition": "unconscious", "duration": {"concentration": null}, "ends_on_damage": true}}]},
    {"id": "panicked", "effects": [{"condition": {"condition": "frightened",  "duration": {"concentration": null}}}]},
    {"id": "sickened", "effects": [{"condition": {"condition": "poisoned",    "duration": {"concentration": null}}}]}
  ]}}]
}}
```

(The sketch leaves out the save's other required fields and each condition's `source_ability`.)

**Effect choice (`choose_one`).**

- The user picks one option per use, before any roll. The engine splices that option's `effects` in place of the `choose_one`; everything after that sees an ordinary ability. Every target of the use gets the same option, an area's targets included. Each repeat is a new use and picks again.
- An ability is valid when every expanded variant is valid under the existing rules. So a bare `until_save` in an option takes its DC as if it were written there, and `ends_on_damage` needs nothing new.
- Refused at load: fewer than two options, a repeated or empty id, an option with no effects, a `choose_one` inside a `choose_one`, one inside a zone, `delayed`, `on_end` or a Hit Point band, and more than one reachable from one use of an ability. A Multiattack that reaches two choices, or the same one twice, is refused for that last reason.
- An ability **reaches** a choice that sits in its own effects or behind a `use_action` or a `cast`. The rules below and the one-per-use limit above both count by reach, so a Multiattack or a legendary action that casts Blindness/Deafness counts.
- The loader refuses a choice wherever a live use has no way to name one: reached from a reaction or a legendary action, reached from the `on_hit` of a stat block attack (an Opportunity Attack can make that attack), or in a spell whose `casting_time` is `reaction`. The checks behind a `cast` need the spell book, so they follow the cast-level check (`bench-core/src/stat_block.rs:353`): every stat block load tests its casts against the SRD book, and `check_block_casts` repeats the test with homebrew spells in `bench` schema validation and at live start. A batch start does not call `check_block_casts` today; the build adds the call for these rules. No stat block under `data/` casts Blindness/Deafness, so moving it refuses nothing we ship.
- A pre-cast of a spell with a choice is refused in batch and in live mode alike, in the `ready` step both share (`bench-core/src/pre_cast.rs`). A pre-cast declaration names no option, and a `long` spell with a choice waits until something needs it.
- A `scaling` row's `effect_index` counts the written list, before expansion, and may not point at a `choose_one`.
- Stat block actions may use it as spells do. No fixture is migrated.

**How batch chooses.** The planner plans each variant as an ordinary ability and takes the best score. On a tie the option listed first wins, so SRD order stays (Asleep, Panicked, Sickened). The plan carries the option id and the event logs it. In a choice variant only, a condition with `ends_on_damage` is worth 0 unless the caster's side has another opponent, besides the target, that can act. Without that, batch would put a lone boss to sleep and the party would wake it with its next hit. This is a stopgap: the same condition then has two values, and only the cost of moving Sleep's and Hideous Laughter's rows justifies it. It goes in one helper that the surfaced ticket can widen.

**Saver bar (`immunity_after_success: true`).**

- Allowed on a save in a repeating spell. A creature that succeeds on the cast's save or on a repeat's save goes on a list on the caster's `RepeatGrant` and is not a legal target of a later repeat. A success from Legendary Resistance counts. A creature that fails but is immune to the condition is not barred.
- The list goes when the grant goes, and a new cast starts clean. The list defaults to empty when read, so old saves load.
- `true` anywhere else is refused, with a message that says to use an agent clause. Today the engine ignores it. Also refused, until something needs it, on a repeat that is an `area`. No file under `data/` has `true`; `false` still parses.
- A creature that failed may be targeted again, for example after it wakes. The text bars only creatures that succeeded.

**Planning a spell with the saver bar.**

- *Marginal value.* On a repeat, a condition is worth its factor minus the highest factor the target already carries from this casting, floored at 0. Sickened on a Panicked creature is worth 0, since both only give Disadvantage here and Disadvantage does not stack. Asleep on a Sickened one is worth 0.75.
- *Target.* Barred creatures, and creatures for which every variant is worth 0, are removed. The rest rank by their best variant's value, ties in the present threat order. This holds for the cast and the repeats, and for no other spell. With nobody left there is no repeat plan: the caster takes its ordinary turn and keeps concentrating.
- *Cast value.* The opponents other than the cast's own target are taken best first, the k-th on the k-th repeat: gain = sum of `value_k * keep^k * clamp(h - (k-1), 0, 1)`. Here `h` is the horizon `repeat_rounds` uses before the concentration discount, `keep` the chance per round of keeping concentration, and `value_k` that opponent's best variant value net of 090's slot-free baseline, floored at 0. With equal values and enough opponents this equals `repeat_gain`. Against one monster it is 0.
- *Dismissal.* `dismissal_cost` uses the same sum over the opponents still eligible, so a spent Eyebite that holds nobody costs nothing to drop. While it holds an opponent, the existing guard `breaks_own_concentration` (`bench-core/src/tactics/threat.rs:132`) gives every other concentration cast, a second Eyebite included, no plan at all.
- When everyone is barred and nobody is held, casting Eyebite again with a new slot is legal.

**Live mode.** `bench action` and the live `repeat` take `--choose <option-id>`. A missing or unknown id is refused with the list of options, and `--choose` on an ability with no choice is refused too. A repeat at a barred creature is refused with its name and the reason: it saved against this casting. The cast card prints the options. There is no pending prompt (ADR 0022). The choice sits on `StepRequest::Action` as well as on the command, because a held prompt or reaction window resumes from that stored request.

**Old saves.** Moving Blindness/Deafness onto `choose_one` leaves recorded casts with no choice. `fold` (`bench-core/src/live/history.rs`) fills a missing choice with the first option, Blinded, which is what the old entry applied. `apply` and the engine always refuse a missing one, so in history it can only mean an old save. No setting.

**Eyebite's agent clauses.** The target must be one the caster can see within 60 feet. Another creature can take an action to shake a sleeper awake. A Panicked creature must take the Dash action and move away on each of its turns, and the effect ends when it is at least 60 feet away where it can't see the caster. Fear's entry treats its forced Dash the same way. Rejected: Panicked with `while: [actions none]` for the whole spell, since its way out cannot be modelled without a grid.

**Known limits.**

- A summon cast skips `breaks_own_concentration` (`bench-core/src/tactics/plan.rs:22`), so it can drop held creatures without counting them. Hold Person has the same gap today.
- An upcast Blindness/Deafness cannot give different targets different options.
- Panicked at 0.25 is low: the creature really loses its action to the Dash until it breaks away. With Panicked and Sickened tied, batch picks Panicked unless the target is immune to Frightened.
- A lone sleeper is worth slightly more than 0, because the first hit on it has Advantage and is a critical hit from close by.
- The cast value counts Asleep on every remaining opponent, though the last one awake would score 0 for it. It also assumes no opponent dies first, and does not count putting a woken creature back to sleep.

**Records.** `CONTEXT.md` gains **Effect choice** and **Saver bar** now. The builds write the ADRs: an ADR 0005 bullet for `choose_one`, an ADR 0030 amendment for the saver bar and its planning. No new ADR.

**Tickets to add** (the master numbers them; this session leaves `map.md` alone).

1. **Build choose-one effects**: task, AFK, regen, no blocker. `choose_one` in the schema, loader and engine; planner variants with the `ends_on_damage` helper; `--choose` on `bench action`, the choice on `StepRequest::Action`, the `fold` fill and the cast card; Blindness/Deafness moved onto it (`blinded` first, `deafened` second) and its clause dropped; the ADR 0005 bullet; the intake text. Tests: a prompt in the middle of a cast with a choice, a Multiattack that reaches two choices, a reaction, a legendary action and an `on_hit` that each `cast` a spell with a choice, a reaction spell with a choice, a pre-cast in batch and in live mode, undo of an old save.
2. **Build Eyebite entry**: task, AFK, regen, blocked by 1 and by [143](143-build-action-and-area-repeats.md). The saver bar and its refusals, the marginal value, target ranking, cast value and dismissal, `--choose` on the live `repeat`, the entry, `eyebite` taken out of the absence test (`bench-core/src/spell/tests.rs:532`), the ADR 0030 amendment and the intake text.
3. **Value of conditions that end on damage or overlap**: grilling, blocked by 1. Should an `ends_on_damage` condition be discounted everywhere (Sleep, Hideous Laughter), and should Poisoned plus Frightened count once? It replaces 1's helper. It moves existing rows, so it needs a policy bump and a wide regen.
4. **Save immunity after a success on monster actions**: grilling. How do stat block actions express "a target that succeeds is immune for 24 hours", which this ticket refuses for now?
5. **Forced Dash of a frightened creature**: grilling. Can Fear and Eyebite's Panicked share a bounded form, such as one lost turn?

In both builds the regen covers only the rows `bench baseline status` names. If it names more than the edited and new spells, the build stops and asks. 120 stays open and unblocked: the shape is this one, and what is left to ask is whether each of the four curses can be expressed. Any build 120 creates is blocked by 1.

## Handoff

- **Branch:** `t3/eyebite-retarget-auto-mode`. The work is at 922e065 (`wip:`), this section in the commit after it.
- **Done:** grilling (two rounds, one opus subagent, tree empty), the Resolution above, the decision report, and the `CONTEXT.md` terms Effect choice and Saver bar. Docs only, so deslop has nothing to remove and no tests ran.
- **Audit:** no council round has been dispatched. Last round number: 0. `get_usage` at 2026-12-21T01:36Z gave two seats, claude and gemini. gpt was skipped (Copilot credits 17, needs more than 20).
- **Left, in order:**
  1. Council audit round 1 in auto mode, on `git diff origin/wayfinder/spell-testing-master...HEAD`.
  2. Fix or rebut, up to five rounds. Record the verdict and any declined problems in the report.
  3. On APPROVE: set `status: closed` and `claimed: false`, delete this section, run the `wf-time.py` close, commit, push, open a PR against `wayfinder/spell-testing-master` and link it. Leave `map.md` alone.
  4. Return DONE with the Decisions line and the five surfaced tickets from "Tickets to add".
- **Point the seats at:** row 15 of the report. The main thread decided it alone after the grilling: a choice is refused in reactions, legendary actions, a stat block attack's `on_hit`, and `--pre-cast`.
- **Read first:** this ticket, the report, and ticket 090's Resolution (action repeat and `repeat_gain`).
