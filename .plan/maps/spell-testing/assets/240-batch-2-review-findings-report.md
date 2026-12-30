# Decision report: Fix the panel and escape review findings

Both bugs were real: a test for each failed before its fix.

| Question | Options | Choice | Who |
|---|---|---|---|
| How to fix the older-vintage escape | record `source_ability` in every vintage (changes what old saves serialize, so replays diverge); match without it in `escape_hold`; add a vintage step (old encounters would keep the bug) | before `RepeatSaves`, a condition with no ability ends when it shares the modifier's source, start round and duration (or both are concentration-held); no vintage step, since modifier escapes are new in 0.1.130 | agent |
| Shape of the escape target | flattened enum (same JSON keys); nested enum (new wire form) | `Option<EscapeTarget>`, flattened; `EscapePlan` always names one | agent |
| Firing helper | one function for both callers' two rules; one formula for both (moves values for some durations) | `firing_span(duration, cast_now)`, values unchanged | agent |

## Audit

Council round 1: APPROVE. Only the Claude seat sat (claude-opus-5-6, 8). Gemini skipped (5-hour quota 2% left), GPT skipped (17 Copilot credits left). No blocking problem.

- Minor, fixed: an override could write an escape with no `source_ability`, which then panicked. It is now ignored.
- Minor, fixed: the flattened target read a bad condition as "no target" and accepted both keys. Both are refused again.
- Minor, noted in the code: the older-vintage match keeps a sibling with another duration and ends an unrelated condition with the same source, start round and duration. Exact matching needs the ability recorded on the condition.

## Checks

`bench-core` and `bench` tests pass. No test is over 10 s. `baseline status` is current and `baseline verify --sample 8 --seed 240` verified 24 rows, so no stored row moved (run before the three minor fixes, which touch only escape input and override handling). Clippy shows only older warnings. No regen.
