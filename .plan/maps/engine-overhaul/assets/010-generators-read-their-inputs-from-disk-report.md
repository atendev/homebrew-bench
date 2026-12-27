# 010 Generators read their inputs from disk: decision report

Audit: APPROVE in round 2 (claude 8, gemini 9; gpt skipped, Copilot credits 18 <= 20). Minor problems declined: 2.

| Question | Options | Choice | By | Audit |
| --- | --- | --- | --- | --- |
| How does `generate --spells` get its panel? | embedded copy / `--panel <path>` read from disk | `--panel`, default `data/baseline/spell-panel.json` found in the checkout; missing file is `not_found` naming the path | implementer | approved |
| How do default paths find the checkout? | compile-time `CARGO_MANIFEST_DIR` / walk up from the current directory to an ancestor holding `data/baseline` | walk up from cwd. It works for a moved binary, and a test can run it from a temp folder. Outside a checkout the error names `<cwd>/data/baseline/<file>` and nothing is written | implementer | approved |
| Which commands use the checkout default? | spell generate only / every generator | `generate`, `generate --spells` and `panel` all use one helper (`checkout_default`); the missing-panel error that was written twice is now one `read_panel` | implementer | approved |
| How do `status`/`check` read committed tables? | new flag / none | `--tables <dir>` reads `curve.json`, `spell-panel.json`, `spell-lift.json` from the folder. Without it the embedded copies are used (ADR 0013). A missing file under `--tables` is an error naming the path | implementer; fixed after both seats' round-1 note | approved |
| `--panel` without `--spells` | ignore / reject | reject with `invalid_argument` | implementer | approved |
| Help text | keep "rebuild" / drop it | dropped from `generate` and `panel`; verify skill's regen order no longer rebuilds between panel and spell lift | implementer | approved |

Round 1: gemini 7 DISAPPROVE (no run proving the no-rebuild flow; `--tables` swallowed read errors), claude 8. Fixed the error swallowing, added a test for an empty `--tables` folder, and ran `generate --spells --panel <scratch copy> --fights 1 --out <scratch>` from a folder outside the checkout with the fast binary: exit 0, 116 spells. Round 2: both approve.

Declined minors (claude seat): the `--tables` identical-output test cannot alone tell disk from embedded (the empty-folder test and the scratch run cover it); `checkout_default` accepts any ancestor `data/baseline` rather than checking for a marker file.

Tests: `cargo test -p bench --test cli baseline_` and `--test skill` pass. The two known red tests (ticket 018) stay red and are untouched. No numbers moved, no regen.
