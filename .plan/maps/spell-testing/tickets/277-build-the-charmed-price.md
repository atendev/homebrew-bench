---
id: 277
title: Build the Charmed price
type: task
mode: AFK
blocked_by: [273, 274]
claimed_by: wfm-spell-testing-1798449536
claimed_at: 2026-12-31T09:15:39Z
---

## Question

Build the price of Charmed that [274](274-what-is-charmed-worth-to-the-batch-planner.md) decided, with the fixes and tests its Answer lists.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [274](274-what-is-charmed-worth-to-the-batch-planner.md) (report: ../assets/274-what-is-charmed-worth-to-the-batch-planner-report.md).
- `charmed` feature epoch to 2 and an ADR 0012 amendment.
- Regen ticket: never run beside another regen ticket.

## Answer

**Built as [274](274-what-is-charmed-worth-to-the-batch-planner.md) decided, engine 0.1.148.** Charmed is worth all of the target's threat when only its charmers are left, else 0.5 x the chance the charm survives one damage event. The shared check is in `bench-core/src/tactics/charm.rs`. The `charmed` feature epoch is 2 and ADR 0012 is amended. [Report](../assets/277-build-the-charmed-price-report.md).

**Regen.** Only Charm Person and Charm Monster lift rows moved.

- Curve: 2740 rows were stale. The generator reran all 6820, since every monster had a stale level. No outcome or band moved.
- Spell panel: one value moved, party level 13 against four hezrou, 46 to 45 wins.
- Spell lift: 8 of 538 rows moved. Hypnotic Pattern's row is identical.
- `bench baseline verify --sample 40 --threads 4` verified 120 rows. No row is stale.

| Lift row (party level, cast level) | Win lift before | After | Casts before | After |
|---|---|---|---|---|
| Charm Person (3, 2) | +0.0008 | 0.0000 | 48 | 27 |
| Charm Person (13, 7) | 0.0000 | never cast | 14 | 0 |
| Charm Person (15, 8) | 0.0000 | never cast | 6 | 0 |
| Charm Monster (7, 4) | -0.0008 | -0.0008 | 32 | 6 |
| Charm Monster (9, 5) | -0.0008 | never cast | 2 | 0 |
| Charm Monster (11, 6) | -0.0008 | never cast | 29 | 0 |
| Charm Monster (13, 7) | -0.0017 | never cast | 38 | 0 |
| Charm Monster (15, 8) | 0.0000 | never cast | 8 | 0 |

**Changed older tests.** Three tests in `tests/hold.rs` and `tests/wake.rs` assumed a flat 0.5 for a charm that damage ends. They now use a repeat save on damage, or a bearer with only its charmer left.

**Excluded.** No `POLICY_VERSION` or `RULES_EPOCH` bump and no vintage step, as 274 decided. The long charm's price stays for [278](278-what-is-a-long-charm-damage-cannot-end-worth.md).
