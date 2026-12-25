# Decision report: Build the first-round drop for save-landed marks

Audit: APPROVE, round 2 (claude 8, gemini 10). gpt seat skipped (Copilot credits 17 <= 20). Commit gate: committed without asking, as the master's brief says. CI: skipped, the master runs it.

## Decisions

| Question | Options | Choice | Who |
| --- | --- | --- | --- |
| How does "this cast takes the Action" travel? | a `Ctx` field; a `Footing` field; a new parameter on every valuation | `Footing::action_cast`, set by `Footing::for_plan`, which `modifier_plan` uses too. Threat reads use `Footing::default()`, so they never see it | implementer |
| Which lists drop? | every `rider_value` call; only a save's failure list | only a save's failure list: the save arm, Hit Point bands reached with a `save_dc`, and `save_count_value`'s subtraction. The attack arm clears the flag, so a save nested in `on_hit` keeps its first round | implementer |
| What counts as "a cast"? | a top-level `cast` effect; any nested cast | top-level, the predicate 168 already used. A multiattack's cast slot keeps its first round | implementer |
| Zone firings | drop; keep | keep. A zone's value multiplies one firing by the firings, so a drop there would hit later firings too. Recorded in ADR 0012. No SRD zone lands such a mark | implementer |
| `save_marks` detection | rider on any save list; also `on_hit` | a target-borne source-only `extra_damage` modifier in a failure list, through bands and `choose_one`. A save inside `on_hit` is also detected, which only over-marks | implementer |

## Regen

Six Bestow Curse units (600 fights) and one control row ran. Only fingerprints changed in `data/baseline/spell-lift.json`: every number matches the old row, as 192's prototype predicted (no difference to report). `bench baseline verify --sample 40 --threads 4` passed (120 rows). Curve rows: 0 stale.

## Minor problems

Fixed: the first drop test did not pin the Bonus Action value against the undropped one (gemini).

Declined:
- The save-count test compares ratios, not absolute counts (claude): a mutant that passes `false` for the save-count riders fails it.
- Positional `bool` on `rider_value` (claude): style.
- "Other riders unchanged" not visible in the diff (claude): `bearer_value` drops only for `extra_damage` from the source. The claim was withdrawn in round 2.
