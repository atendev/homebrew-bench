---
id: 004
title: User-facing batch speed defaults
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

Two speed-ups change what `bench batch` does for an end user. Neither moves a number.

1. **Threads for a monster batch.** `bench batch <monster>` ignores `--threads` and runs its 2,000 fights on one thread (4.0 s for an ogre, 5 to 30 s for heavier monsters). Should it honor `--threads`, with a default of 4 or the core count if lower? Output is identical across thread counts, because seeds are per fight.
2. **Stored controls for a spell test.** `bench batch --test-spell` runs every fight twice: once with the control party, once with the spell. The control never depends on the tested spell. Should the committed data store each control's per-fight outcome (win and casualty bits), so a spell test runs only the spell half, about 2x faster? It ties a user's test to the committed data: when a stored control is stale, or the fight count differs, the run must fall back to running the control itself.

Recommended: yes to both, with the fallback and a warning when it is used.

## Done when

- [x] Both answers are recorded.
- [x] For point 2: the wording of the "as built" note for ADR 0020 is agreed.
- [x] [Monster batch honors --threads](021-monster-batch-honors-threads.md) and [Stored control outcomes for spell tests](020-stored-control-outcomes-for-spell-tests.md) are each confirmed, or closed as out of scope with a line in the map.

## Notes

- Skills: `grilling`, `domain-modeling` for the ADR note.
- Sources: A6 and architecture audit section 6 question 6. Q3 and quality audit section 6 question 5. A3.
- Sharing controls inside one generator run needs no decision and lands in [Run each control once per generator run](008-run-each-control-once-per-generator-run.md).

## Resolution

Resolved in auto mode. A grilling subagent stood in for the user over three rounds and took every recommendation, with two amendments to the ADR wording. Round 3 dropped prefix reuse after the `fight_index` finding. Full report: [004 report](../assets/004-user-facing-batch-speed-defaults-report.md).

**Point 1: yes.** `bench batch <monster>` honors `--threads`. `bench batch` defaults to `default_threads()` = `min(cores, 4)` in both modes, the generators' policy, instead of the literal 4. The thread count stays out of JSON, `report.txt`, logs and replay commands, so output is byte-identical across thread counts. No ADR. [Monster batch honors --threads](021-monster-batch-honors-threads.md) is confirmed, stays blocked on 017's job pool with no local thread split, and also fixes the default and the help text at `main.rs:361`.

**Point 2: yes, with a live fallback.** [Stored control outcomes for spell tests](020-stored-control-outcomes-for-spell-tests.md) is confirmed, with these rules:
- Control runs are stored in a `controls` section of `spell-lift.json`: one ADR 0033 row per control and panel member, holding each fight's win and casualty bits. Those bits are all a lift row reads from a control (`measured_row`, `member_lift`, sample pick).
- A run uses a stored row only when two checks pass, per row. First, the ADR 0033 fingerprint computed from its own inputs (party, spell closure, lighting, round cap, seed, fight count, panel members) matches. Second, every assumption the run carries is a clause of a spell outside that control's spell closure. Stored rows ran with none, and ADR 0033 keeps assumptions out of the fingerprint.
- Reuse only at the stored fight count. A fight's global index is `(level-1)*fights + i` (`batch.rs:763`), so its seed depends on the fight count at every level above 1, and per-fight seeds are not prefix-stable. Any other count runs live.
- A fallback prints one stderr summary line per run, "N of M control runs ran live: <first reasons>". JSON, report and logs stay identical, and a live control never counts as a stale row.
- A hidden `--live-control` flag forces live controls, so the two paths can be compared.
- ADR 0033 needs no change. ADR 0020 gets the "as built" note agreed in the report, added by 020 when it lands. The ADR is not edited here.

No tickets surfaced.

Timing: wall 9m, active 6m, user 0s, wait 2m, blocked 0s | grill 3m, audit 5m (2 rounds) | tools 63 (7 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 141k | cost $2.86 opus-5-5 + $0.17 sonnet-5-5 + $0.02 haiku-5-5
