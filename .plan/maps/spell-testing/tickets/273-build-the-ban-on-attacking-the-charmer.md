---
id: 273
title: Build the ban on attacking the charmer
type: task
mode: AFK
blocked_by: [260]
claimed_by: wfm-spell-testing-1798449536
claimed_at: 2026-12-31T05:19:49Z
---

## Question

Build the ban on a Charmed creature attacking or harming its charmer, and `ends_on_damage` on the two Charm spells, as 262 decided, with the tests it lists.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [262](262-should-charmed-stop-its-bearer-attacking-the-charmer.md), "Tickets to add" item 1 (report: ../assets/262-should-charmed-stop-its-bearer-attacking-the-charmer-report.md).
- Regen ticket: never run beside another regen ticket.

## Handoff

Branch `t3/ban-attacking-charmer-auto-mode`, last `wip:` commit (child of wayfinder-master, auto mode). `wayfinder-no-publish` marker is set.

**Done:** `engine/charm.rs` and its wiring (actions, legendary, Multiattack, retarget, reactions, Opportunity Attacks, Confusion), planner filters, digest `cant_target`, vintage `CharmerBan`, feature `charmed`=1, both Charm entries, ADRs 0017/0035/0036, live-mode.md line, tests (`engine/tests/charmer.rs`, `batch/fight.rs`). bench-core: 1678 pass, only `the_committed_curve_is_stamped_from_current_inputs` fails (stale until regen). Two `bench --test cli` tests failed the same run, likely staleness: recheck.

**Left, in order:**
1. Check: an aura (self-origin zone) newly cast by a charmed bearer can still take the charmer from engagement.
2. Rebuild and test after the last edit to `tactics.rs` (fallback reason), clippy, deslop.
3. council-audit.
4. `bench baseline status`, `scripts/regen.sh` stale rows only, `bench baseline verify --sample 40 --threads 4`; a moved row without the feature: stop.
5. `scripts/slow-tests.sh`, report asset, `## Answer`, delete this section, commit, push.

**Decisions so far (auto mode):** Hit Point bands always count as harm; unsaved modifiers other than marks stay legal, their `on_end`/`on_turn_start` unread; Multiattack judges picked options; any attack at a charmer is skipped (data has no delayed or zone attacks); mutual-charm fight test uses `until_save`. Shell guard once held an effects.json edit; user chose Run it.

**Council:** not started, round 0.

**Read first:** `bench-core/src/engine/charm.rs`, ticket 262's Answer.
