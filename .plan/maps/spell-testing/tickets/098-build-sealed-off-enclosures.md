---
id: 098
title: Build sealed-off enclosures
type: task
mode: AFK
status: open
blocked_by: [084, 091]
claimed: true
---

## Question

Build the `seal` effect from 082: `size_max` with its seal-reach predicate (used by engine and planner), the shared "is this across a seal?" predicate on every targeting, area, zone, aura, delayed-effect and reaction path, clearing engagement and dropping zone membership, release placement (near, engaged with nobody), ending with the spell, the win-by-seal and draw results (`won_by_seal`), live refusals, loader checks, schema, CONTEXT.md terms (sealed off) and the ADR "Barrier and terrain spells without geometry" at the next free number.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [082 Barrier, cage and terrain spells](082-barrier-cage-and-terrain-spells.md) (decision and build list in its Resolution).
- Blocked by 084 (zones) and 091 (summons) because the seal drops zone membership and gates zone triggers, leaves summons out of the win check and lets the summon command cross.
- Engine version bump. No shipped entry, so no baseline regen.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/build-sealed-off-enclosures-4` (from `-3` at aee60ca), SHA: see `git log -1`. Thread 4 ended at ~151k context. Master note: ADR 0029, engine 0.1.82 (Cargo.toml, Cargo.lock and the three `data/baseline/*.json` engine_version strings edited by sed, not regenerated, so the embedded-baseline CLI tests pass). All tests pass (workspace: lib 962, cli 40).

Done: all build steps 1 to 4 (batch `Outcome::Draw`, `won_by_seal` (draw leaves it false); planner `opponents()`/`allies()` filter; loader `check_seals` in spell.rs with `Effect::each_seal/holds_seal/seal_misplaced` in effect.rs; ADR 0029, CONTEXT.md, CHANGELOG). Decision report draft at `assets/098-build-sealed-off-enclosures-report.md` (still has "Audit: see the council result below" with nothing below).

Council round 1 (2 seats: claude(haiku) 6, gemini 6, both DISAPPROVE; gpt skipped, 18 Copilot credits). Fixed after it: timed seal of a concentration spell now ends with concentration (test added); draw no longer sets won_by_seal; release now sets every other combatant Near, allies too (test updated); ADR drops "caster removed" claim and says a zone fires only inside its source's enclosure (rebuttal of gemini's blocking #2: ADR/082 say zone triggers do not cross a seal; conditions already applied stay). Declined minor: gemini #5 (no end-to-end cast test through commit_cast) unless cheap to add. Round used: 1.

Left, in order: (1) commit this wip, run `cargo test --workspace` once; (2) council round 2 (claude + gemini, gemini via delegate_task antigravity gemini-4-neon, runtimeMode auto-accept-edits, cancel after 10 min and use Claude alone), brief them with `git diff 2400daa..HEAD -- bench-core/src docs CONTEXT.md CHANGELOG.md` saved to an untracked `.audit/098.diff` (delete before commit) plus the report; up to 4 more rounds; (3) finalize the report (audit verdict, scores, declined minors, test counts), commit; (4) push, `pull_request_create` base `wayfinder/spell-testing-master`, link it; (5) Timing close (`wf-time.py close --slug spell-testing --ticket 098 ...`), Resolution in the ticket, delete this section, commit, push; return DONE with Decision line.

Files to read first: `engine/seal.rs`, `engine/tests/seal.rs`, `docs/adr/0029-*.md`. Read ranges of at most 100 lines.
