# 104 Eldritch Blast multi-beam targeting: decision report

Auto mode. Main thread wrote the questions with recommendations; a `sonnet` grilling subagent answered in two rounds. Council: two seats (Claude `haiku`, Gemini `gemini-4-neon`); GPT seat skipped (Copilot credits 18 <= 20). Design ticket, no engine code.

| # | Question | Options | Choice | By |
|---|---|---|---|---|
| Q1 | Model Eldritch Blast? | exact per-beam / keep out / one attack with multiplied dice | exact per-beam | grilling subagent (accepted rec) |
| Q2 | How a cantrip expresses beam growth | reuse `per_slot` on level 0 / new `per_tier` key / entry `cantrip_growth` flag | `per_tier`, any Scaling kind, level 0 only; `per_slot` refused on level 0; any `per_tier` rule turns off the automatic multiplier | subagent; main thread corrected its claim that dice+beam growth is inexpressible |
| Q3 | How beams spread | status quo all at ids[0] / split: 1 or N ids, repeats allowed / fewer ids, leftovers at last id | split, 1 or N | subagent |
| Q4 | Scorching Ray and Magic Missile too? | both / Scorching Ray only / EB only | both | subagent; main thread rebutted a compat worry (states copy entries; override was only a clause) |
| Q5 | Batch spread | all at primary / greedy plan-time, overkill-aware / resolve-time redirect | greedy; ties primary then lowest id; zero-value to primary | subagent |
| Q6 | Key and term | `split: true` / `targets: each_effect` / `per_effect_targets` | `split: true`, "split cast" | subagent |
| Q7 | Block on "Build on-hit damage riders"? | block / whoever lands second | block | subagent |
| Q8 | Invocations | out of scope / model | out of scope | subagent |
| Q9 | ADR | one new ADR / none | one, amends 0023 | subagent |
| Q10 | Card beam count and refusal sentence | yes / no | yes | subagent (raised), main thread accepted |
| Q11 | Party caster switches to EB? | no / yes | no; EB gets own spell-lift rows | subagent (raised), main thread accepted |
| Q12 | Per-beam crits | — | already per attack effect (engine.rs:709) | main thread verified |
| Q13 | Entry `target_count` on a split entry | refuse / distinct-id cap | refuse | subagent |
| Q14 | Count check without caster | pass caster block everywhere / slot growth only | pass caster; no level counts step 0 | subagent |
| Q15 | When beam targets are chosen | declared up front / per-beam prompt | up front; wasted beam is a known bias | subagent |
| Q16 | Effects a split entry may hold | attack (tc 1) and damage mix / homogeneous | mix; one-effect entry allowed (subagent's "at least 2" dropped: EB tier 1 has one beam) | subagent, main thread |
| Q17 | Intake | `per_tier` and split written by intake / SRD only | intake writes them | subagent |
| Q18 | Greedy covers damage effects; riders on darts? | — | yes; darts never carry riders | subagent |
| Q19 | Build split | one ticket / two | one | subagent |
| Q20 | Tier level source | stat block level / class level | stat block level, as today | main thread |
| Q21 | Fingerprint/schema change for old states | new field / none | none: absent keys default, copied entries unchanged | main thread |

## Audit

Round 1: Claude DISAPPROVE 6 (blocking: the Magic Missile line read as keeping `target_count: 1`; minor: effect-level vs entry-level `target_count`; minor: blocking link by name only). Fixed the first two by naming the key's level. Third declined: tickets are referred to by name, and the rider build ticket is not filed yet; the master adds it.

Round 1 Gemini: APPROVE 8, two minor problems, both fixed: an `extra_targets` rule is refused on a split entry (split grows by `extra_effects` only); the batch formula now names per-attack rider expectation (hit chance × rider average against a creature carrying the caster's mark, crit-weighted, after resistance) in place of 125's per-round figure.

Round 2 Claude: APPROVE 9, no problems; dropped the name-only blocking-link point after the rebuttal.
Round 2 Gemini: APPROVE 9, no problems.

Verdict: COUNCIL APPROVE | round 2 auto (two-seat) | claude 9 | gemini 9 | gpt skipped (Copilot credits 18 <= 20). Minor problems declined: 0 (the name-only blocking link was rebutted and dropped).

## Surfaced

- Build split casts and cantrip tier scaling | task (build, regen) | blocked by Build on-hit damage riders (from 125)
