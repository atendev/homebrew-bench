# Report: time per-fight claims at 5 or more fights per cell

## Decisions

1. **Where the rule goes.** Question: the ticket says "timing section", but `verify-homebrew-bench` has none. Options: add a new section, or add a bullet to `## Rules`, which already holds the "final timings" bullet. Choice: a bullet in `## Rules`, right after the optimized-binary bullet. Made by: main thread. Audit: approved.
2. **Wording.** The bullet says to time at `--fights 5` or more per cell, never at `--fights 1` alone. It gives the reason (a fixed 7 to 8 s per curve pass swamps the per-fight cost; ticket 027 reported "no change" against real savings found in ticket 108). It also says a `--fights 1` timing may be reported as fixed cost only. Made by: main thread. Audit: approved.

## Audit

Round 1, two-seat council: claude 8 APPROVE, gemini 10 APPROVE (gpt out of quota).

Declined minor problems (claude seat):
- Rule sits in `## Rules`, not a timing section: no such section exists; known and deliberate.
- Ticket numbers are local plan references: they point to the source of the finding, and the reason reads on its own.
- 7 to 8 s and the 5-fight threshold not verified against the findings file: the figures come from the ticket text.

## Checks

`cargo test -p bench --test skill`: 5 passed. Doc-only change, no regen.
