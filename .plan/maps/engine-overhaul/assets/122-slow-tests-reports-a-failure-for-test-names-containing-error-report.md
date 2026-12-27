# 122 slow-tests.sh error: grep: decision report

- **Question:** how to anchor the INCOMPLETE grep so passing test lines containing `error:` do not match. Options: anchor `error` to line start; or drop the `error:` alternative and rely on exit codes. Choice (implementer): `^error(\[E[0-9]+\])?:`, the smallest change, since cargo prints errors at column 0 and test lines start with `test `.
- **Evidence:** synthetic files. `test error::tests::bad_error: handled ... ok <1.00s>` no match. `error[E0432]: unresolved`, `error: could not compile` and `test x ... FAILED <1s>` match.
- **Audit:** round 1, APPROVE. claude 9, gemini 9. gpt out of quota.
- **Declined minor problems (3):**
  - claude: a test's own stdout line starting with `error:` can match. It appears only beside a real failure, so the result is the same.
  - gemini: `CARGO_TERM_COLOR=always` would put ANSI codes before `error`. Output goes to a file, so cargo's auto mode emits no colour, and `.cargo/config.toml` sets none.
  - gemini: only synthetic evidence. The change is one grep anchor and the ticket needs no full run.
