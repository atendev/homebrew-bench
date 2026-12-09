---
id: 065
title: Ignored assumption on a modeled ability does nothing
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

When a batch assumption marks a modeled ability as `ignored`, what should happen, given that today it does nothing?

## Notes

- Skills: `domain-modeling`, `grilling`.
- Found while measuring [Mage still reads easier than before counters](051-mage-still-reads-easier-than-before-counters.md): an `--assume ...=ignored` on the Counterspell reaction left the counters in place, so the A/B had to use fixture copies instead. See the decision report: [../assets/051-mage-still-reads-easier-than-before-counters-report.md](../assets/051-mage-still-reads-easier-than-before-counters-report.md).
- Open points: should `ignored` be refused for a modeled ability, or should it work, and what does the report show either way?

## Resolution

An ability assumption that resolves nothing is refused before any fight. `ignored` keeps its one meaning, "leave out what the engine can't play", and never switches a modeled ability off.

**What an assumption is.** A standing assumption on `abilities.<id>` lifts the batch refusal for an ability only an agent could resolve and labels it in the report. The engine never reads its value: it plays `effects` and nothing else, so `ignored` and an assumed outcome fight the same. Today nothing checks that the path has anything to resolve, so `abilities.counterspell=ignored` on a modeled Counterspell printed "Ignored by assumption" while the reaction kept firing.

**The rule.** One predicate, "has something to resolve": the ability's kind is `unmodeled`, or its `agent_clauses` is not empty. Every command that resolves assumptions checks it before any fight.

- `abilities.<id>` naming an ability of the tested monster with nothing to resolve (`modeled`, `inert`, or `partly_modeled` with no clauses) is refused for any value, `ignored` or an assumed outcome: "`abilities.<id>` names <monster>'s <ability name>, a `<kind>` ability with no agent clauses; an assumption only resolves what the engine can't play. To fight without it, edit a copy of the stat block." The check sits in batch's `prepare`, so `bench batch` and its fight replay both get it.
- `abilities.<id>` naming no ability of the tested monster is refused, matching the existing rule for spell clause paths: "`abilities.<id>` names no ability of <monster>".
- `bench batch --test-spell` refuses every `abilities.` path: "spell lift fights the fixed spell panel; `abilities.<id>` assumptions apply only to a monster batch". Spell lift has no tested monster, and today it forwards the user's assumptions into each panel member's batch spec (`LiftSpec::batch_spec`, `spell_lift.rs:358-359`, beside that member's own `ignoring_unresolved` set), where the path is a no-op; with the batch check above it would instead fail on the first member that lacks the id, or pass on a member that happens to have it. The refusal lives in one lift-level check that every public lift entry point calls before it builds any batch spec: `spell_lift::run` (today's spell-clause check at `spell_lift.rs:543-550` moves into the same check) and `spell_lift::replay_fight` (`spell_lift.rs:396-404`, which today skips both checks). The builder greps every caller of `batch_spec` to confirm no other path reaches it. `policy.` and spell clause paths still pass through as today.
- Still allowed: an assumption on an `unmodeled` ability or on any ability with clauses, with or without a `default_resolution` (the assumption replaces the default's label).

**The report.** On an ability whose effects the engine runs (kind `modeled` or `partly_modeled`) and that has agent clauses, `ignored` leaves out only the clauses. The finding kind stays `ignored` so the JSON is stable. `render_html` picks its label from `Finding.kind` alone (`batch.rs:1542-1553`) and sees only the `Summary`, so the label cannot split by ability kind; instead the `ignored` label becomes "Left out by assumption", true for both cases, and `findings()` (`batch.rs:449`), which has the ability, writes the note that says what was left out: "Modeled effects run; agent judgment left out: <clauses>" when the ability's effects run, and today's "Resolved by standing assumption: ignored." for an `unmodeled` ability. The builder uses the same test for "effects run" that the engine uses when it plays an ability. No `Summary` field changes. The new label also covers `ignored` spell clause findings (`spell_clause_findings`, `batch.rs:395`), where it stays true; `batch.rs:1548` is the only place the label is written.

**Why.** Assumptions are labels by design (`spell-batch.md`: "The engine never reads an assumption's value"). Making `ignored` switch a modeled ability off would give one value engine meaning, and give `ignored` two meanings (whole ability off on a modeled ability, clauses off on a partly modeled one). An edited copy of the stat block keeps the change in the input itself: the monster that fought is exactly what its file says, with no label that could disagree with the fight. The 051 A/B already worked that way ([051 evidence](../assets/051-counter-ab-evidence.md), lines 12 and 16). A batch report fingerprints homebrew spells and the policy but not the monster stat block, so neither route is marked by a fingerprint today. The CR curve (ADR 0011, `baseline::ignoring_unresolved`) passes `ignored` only for `unresolved()` ids, which all have something to resolve, so the refusal never hits it and no number moves.

**Rejected.** Making `ignored` drop a modeled ability for the run (above). Running as today with a warning (a batch warning goes unread and the report stays false). Refusing only `ignored` on `modeled` abilities (an assumed outcome on a modeled or inert ability is the same silent no-op). Leaving spell lift's `abilities.` paths to their own ticket (same no-op, one condition). A new ADR (this enforces the existing rule). Splitting engine and skill into two builds (the doc line and the code rule should land together).

**Build.** One build ticket, Build refusal of ability assumptions that resolve nothing, not blocked. Engine version bump; no policy bump and no baseline regeneration, since a refusal changes no fight. The builder first greps committed assumption files, fixtures and tests (`bench/tests/cli.rs`, `bench-core/src/batch.rs`, `spell_report.rs`, `spell_lift.rs`, `baseline.rs`) for `abilities.<id>` assumptions that would now be refused and fixes them in the same change.

**Acceptance.** Unit tests: `ignored` and an assumed outcome on a `modeled` ability are refused with the edit-a-copy message; an `inert` ability and a `partly_modeled` ability with no clauses are refused; an unknown id is refused naming the monster; an `unmodeled` ability with a `default_resolution` and a `partly_modeled` ability with clauses are accepted; `--test-spell` refuses an `abilities.` path before any job runs, and the lift fight replay refuses it too; a `partly_modeled` ability with clauses and `ignored` reports the new note and the "Left out by assumption" label, with kind `ignored`, and an `unmodeled` ability with `ignored` keeps its note; `baseline::ignoring_unresolved` on every committed fixture still passes the new check. A CLI test runs the 051 case: `--assume abilities.protective-magic-counterspell=ignored` on `data/fixtures/mage.json` (a `modeled` reaction) is refused before any fight.

**Records.** `batch-mode.md`'s Assumptions step gains one line: an assumption resolves only what the engine can't play, and a modeled ability is switched off by editing a copy of the stat block. `spell-batch.md`'s "The engine never reads an assumption's value" sentence stays true and gains one clause naming the refusal. `CONTEXT.md`'s "Standing assumption" entry is corrected to: "An override the agent records at intake in batch mode for an unmodeled ability or an agent clause. It lifts the refusal and labels the report; the engine never reads its value." No new ADR. ADR 0011's line "the same as a user's `--assume abilities.<id>=ignored`" stays true.

**Surfaced.** Build refusal of ability assumptions that resolve nothing.

Decision report: [../assets/065-ignored-assumption-on-a-modeled-ability-does-nothing-report.md](../assets/065-ignored-assumption-on-a-modeled-ability-does-nothing-report.md).
Council APPROVE in round 2 (claude 8, gemini 8, gpt 9).

Timing: wall 8m, active 6m, user 0s, wait 1m, blocked 0s | grill 2m, audit 5m (2 rounds) | tools 66 (5 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 147k | cost $2.71 opus-5-5 + $0.01 haiku-5-5 + $0.12 sonnet-5-5
