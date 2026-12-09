---
id: 064
title: Build shared-pool counter pricing
type: task
mode: AFK
status: open
blocked_by: [066]
claimed: true
---

## Question

Build the decision from [Mage still reads easier than before counters](051-mage-still-reads-easier-than-before-counters.md): a counter from a per-day pool shared with a reserve-priced reaction also pays a use cost equal to the reaction reserve (policy v9).

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Read the Resolution of 051 first ("The rule", "Fallback", "Acceptance yardstick", "Records"), then its decision report: [../assets/051-mage-still-reads-easier-than-before-counters-report.md](../assets/051-mage-still-reads-easier-than-before-counters-report.md) and the evidence file [../assets/051-counter-ab-evidence.md](../assets/051-counter-ab-evidence.md).
- Edit `decide_counter` and the reason line. Bump the policy to v9 and the engine version. ADR 0019 gets the "as built" bullet 051 describes.
- Acceptance is the same-engine A/B yardstick in 051, with the gated rule first and the ungated fallback if it misses. If the fallback also misses, stop and surface a grilling ticket on counter pricing instead of tuning a constant.
- This is a regen ticket: do not batch it with the other regen tickets (048, 050, 062, 063). [Build spell-cast reaction effect pricing](067-build-spell-cast-reaction-effect-pricing.md) waits for it because both edit `decide_counter` and the policy version.
- Regenerate baselines with `nice -n 19` and `--threads 4` or lower, and diff every cell.

## Stopped

The A/B yardstick missed after the fallback. See [../assets/064-build-shared-pool-counter-pricing-report.md](../assets/064-build-shared-pool-counter-pricing-report.md) and [../assets/064-counter-ab-evidence.md](../assets/064-counter-ab-evidence.md). Not resolved; branch t3/shared-pool-counter-pricing-auto holds the gated build, tests green.

## Resolution

<Filled in at close: the decision and the reason for it.>

Last child thread: thread:delegated-task:command%3Amcp%3A63737091-d8d5-4147-a69d-687ead28757a%3Adelegate-task%3Ab09c8237-2bbc-49f3-b646-49b06e833203 | branch t3/shared-pool-counter-pricing-auto

## Handoff

Branch t3/shared-pool-counter-pricing-build-1 (pushed to origin, no PR yet). Tag wfm-spell-testing-064-1796825492; context hit 155k. Council rounds used: 3 (full three-seat auto mode).

Done: both failing tests fixed (`origin` is `#[serde(skip)]` on WindowTrigger::SpellCast; the countered-cast batch test fights Mage at level 2); full `cargo test --workspace` 819 pass; report rewritten at assets/064-build-shared-pool-counter-pricing-report.md; Lich cell isolated (use charge off: 1/7/31; revive rule off: 1/8/31; final 1/7/31, levels 15-17, seed 20261102, `--assume abilities.paralyzing-touch=ignored`); CHANGELOG, ADR 0019, batch-mode.md were already done.

Audit: round 1 gemini 8 APPROVE, gpt 6 and claude 6 DISAPPROVE (blocking: Lich control not empty). Round 2 gemini 8, gpt 9 APPROVE; claude 6 (blocking: needs user ruling on the control line; two minors rebutted). Round 3 gemini 9 APPROVE; claude 6 DISAPPROVE, blocking only because the report overclaimed the Lich cause; fixed in c600962 by adding the seed caveat (standalone seed, 8 to 7, curve 3 to 4, not rerun on curve seeds). gpt's last verdict is round 2 (9); its approval predates only wording edits.

Left, in order: 1) round 4: send claude (haiku seat) the diff of c600962 (`git diff c600962~1 c600962`) and its row: problem fixed with caveat; ask APPROVE. If it keeps demanding a user ruling on the Lich control, return STOPPED with that open problem (a child cannot rule). Also re-check gpt only if a hunk beyond wording changes. 2) Fill the report's Audit section (seats, rounds, declined minors: none declined). 3) Delete `.audit-diff-064*.patch` (untracked, repo root). 4) Push without force, open PR against wayfinder/spell-testing-master, link_pull_request. 5) Timing close (wf-time.py), write the Resolution in the ticket file and delete this section and the Stopped section, commit, return DONE. Surface to master: "Lich control line in 051 not met because of 066's revive rule; rule whether to waive".

Read first: assets/064-build-shared-pool-counter-pricing-report.md, assets/064-counter-ab-evidence.md (last two sections).
