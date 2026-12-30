# 250 decision report

Build ticket, run in auto mode by a wayfinder child. The design was 248's. No regen.

| Question | Options | Choice | Who |
|---|---|---|---|
| Where does the note show in HTML? | headline card, beside the verdict sentence, both | beside the verdict sentence | builder |
| Where does the effective CR sentence go? | headline card, the Effective CR definition | the definition | builder |
| Wilson interval code? | second copy, share with the spell panel | share: `baseline::wilson`, same arithmetic | builder |
| Audit gate? | `code-review` named in the ticket, council | council, the one gate the runner runs | builder |

## Audit

Round 1: Claude (opus 5.6) disapproved (7), Gemini (neon) disapproved (7). Both raised the same two problems:

1. Blocking, fixed: the monster's win rate was printed from the rounded `Cell.win_rate`.
2. Minor, fixed: no test of the one-decimal rates.

Round 2: Claude approved (9), Gemini approved (10), no problems. GPT was skipped (17 Copilot credits left, more than 20 needed). None declined.

## Checks

`cargo test` passed. `cargo clippy --all-targets` showed no errors. `scripts/slow-tests.sh` listed none over 10 s. `bench baseline status` output was identical before and after. An 80-fight commoner batch showed the note in the JSON and the HTML, and a 100-fight one did not, as the rule says. `cargo fmt --check` was not applied: it differs in files this ticket did not touch.
