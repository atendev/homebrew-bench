# Decision report: Declared homebrew upcasts

Ticket 025 is a grilling ticket, resolved in auto mode across two threads (a context handoff fell between audit rounds 1 and 2). The main thread gathered the facts from the code and the committed data, wrote the questions with a recommendation each, and a sonnet grilling subagent answered them for the user in two rounds. Round 2 corrected a wrong premise from round 1: `bench schema validate` runs only the shared cast-level check, not the live homebrew checks. No engine code was written.

## Facts gathered (main thread)

- `engine::check_homebrew_upcast` (`engine.rs:390`) is the only reader of `Cast.upcast` in non-test code. It runs on a PC's `--slot` (`with_slot`) and in the cast card when `--slot` is given. `cast_level` and `scaled_effects` read `slot_level` only, so a declared `slot_level` above a homebrew entry's level runs scaled whatever `upcast` says.
- `stat_block::check_cast_levels` walks every cast in an ability, nested ones included. It runs in `bench schema validate --spell` and, through `check_live_casts`, in `bench start` and `bench add`. `bench batch` starts each fight through `live::start`, so it runs there too.
- A scan of every JSON file under `data/` and the test fixtures: 726 casts at their own level with `upcast: false`, 60 with a null slot, 1 of a spell the effects file lacks (`fog-cloud`, null slot), 26 above their level all with `upcast: true`, 0 above their level with `upcast: false`. No committed JSON file is a homebrew entry (the scan lists files with `"source": "homebrew"` and finds none), and every cast has the `upcast` key. The scan is `assets/025-cast-scan.py`.
- `live-mode.md` step 2 says nothing about `upcast` for a monster's cast.

## Grilling decisions

| # | Question | Options | Choice and reason | Who |
|---|---|---|---|---|
| 1 | What happens at start to a stat block cast above a homebrew entry's level with `upcast: false`? | Refuse; run at the entry's level with a warning; run scaled with a warning; leave it | Refuse. It matches the `--slot` rule, start already refuses malformed homebrew casts, and a clamp or warning would give homebrew a default (ADR 0021) | grilling subagent, accepting the recommendation |
| 2 | Refuse even when the entry has no `scaling` and no `upcast_clause`? | Yes, one predicate shared with `--slot`; only when the level changes something | Yes. One predicate keeps start, `--slot` and the card in agreement | grilling subagent, accepting |
| 3 | Which commands run the check? | Start, add, batch and validate; start and add only | All four. Skipping batch or validate leaves the loophole | grilling subagent, accepting |
| 4 | The message | Name block, action and section; another wording | Keep "upcast false" and "set upcast true" close to the `--slot` refusal. Superseded in form by 9 | grilling subagent, accepting with a tweak |
| 5 | Do SRD spells follow the rule? | SRD keeps today's rule; same rule at start and `--slot`; warning only | SRD keeps today's rule. Ticket 007 kept SRD's `--slot` rule, every committed SRD cast above its level already says `upcast: true`, and a `tactics.rs` unit test relies on the current shape | grilling subagent, accepting |
| 6 | Skill change? | Same build ticket; separate ticket; none | `live-mode.md` step 2 gains the `upcast: true` line in the same build ticket | grilling subagent, accepting |
| 7 | How many build tickets? | One; engine and skill split | One, "Refuse declared homebrew upcasts". It is small | grilling subagent, accepting |
| 8 | Where does the rule live? | In `check_cast_levels`; in `check_live_casts` only | `check_cast_levels`. It is a cast-level rule, and it is the only placement that reaches validate as answer 3 asked | grilling subagent, accepting |
| 9 | The message, given 8 | The `check_cast_levels` family form, naming the action; thread block and section in | The family form: `<action>: a homebrew cast's slot level is above the spell's level with upcast false (<id> is level L, cast with a level N slot); set slot_level to L or null, or set upcast true on the cast` | grilling subagent, accepting |
| 10 | How is it recorded in docs? | Amend ADR 0022 with a sentence; a new ADR; also `CONTEXT.md` | Amend ADR 0022 only. The rule is easy to reverse and follows from ADR 0022, so it fails the ADR bar, and the Upcast term already exists | grilling subagent, accepting |

## Audit

Verdict: APPROVE in round 3, full council (claude, gemini, gpt), auto mode. The audit ran across two threads; a context handoff fell between rounds 1 and 2.

| Round | claude | gemini | gpt |
|---|---|---|---|
| 1 | 8 APPROVE, 3 minor | 6 DISAPPROVE, 2 blocking, 1 minor | 10 APPROVE |
| 2 | 8 APPROVE, 1 minor | 9 APPROVE | 8 APPROVE, 1 minor |
| 3 | 8 APPROVE, 1 minor | 8 APPROVE, 1 minor | 9 APPROVE |

Ledger:

1. gemini, blocking, round 1: the data scan used SRD levels only and lumped unknown spells with null slots. Fixed: `assets/025-cast-scan.py` rescans and splits 60 null slots from 1 unknown spell (`fog-cloud`, null slot).
2. gemini, blocking, round 1: the scan skipped casts without an `upcast` key and the inline Rust fixtures. Fixed: the scan counts casts without the key (none, since `effect::Cast.upcast` has no serde default). The Resolution now covers the inline homebrew test entries.
3. gemini, minor, round 1: where the rule sits relative to the cantrip refusal. Fixed: it runs after the cantrip and below-level refusals.
4. to 6. claude, minor, round 1: the baseline sentence, the cast card reasoning, the SRD evidence. Fixed: the baseline sentence now says the check only refuses and no committed input trips it. The resolution says why the cast card needs no check of its own. The SRD point cites `engine.rs:391`, where the predicate tests `is_homebrew()` first.
7. claude and gpt, minor, round 2: the scan never checked for a homebrew source, so it didn't back the claim that no committed JSON is a homebrew entry. Fixed: the scan lists files with `"source": "homebrew"` and finds none. The ticket and this report cite it.

Declined minor problems (round 3, one seat each):

- claude: "no homebrew level could be missed" holds only for the scanned files. Declined: the seat said the claim stands. The scan covers every JSON file under `data/`, the test fixtures and `.agents/`, and the Resolution handles the inline Rust entries separately.
- gemini: the homebrew-source check skips `data/spells/effects.json`. Declined: `grep '"source": *"homebrew"' data/spells/effects.json` finds 0 matches, and the seat called it harmless.

## Surfaced ticket

- Refuse declared homebrew upcasts | task, AFK | blocked by nothing. The scope is in the ticket's Resolution.

## Skipped gates

- Step 5's commit question to the user: skipped under the wayfinder-master brief, which commits every time.
- Steps 6 and 7 (CI): skipped under the brief. The branch is pushed and not merged.
