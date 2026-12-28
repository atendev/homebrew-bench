---
type: task
blocked_by: []
claimed_by: wfm-engine-overhaul-1798397002
claimed_at: 2026-12-28T07:00:05Z
---

# Cut the JSON serialization cost in curve generation

## Question

In the curve pass, 25% of samples have `serde_json` on the stack: `engine::step` (8.6%), `StatBlockSnapshot::from_stat_block` (8.2%), `tamper_hash` (2.8%) and `Template::start` (1.9%). Which of that serialization can the batch path skip or reuse without changing any saved form, hash or table row?

## Done when

- [ ] The report says for each of the four callers what it serializes and whether batch runs need it.
- [ ] Safe cuts are made. Save files and tamper hashes are unchanged.
- [ ] Equality pass on the curve, panel and spells tables, and a canary sample pass. One moved row means stop.
- [ ] The curve pass is timed before and after, appended to `assets/timings.md`.
- [ ] Tests pass.

## Notes

- Source: [ticket 109 findings](../assets/109-profile/findings.md).
- Skills: `verify-homebrew-bench`, `deslop`.
