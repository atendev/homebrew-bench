# 129: Name the run fights in the stale spell baseline warning

## Result

A run whose `--fights` differs from the committed table's now warns:

```
Stale spell baseline: this run's --fights is 2 and the spell baseline used 100. The placement below may not hold for this run.
```

Before, it said every peer row was stale because "an input of the row changed since it was stamped". No fight outcome, fingerprint or baseline file changed, so there was no regen.

## Decisions

1. **How to stop the misleading reason.** Options: (a) add a fights line and keep the old row reason beside it, (b) judge the peer rows at the table's own fights and add the fights line, (c) change `judge` to diagnose which input moved. Chose (b). (a) still says an input changed when none did. (c) needs more on each row, which ticket 058 reworks. Implementer.
2. **Round cap too.** Rows are also judged at the table's `max_rounds`. The ticket names only fights, but the same call caused the same false reason for a different round cap, which already has its own warning line. Lighting was already handled this way. Implementer.
3. **Where to change.** The call site in `spell_lift.rs` passes the table's values. `read_rows_status` keeps its signature, because a generator test uses it to show that another fight count moves every row. Implementer.
4. **Docs.** `verify-homebrew-bench/features/spell-lift.md` names the new phrase and checks for it. `homebrew-bench/references/spell-batch.md` is outside the ticket's doc list but was edited: it told the agent to report which rows are stale, and a fights-only warning names none. Implementer.

## Audit

Council, two seats (GPT out of quota), round 1: APPROVE. claude 9, gemini 10. No problems raised, none declined.

## Proof

- The new assertion in `a_run_places_its_measured_rows_...` failed before the source change with "14 of 14 spell rows ... are stale" and passes after. It restamps a copy of the table, so it does not depend on the committed rows being current.
- `cargo test` passed (1186 lib tests and every other suite).
- Real binary (`vb`, run `warn-129`): `--fights 2` shows the line above, `--fights 100` shows no stale warning.
- No simulation test was added. One existing test gained a second 1-fight run.

## Gates

The commit question was skipped (auto mode, child of wayfinder-master). CI was skipped as the brief says. Deslop found nothing to remove.
