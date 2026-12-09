---
id: 041
title: "Skill: pre-cast spells"
type: task
mode: AFK
status: open
blocked_by: [039, 040]
claimed: true
---

## Question

Update the skill docs for pre-cast spells, as decided in [Casts before an encounter](024-casts-before-an-encounter.md). Blocked by Batch pre-cast for long spells and Live pre-cast at start.

## Notes

- Skills: `domain-modeling`, `code-review`.
- Document the batch pre-cast ([Batch pre-cast for long spells](039-batch-pre-cast-for-long-spells.md)) in `spell-batch.md`, including the "pre-cast" label and the best-case warning, and the live pre-cast ([Live pre-cast at start](040-live-pre-cast-at-start.md)) in `live-mode.md`.
- Docs only. Do not describe a mechanic before its engine ticket has shipped.
- Decision report of the source ticket: [../assets/024-casts-before-an-encounter-report.md](../assets/024-casts-before-an-encounter-report.md).

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/pre-cast-spells-auto-mode`, work at 3bfdb7f.

**Done:** pre-cast docs in `spell-batch.md` (section 2 and "Reading a row"), `live-mode.md` (Set up step 4), CHANGELOG line. `cargo test`: 760 passed, 0 failed, 1 ignored. Live and batch smoke runs matched.

**Council round 1** (auto, full; last round used: 1):
- claude (haiku) DISAPPROVE 5:
  - blocking, live target-count bullet vs carried effects. Rebut: `ready()` sets `resolved.effects = carried(...)` (`bench-core/src/pre_cast.rs:161`), so `declared()` sees carried effects only.
  - minor, clause-only bullet vs ADR 0024 "standing assumption". Rebut: `spell-batch.md:20`, the engine never reads the value.
  - minor, "report lists nothing dropped" and "Casts one per fight" unshown. Evidence: `spell_report.rs:356` prints only the label; test at `spell_lift.rs:883` asserts `casts == 1`; smoke run read 12 casts for 6 members x 2 fights.
- gpt DISAPPROVE 7: short-lived modifiers not excluded. Fixed in both docs.
- gemini APPROVE 8 (now stale): caster counts among targets; heal-only reads not measured. Both fixed.

**Left, in order:**
1. Round 2: claude and gpt (changed hunks, own rows, include `pre_cast.rs` 145-163 as evidence), plus gemini to confirm. Seats read only files in the checkout; remove any evidence file after.
2. Decision report `.plan/maps/spell-testing/assets/041-skill-pre-cast-spells-report.md`.
3. Timing close, fill Resolution, close ticket, delete this section, commit (no co-author), push, open PR to `wayfinder/spell-testing-master` if the repo uses PRs. Leave `map.md` alone.

**Read first:** the two reference docs' pre-cast hunks (`git diff d5bd5e1 3bfdb7f`), `pre_cast.rs` 97-163.
