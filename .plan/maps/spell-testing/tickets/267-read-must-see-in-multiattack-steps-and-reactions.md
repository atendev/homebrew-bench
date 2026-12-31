---
id: 267
title: Read must-see in Multiattack steps and reactions
type: task
mode: AFK
blocked_by: [266]
claimed_by: wfm-spell-testing-1798449536
claimed_at: 2026-12-31T05:19:49Z
---

## Question

Apply `must_see` to Multiattack steps and both reaction windows as 258 decided. No shipped entry changes.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [258](258-should-a-blinded-creature-cast-spells-that-need-sight.md), "Tickets to add" item 2 (report: ../assets/258-should-a-blinded-creature-cast-spells-that-need-sight-report.md).
- No regen.

## Answer

**Built.** Multiattack steps and both reaction windows now read `must_see`, as [258](258-should-a-blinded-creature-cast-spells-that-need-sight.md) decided. No shipped entry changes and no table moved.

- **Multiattack.** A picked option or set that can't see is refused while another can. Any other step that can't see is skipped with one `no_effect` line and spends nothing. With no usable step the action is refused. A target lost midway is dropped from the step. The planner scores a skipped step 0 and never makes a refused pick.
- **Reactions.** The spell-cast and hit windows leave out a reaction whose user can't see the creature that triggered it (`target`), or can't see at all (`point`, or a sight teleport alone). A reactor with nothing left gets no window.
- **Version.** New `SightSteps` rules vintage; no epoch. Older saves replay as before.
- **Not covered.** A reaction run by hand with `bench action` isn't checked. Target cap and movement checks still count a step that sight later skips.
- **Proof.** Workspace tests and the ignored slow tiers pass, `scripts/slow-tests.sh` lists nothing over 10 s, `bench baseline verify --sample 40 --threads 4` reproduced 120 of 120 rows, and no row is stale.
- **Excluded.** A feature epoch, and checking inside `cast_spell`, which would have judged a spell without the rest of its step.

Report: [267 report](../assets/267-read-must-see-in-multiattack-steps-and-reactions-report.md).
