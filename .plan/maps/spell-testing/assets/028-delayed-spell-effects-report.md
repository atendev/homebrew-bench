# Decision report: Delayed spell effects (028)

Grilling ticket, auto mode. The main thread wrote the questions and recommendations. A sonnet grilling subagent decided them over three rounds (25 questions) and accepted every recommendation. The council audited the resolution and the surfaced build ticket. No engine code.

## Gates

- Repo rules: none for the ticket loop, so the runner's gates applied (council audit).
- Jev audit: run by the parent; skipped here per brief.
- Commit gate: commit with no question, per the master's brief. CI: skipped per the master's brief.

## Decisions

| # | Question | Options | Choice | By |
|---|---|---|---|---|
| Q1 | Resolve delayed effects? | A gated by new `settings.delayed_effects`; B ungated; C leave as clauses | A: follows `round_durations`, so old saves refold as recorded | main rec, grilling accepted |
| Q2 | Clock for "end of its next turn" | A bearer-anchored `until_end_of_next_turn`; B source `rounds: 1`; C round clock | A: "its" is the target; `rounds: 1` can fire before the target acts | main rec, grilling accepted |
| Q3 | Allowed delay units | A `instant`, `until_end_of_next_turn`, `rounds: N`, others refused; B any | A: the other units have no fire moment in a fight | main rec, grilling accepted |
| Q4 | Trigger condition | A required `trigger` always/hit/failed_save plus `effect_index`; B nestable Effect variant; C unconditional | A: one gateable field, no homebrew default; B would move Ice Knife outside the gate | main rec, grilling accepted |
| Q5 | Concentration | A dropped when concentration ends first; B always fires; C refuse | A: matches modifiers; a unit test because SRD data does not exercise it | main rec, grilling accepted (added test) |
| Q6 | Dead or downed source | A fires, round-clock fallback, credited to source; B dropped | A: instantaneous spells; matches Round duration | main rec, grilling accepted |
| Q7 | Target at fire time | A dead/removed drops it, 0 HP takes damage; B dropped at 0 HP | A: RAW death-save failure | main rec, grilling accepted |
| Q8 | Countered cast, unmet trigger | A queue nothing | A | main rec, grilling accepted |
| Q9 | Stacking | A both fire; B most potent only | A: one-time damage, not a modifier | main rec, grilling accepted |
| Q10 | Upcast of delayed damage | A keep upcast clauses; B scaling `delayed_index` | B: Ice Knife's whole upcast is delayed; exactly one index per rule | main rec, grilling accepted |
| Q11 | Ice Knife save success | A fix to no damage now; B separate ticket | A: never ran before, so nothing moves; ticket 014's rule | main rec, grilling accepted |
| Q12 | Policy | A count delayed, weighted by trigger chance, v6; B keep v5 | A: otherwise lift stays biased | main rec, grilling accepted |
| Q13 | Live mode dice | A pending prompt under `pc_dice: ask`; B engine rolls | A: consistent with the setting | main rec, grilling accepted |
| Q14 | Baseline and curve | A regenerate curve, panel and spell baseline; B mark stale | A: precedent from 019/020 | main rec, grilling accepted |
| Q15 | Ticket split | A one build ticket including docs; B split docs | A: thin vertical slice, as 020 | main rec, grilling accepted |
| R2Q1 | Old refold drift from dropped upcast clauses | A accept and test; B per-setting branch | A: text-only drift | main rec, grilling accepted |
| R2Q2 | Ice Knife anchor | A existing `origin: target_creature`, tested | A | main rec, grilling accepted |
| R2Q3 | Policy and scaling | A scaling by whichever index a rule names | A: grilling withdrew its own framing | main rec, grilling accepted |
| R2Q4 | Homebrew `delayed` with no trigger | A refuse with named error; B default `always` | A: homebrew gets no default | main rec, grilling accepted |
| R2Q5 | Clauses now modeled | A drop Ice Knife's and Vitriolic Sphere's, keep Acid Arrow's miss clause; B keep all | A: avoids a double resolution | main rec, grilling accepted |
| R2Q6 | Cast card and intake | A print trigger and clock; intake flags an inferred trigger | A | main rec, grilling accepted |
| R2Q7 | End of fight, credit, concentration | A discard the queue, credit the source, bearer makes a concentration save | A | main rec, grilling accepted |
| R2Q8 | Order at end of turn | A queue order before repeat saves; B after; C bearer chooses | A: deterministic; bearer choice declined as a fidelity point | main rec, grilling accepted |
| R3Q1 | Old live save loses clause text | A accept and document in `live-mode.md`, test Acid Arrow and Vitriolic Sphere refolds; B per-setting data | A: SRD casts log no agent clauses, so only `upcast_clause` lines drift | main rec, grilling accepted |
| R3Q2 | Dead-source `rounds` path | A test homebrew `rounds: 2` with a dead source | A | grilling raised, main rec |

## Facts checked by the main thread

- Nothing reads `delayed` except `rolls_against_target` (bench-core/src/spell.rs:136), so Ice Knife's explosion never runs either.
- Vitriolic Sphere is on standard casters 7 to 20. Acid Arrow is cast by the black and silver dragon fixtures. Ice Knife is in neither.
- `cast_value` (bench-core/src/tactics.rs:1745) reads bound effects only.
- Live mode logs agent clauses only for homebrew casts. SRD upcasts log `upcast_clause` (engine.rs:4514 test).

## Audit

Council in auto mode, full: claude (haiku), gemini (gemini-4-neon), gpt (Copilot default). Four rounds. The handoff kept the round 1 and 2 problems but not those rounds' verdicts.

| Round | claude | gemini | gpt | Outcome |
| --- | --- | --- | --- | --- |
| 1 | not recorded | not recorded | not recorded | claude: scaling ambiguity, fixed. gemini: policy hook, Ice Knife area, dead-source slot and serde, all fixed. |
| 2 | not recorded | not recorded | not recorded | claude: SRD agent-clause premise, rebutted (engine.rs:7413); dropped in round 3. |
| 3 | APPROVE 8 | APPROVE 8 | APPROVE 9 | Four fixes after approval: policy gated on the setting (claude, gemini); delayed area scored over the creatures it reaches (gemini, minor); an untriggered embedded entry refused at load when the setting is on (claude, minor); dead-bearer drop for timed delays only, `instant` resolves first (claude, minor). |
| 4 | APPROVE 8 | APPROVE 9 | APPROVE 9 | Confirming round on the four fixes. Gate opened. |

Verdict: APPROVE, round 4.

Declined minor problems:

- claude r4: 030 says an untriggered embedded entry is "refused at load" but not that load runs the entry check on embedded entries. Declined: "refused at load" fixes the outcome and the place, and the build ticket's implementer picks the mechanism. A wording change now would make the other two approvals stale.
