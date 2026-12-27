# Decision report: Casts before an encounter (ticket 024)

Mode: auto. The main thread wrote each question with options and a recommendation. One grilling subagent (sonnet) decided them over four rounds, twenty questions. The council audited the resolution. Gate used: the runner's own steps, with the master's overrides (commit without asking, no CI, no PR). Skipped gates: the step 5 commit question (master override) and steps 6 and 7 (CI).

Facts gathered by the main thread before grilling: the seven SRD `long` spells (Foresight, Heroes' Feast, Prayer of Healing, Regenerate, Raise Dead, Resurrection, True Resurrection) and their entries in `data/spells/effects.json`; the baseline's not_measured reasons; the `long` refusal at `bench-core/src/spell_lift.rs:122-125`; `BUFF_HORIZON` at `bench-core/src/tactics.rs:32`.

## Decisions

| # | Question | Options | Choice | Made by |
| --- | --- | --- | --- | --- |
| Q1 | Does a pre-encounter cast exist? | (a) batch pre-casts `long`; (b) refusal stays | (a) | grilling subagent, accepted rec |
| Q2 | Which spells get a pre-cast? | (a) only `long`; (b) also action-time long-duration buffs | (a): (b) moves every baseline row | grilling subagent, accepted rec |
| Q3 | Live mode? | (a) keep refusal; (b) matching pre-cast at `bench start`, own ticket; (c) agent narrates | (b), refusal stays until it ships, ADR 0022 amended then | grilling subagent, accepted rec with an addition |
| Q4 | Declaration | (a) automatic for `long`; (b) `--pre-cast` flag | (a) | grilling subagent |
| Q5 | Scope in batch | (a) only the tested spell (lift runner and SRD baseline); (b) every `long` spell anyone carries | (a): the curve doesn't move | grilling subagent |
| Q6 | Targets | (a) caster's side only, policy's buff valuation, area covers party, enemy effects dropped; (b) ambush | (a); enemy-only entries fall to the Q9 check | grilling subagent |
| Q7 | What carries | (a) every non-instant effect, instant heal does nothing at full HP, homebrew clause as its assumption; (b) only modifiers and conditions | (a) | grilling subagent |
| Q8 | Clock | (a) durations start at round 1, source-anchored `rounds`, concentration from round 1; (b) subtract the cast time | (a) | grilling subagent |
| Q9 | Nothing carries | (a) static check, new not-measured reason; (b) run and report near-zero lift | (a): ADR 0020 forbids a zero row | grilling subagent |
| Q10 | Report reading | (a) place among same-level SRD spells with a "pre-cast" best-case label; (b) only among pre-cast SRD spells; (c) no placement | (a), with a warning against equal comparison | grilling subagent |
| Q11 | Baseline | (a) regenerate, only the seven long rows change, no gate; (b) settings gate | (a), plus a leak check | grilling subagent |
| Q12 | Ticket split | (a) three build tickets; (b) fold docs into builds | (a) | grilling subagent |
| Q13 | Upcast rows and diagnostics | (a) usual upcast rows, pre-cast at slot level, one cast per fight; (b) headline only | (a), static check per upcast level | grilling subagent |
| Q14 | Vocabulary | (a) "Pre-cast" term added by the batch build; (b) none | (a) | grilling subagent |
| Q15 | Slot cost | (a) test arm spends one slot, control keeps its slots | (a) | grilling subagent (branch it raised) |
| Q16 | Cast time and cost | (a) all `long` alike, no ritual case, materials ignored | (a) | grilling subagent (branch it raised) |
| Q17 | Fixtures | (a) before every panel fight | (a) | grilling subagent (branch it raised) |
| Q18 | Casters | (a) only the tested caster and spell | (a) | grilling subagent (branch it raised) |
| Q19 | Concentration | (a) held from round 1, label says so | (a) | grilling subagent (branch it raised) |
| Q20 | Deferred | (a) live ticket settles declaration and PC targeting; SRD-clause rows re-run later | (a) | grilling subagent |

## Audit

Council, auto mode (full: claude haiku, gemini-4-neon, Copilot gpt). APPROVE in round 3: claude 9, gemini 10, gpt 10.

| Round | Seat | Verdict | Problem | Outcome |
| --- | --- | --- | --- | --- |
| 1 | gpt | APPROVE 9 | none | - |
| 1 | claude | DISAPPROVE 6 | blocking: "horizon does not apply, the policy makes no cast decision" contradicts the target pick by the buff valuation | fixed by the main thread: the horizon does two jobs (cast-or-not, target ranking); a pre-cast drops the first and keeps the second (`tactics.rs:952`) |
| 1 | claude | DISAPPROVE 6 | blocking: no answer on how a full-length pre-cast reads against the 2-round horizon | fixed: lift never truncates to the horizon; an in-fight buff also runs its full duration; both rows share a scale and the label names the three differences |
| 1 | gemini | DISAPPROVE 7 | blocking: the static check counts enemy-aimed effects, so an enemy-only debuff would burn a slot and show false negative lift | fixed: only effects landing on the caster's side count |
| 1 | gemini | DISAPPROVE 7 | blocking: "nothing spent" conflicts with the source-anchored `rounds: N` rule | fixed: the caster's round-1 turn start is the first after it landed, so `rounds: N` ends at the caster's Nth turn start in the fight |
| 1 | gemini | DISAPPROVE 7 | minor: self-only spells not carved out of the ally ranking | fixed |
| 2 | claude | APPROVE 8 | minor: "lift never truncates to the horizon" is uncited | declined with evidence: `horizon`/`BUFF_HORIZON` appear only in `bench-core/src/tactics.rs`, so the lift runner never reads them |
| 2 | gemini | APPROVE 8 | minor: Docs bullet said the horizon "doesn't apply" to a pre-cast, contradicting Report | fixed |
| 2 | gemini | APPROVE 8 | minor: the not-measured reason gave only the full-health cause | fixed: it names both causes |
| 2 | gpt | APPROVE 9 | none | - |
| 3 | all | APPROVE 9 / 10 / 10 | none | confirming round on the two round-2 fixes |

Declined minor problems: 1 (the uncited horizon claim, declined with grep evidence).

## Surfaced tickets

1. **Batch pre-cast for long spells** (task, blocked by none). Lift runner pre-casts a `long` tested spell before initiative per the resolution; replaces the `long` reason at `spell_lift.rs:124` with the static "nothing carries" check; report "pre-cast" label; regenerates `data/baseline/spell-lift.json` with a check that only the seven SRD `long` rows change; adds the CONTEXT.md "Pre-cast" term; writes a new ADR and amends ADR 0020 and 0021. Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
2. **Live pre-cast at start** (task, blocked by Batch pre-cast for long spells). `bench start` pre-cast for both sides through the same engine path; settles the monster declaration format and PC target picking; lifts the `long` refusal; amends ADR 0022.
3. **Skill: pre-cast spells** (task, blocked by both above). `spell-batch.md` reads the pre-cast label; `spell-intake.md` and the live reference cover a `long` spell.
