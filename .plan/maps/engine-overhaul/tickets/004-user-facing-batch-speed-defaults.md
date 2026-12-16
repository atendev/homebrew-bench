---
id: 004
title: User-facing batch speed defaults
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: false
---

## Question

Two speed-ups change what `bench batch` does for an end user. Neither moves a number.

1. **Threads for a monster batch.** `bench batch <monster>` ignores `--threads` and runs its 2,000 fights on one thread (4.0 s for an ogre, 5 to 30 s for heavier monsters). Should it honor `--threads`, with a default of 4 or the core count if lower? Output is identical across thread counts, because seeds are per fight.
2. **Stored controls for a spell test.** `bench batch --test-spell` runs every fight twice: once with the control party, once with the spell. The control never depends on the tested spell. Should the committed data store each control's per-fight outcome (win and casualty bits), so a spell test runs only the spell half, about 2x faster? It ties a user's test to the committed data: when a stored control is stale, or the fight count differs, the run must fall back to running the control itself.

Recommended: yes to both, with the fallback and a warning when it is used.

## Done when

- [ ] Both answers are recorded.
- [ ] For point 2: the wording of the "as built" note for ADR 0020 is agreed.
- [ ] [Monster batch honors --threads](021-monster-batch-honors-threads.md) and [Stored control outcomes for spell tests](020-stored-control-outcomes-for-spell-tests.md) are each confirmed, or closed as out of scope with a line in the map.

## Notes

- Skills: `grilling`, `domain-modeling` for the ADR note.
- Sources: A6 and architecture audit section 6 question 6. Q3 and quality audit section 6 question 5. A3.
- Sharing controls inside one generator run needs no decision and lands in [Run each control once per generator run](008-run-each-control-once-per-generator-run.md).

## Resolution

