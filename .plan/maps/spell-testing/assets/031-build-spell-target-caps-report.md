# Build spell target caps: decision report

Council verdict: APPROVE at round 2. Seats: claude (haiku) 8, gemini 8, gpt 9.
Round 1 had gpt 9 and gemini 8 approve and claude 6 disapprove. No code changed after round 1, so those two approvals stand.
The round 2 claude seat approved without any tool call, so its approval rests on the rebuttals below, not on its own reading.

Tests at this state: `nice -n 19 cargo test --no-fail-fast`, 667 pass, 1 ignored, exit 0.

Gates: the runner's commit gate was replaced by the master's rule (commit, no question). CI was skipped; the master runs it on the merged batch. The Jev audit was run by the parent session.

## Design decisions

The design came from [Target caps on non-attack spells](021-target-caps-on-non-attack-spells-report.md). ADR 0023 records it. The build did not change any of it:

| Question | Options | Choice | Who |
| --- | --- | --- | --- |
| Where does the cap live? | per effect; on the entry | `target_count` on the spell entry | ticket 021 |
| Who enforces it? | live layer only; the engine | the engine, on every cast path | ticket 021 |
| Must every entry name a cap? | yes; no | no, an absent cap takes every id | ticket 021 |
| Upcast | new field; reuse `extra_targets` | `extra_targets` on an open effect raises the cap | ticket 021 |
| Magic Missile | split darts in the engine; cap 1 | cap 1 plus a `bench override` agent clause | ticket 021 |

## Build decisions

| Question | Options | Choice | Who |
| --- | --- | --- | --- |
| A multiattack whose later cast is over the cap | refuse at the cast step, after earlier swings; pre-check the whole action | pre-check, so nothing resolves and no slot is spent | implementer |
| Which baseline files to regenerate | spell baseline only; also curve and party blocks | all of them: tests require a current curve, and the party blocks copy the new Magic Missile clause | implementer |
| Did batch numbers move? | | no, only fingerprints moved in the regenerated baselines | implementer |
| Engine version | | bumped to 0.1.49 | implementer |

## Audit findings

| Finding | Seat | Outcome |
| --- | --- | --- |
| Baselines and Cargo.lock missing (blocking) | claude | rebutted: all are in `7da3e06`; only the round 1 diff file left them out. Dropped in round 2. |
| Prayer of Healing cap of 5 | claude | rebutted: SRD 2024 says "Up to five creatures" |
| Party blocks missing | claude | rebutted: they are in `7da3e06` |
| An inferred count is not flagged at intake | gemini | rebutted: `spell-intake.md` section 3 already flags an inferred target count |

## Declined minor problems (4)

1. claude: Magic Missile clause wording. "Give that target back the moved darts' damage" already says to undo it, and rewording moves fingerprints (about 35 minutes of regeneration).
2. claude: `fly` has no cap. It has no effects, so no `extra_targets` rule can scale a cap, and a cap of 1 would refuse a legal upcast.
3. claude: `act()` with no ids now hits the cap refusal. A capped cast needs at least 1 id; `a_cast_outside_its_target_cap_is_refused_and_spends_nothing` tests it.
4. gemini: cantrip target scaling. `engine::cast_level` never gives a cantrip a level above 0.

## Left open

- Batch still passes one id for every plan that is not an area. The ticket "Batch targets up to a spell's cap" (032) already covers it.
- `fly` stays uncapped, so an agent still enforces its one-creature limit by hand.
