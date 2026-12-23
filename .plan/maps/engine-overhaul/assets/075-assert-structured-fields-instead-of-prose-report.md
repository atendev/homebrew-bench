# 075 decision report: assert structured fields instead of prose

## Counts
- Script: `python3 .plan/maps/engine-overhaul/assets/075-count-long-text-asserts.py` (`REV=<rev>` for another revision). It counts `assert!`/`assert_eq!`/`assert_ne!` calls where an exact-equality operand is a string literal of 30+ characters (parsed, so multi-line asserts count once).
- Mine: 101 at `wayfinder/engine-overhaul-master`, 46 now (54% drop; target was at most 50).
- The ticket's 167: a different, looser grep from the quality audit; its exact command was not recorded. A loose line grep (`assert_eq!\(.*"[^"]{30,}"|==\s*&?"[^"]{30,}"` over `*.rs`) gives 293 at base and 247 now, but it also matches production code and `contains`-style lines, so neither figure is comparable. The 54% drop on the parsed count is the evidence; the 167 figure was not reproduced.

## Decisions
1. Assert fields, not prose. Event asserts check `kind`, `actor_id`, `target_id`; plan asserts check plan fields; a short `contains` of the tested fact stays where the message is the only carrier. Helper `assert_sole_reason` (`engine/tests.rs`). Chosen by implementer; council rounds 1-3 reviewed it.
2. Constant read (done-when 3): the 0.25 test moved out of `tactics.rs` into `tactics/tests/escapes_and_advantage.rs`; it now reads `condition_factor(Condition::Restrained)`. `debuffs.rs` reads `condition_factor` and `NO_ACTION_FACTOR`.
3. Dropped facts restored after round 1-2 (lighting facts, turns `kind`, assumptions "left out"). Council seats (claude, gemini) raised them; implementer fixed.
4. Whole files finished, no follow-up ticket needed: the drop passed the target in one session.

## What stayed, and why
- Live log lines (`live/tests/*`, `cli.rs` REMOVE line): ADR 0006 log format is the contract.
- `cast_card` `Targets:` lines: skill doc wording.
- `replay_command` strings: the command a user pastes.
- Error strings (`effect.rs`, `modifiers_and_haste`) and `cli.rs` error prefixes: error text the user reads.
- `install.rs` file contents: the file text is the output.
- `spell/tests.rs` Debug format, and summon/log/testing hits: false positives or output-format tests.

## Audit
Rounds 1-2 (claude, gemini): DISAPPROVE, problems fixed. Round 3: gemini APPROVE 8; claude DISAPPROVE 6 (missing report, moved 0.25 site, unshown test output; all answered here and by the full `cargo test`: 1272 passed, 0 failed). Round 4 below.

Declined minors (gemini round 3): `assumptions.rs:80`, `lighting.rs:39` `contains` on the same prose (the string is the tested fact; the cost of a field does not exist for error text); `debuffs.rs:309` ratio form (the test passes and the two forms are equal while Stunned = NO_ACTION_FACTOR); script misses `== Some("..")`/array forms and char-literal quotes (a counting aid, not shipped behavior).

## Test count
No `#[test]` added or removed in the diff (0 changed attribute lines).
