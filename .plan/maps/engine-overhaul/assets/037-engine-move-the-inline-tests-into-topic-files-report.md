# 037 decision report

- Helpers: all non-test items (fns, consts) go to `engine/tests.rs`, not to the topic file of their first user. Option: keep each helper beside its tests and make it `pub(super)`. Chose tests.rs because it needs no visibility change and the ticket says helpers live there. Main thread.
- Topic split: 13 files cut at test-group boundaries by start line, each 150 to 650 lines (cap 800). Option: greedy 760-line chunks, rejected for uneven topics and a 67-line tail. Main thread.
- Dedent by 4 spaces is the only text change; checked no multi-line string literal sits in the range. Main thread.
- Audit: council single-mode, claude seat, round 1, APPROVE 8. Two minor problems (name list looked like raw output; no dedented content diff) declined as addressed: re-ran with strict name filter (1,056 = 1,056, identical) and a line-multiset comparison (nothing missing; extras are only mod/use lines).
- Surfaced: none. Skipped gates: Jev audit (parent), Gemini/GPT seats (quota), CI (per master), commit question (per master).
