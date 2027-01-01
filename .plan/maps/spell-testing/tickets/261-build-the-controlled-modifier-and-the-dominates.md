---
id: 261
title: Build the controlled modifier and the Dominates
type: task
mode: AFK
blocked_by: [260, 273, 277]
claimed_by: wfm-spell-testing-1798811271
claimed_at: 2027-01-01T13:50:00Z
---

## Question

Build the `controlled` modifier target and the three Dominates as 206 decided, points 1 to 10, with the tests it lists.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [206](206-caster-directed-control-spells.md), "Tickets to add" item 3 (report: ../assets/206-caster-directed-control-spells-report.md).
- Regen ticket: never run beside another regen ticket. Monster curve rows at party levels 13 and up go stale too.
- From 259: update the `controlled` intake line in `spell-intake.md`.

## Handoff

Branch `t3/controlled-modifier-dominates`, last code commit `7fe1d8ad`. The diff base is `04a09e84`.

**Done.** Code, data, docs (ADR 0038, CONTEXT.md, intake and live skill lines), engine 0.1.154, 10 tests in `bench-core/src/batch/tests/control.rs`, regen of the stale curve, panel and lift rows. No stale rows. `baseline verify --sample 40` reproduced 120 of 120. Full `cargo test` passed except one fingerprint test, fixed and the lib rerun green (1762). Slow tier passed, no test over 10 s.

**Left, in order.**
1. Deslop the diff (skim only so far).
2. Council audit, round 1 (none dispatched).
3. Drive a live fight with the release binary: `controlled_by` in the digest, attack on own side, engagements cleared when control ends.
4. Count panel members that are legal targets for Beast and Person, and record it with the cast rate.
5. Write `assets/261-build-the-controlled-modifier-and-the-dominates-report.md` and `## Answer`, delete this section, commit. No push to `main`, no PR, no map.md line.

**Results to record.** All three Dominate headline rows (levels 7, 9, 15) read `never_cast`, 0 casts, so under 5%: planner left alone. Only Heal's level 15 upcast row differs among other lift rows (its lift is unchanged; its control caster knows the Dominates).

**Read first.** This ticket, ticket 206's Answer, ADR 0038, `git diff 04a09e84 -- . ':!data/baseline'`.

**Decisions made while building** (put in the report):
- Opportunity Attacks: the engine refuses none for sides when either end is controlled; batch declines them all for a controlled reactor or mover.
- A controlled creature also skips zone moves, repeat attacks and summon commands.
- `controlled` in a `timed_modifier` is refused at load.
- The "fighting" save Advantage still reads `side_id`, as 206 words it.
- `fights_on` and `concentration_keep` leave controlled creatures out, so a lone one is attacked.
- The control sweep runs after every step and on override, since no single place ends conditions.
- Dominate Beast is not added to the standard casters' spell list.
- Former allies' heals and buffs can still reach the bearer; only targeting of attacks follows the sides.
- Known edge: a second Charmed from the same source keeps the `while` modifier alive, as for every `while` modifier.
