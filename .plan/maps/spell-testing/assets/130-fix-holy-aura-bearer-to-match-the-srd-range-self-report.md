# 130 Fix holy-aura bearer to match the SRD range Self: decision report

## Decisions

| # | Question | Options | Choice | Made by |
|---|---|---|---|---|
| 1 | Where do holy-aura's timed modifiers bear? | `target` (079) or `self` | `"bearer": "self"` on both modifiers, as blur does. The SRD range is Self (30-ft Emanation), and `scripts/check-spell-effects.py` flagged it. | implementer |
| 2 | How to pin it? | Extend the existing test or add a new one | Edited the existing `shield_of_faith_blur_and_holy_aura...` test to expect `Actor` for both modifiers. Red before the data edit, green after. | implementer |
| 3 | Rewrite effects.json or insert two lines? | Re-dump JSON, or insert text | Inserted two lines. A re-dump reformatted 264 lines, which would conflict with the sibling tickets' merges. | implementer |
| 4 | Engine bump or ADR? | Bump, or none | None. The batch rules say 130 bumps no engine version and adds no ADR. The data fix needs neither. | master brief |
| 5 | Which baselines to regenerate? | Curve, panel, lift | Panel (`bench baseline panel --threads 4`), then the lift table (`bench baseline generate --spells --threads 4`). The curve was unchanged (`status` ok). The first panel run was killed by the harness's 30-minute background limit and rerun detached. | implementer |
| 6 | Changelog | Add a line or skip | Added one line under Unreleased/Changed. | implementer |

## Moved baseline rows

No row moved. No fixture or party member casts holy-aura, so the regenerated panel and lift table differ from the old ones only in the `effects` fingerprint:

```
data/baseline/spell-panel.json  "effects": 71bccf27...37c78b -> 90c14efd...3535cb4
data/baseline/spell-lift.json   "effects": 71bccf27...37c78b -> 90c14efd...3535cb4
```

I compared all 9,825 leaf values of the old and new `spell-lift.json`. Only that fingerprint differs.

## Evidence

- `python3 scripts/check-spell-effects.py`: ok, 116 entries (it flagged holy-aura before).
- `cargo test --no-fail-fast`: 1063 tests pass, 0 fail. Before the baselines were regenerated, 7 baseline-currency tests failed on the stale fingerprint.
- `bench baseline status --spells`: no stale input.

## Audit

Round 1. GPT seat skipped (Copilot credits 18, under 20). Gemini seat stalled over 10 minutes and was cancelled, as the master allowed. Claude seat (haiku): APPROVE 9, no problems. Minor problems declined: 0.
