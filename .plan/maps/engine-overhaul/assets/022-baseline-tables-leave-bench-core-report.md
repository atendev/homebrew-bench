# 022 Baseline tables leave bench-core: decision report

| Question | Options | Choice | By |
|---|---|---|---|
| Where do the baseline tables embed? | `bench/build.rs` in the binary crate; a leaf `bench-data` crate | `bench/build.rs`. No new crate for three files; only `bench` consumes them. | implementer |
| How do they reach the engine? | Pass values into every call; a process-wide `ReferenceData` set once | `bench_core::embedded::ReferenceData` plus `install()` (OnceLock, first call wins). The `embedded()` accessors keep their signatures, so callers do not change. Ticket 023 adds fields for fixtures, party and effects. | implementer |
| How do tests get the tables? | Embed them in test builds; read from disk | One helper, `embedded::install_from_disk()`. Lib unit tests call it lazily under `cfg(test)`; the integration tests call it directly. | implementer |
| Fixtures, party, spells? | Move now; leave | Left in `bench-core/build.rs`. That is ticket 023. | implementer |
| Missing table at build time | Fail; embed `None` | `None`, as before, so the first generation still works from a binary built without it. | implementer |
| Verify doctor | Leave; add `bench/build.rs` to the newer-than-binary scan | Added, so the check stays true. | implementer |

Result: touching `data/baseline/curve.json` rebuilds only `bench` (release 10.9 s, test 1.1 s, against about 33 s and 21 s). No numbers move: workspace tests pass (1,153), `baseline status --spells` reports 0 stale rows, `baseline verify --sample 8` passes. ADR 0013 has one added paragraph.

Audit: claude seat, single mode, round 1, APPROVE 8. Declined minors: (1) an uninstalled binary gets no baseline, not a panic. That is the existing "no baseline yet" path, kept on purpose. (2) `Box::leak` in `install_from_disk` runs once under a OnceLock and only tests call it. (3) The ADR change sits in git; the audit diff excluded markdown.
