# 150 decision report

| # | Question | Options | Choice | By | Verdict / notes |
|---|---|---|---|---|---|
| 1 | What does "across every target" mean, when a mark sits on one creature? | sum hits over all targets / value the mark on whichever target the Action hits | value each candidate bearer on the hits the Action plan lands on it | implementer | council accepted |
| 2 | Which Action plan is read? | top single-target value / most expected damage of any plan / most expected damage of a strike | strike plans only; summon, zone and buff plans sum later rounds | implementer, after council r1 | r1 blocking, fixed |
| 3 | No strike reaches anyone | mark worth 0 / old top-ranked valuation | old top-ranked valuation | implementer, after council r1 | r1 minor, fixed |
| 4 | Stale rows | policy bump / marks feature epoch | new `marks` feature, epoch 1; no regen (223 does it) | ticket | |
| 5 | Rules vintage step | add / skip | skipped: policy only, saves replay commands | implementer | |
| 6 | `choose_one` Actions still read no rider hits (gemini, blocking) | fix / leave | left: behaviour is older than this ticket | implementer | rebutted |

Checks: the failing tests left (2 in `bench/tests/cli.rs`, `the_committed_curve_is_stamped_from_current_inputs`, `a_panel_regen_that_picks_the_same_members_stales_no_lift_row`, `a_doctored_panel_member_fails_verify_and_is_named`) also fail on the old code. Clippy warns nowhere new. `scripts/slow-tests.sh` did not finish within 30 minutes and was stopped; the new tests are unit tests (the module runs in under 1 s).
