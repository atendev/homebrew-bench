# Ticket 045 decision report

| Decision | Options | Choice | By | Audit |
|---|---|---|---|---|
| Where test helper fns and consts live | keep each beside its first user (cross-file `pub(super)` imports); hoist all into `tactics/tests.rs` | Hoist all 95 helper fns and consts into `tests.rs`; topic files hold only `#[test]` fns and use `use super::*` | implementer | approved |
| Topic split of 183 tests | one file; split by contiguous topic ranges | 13 topic files cut at contiguous boundaries, each 100-400 lines | implementer | approved |
| Constants home | `pub use` re-export; update callers | `mod constants; pub use constants::*;` so `tactics::PolicyConstants` and friends keep their paths | implementer | approved |
| Read helper visibility | `pub(super)`; move `Ctx` fields | `pub(super) fn`, `use super::*;` in `read.rs`; `Ctx`, `Value`, `Footing`, `BuffOutlook` stay in the root, so no field changed | implementer | approved |
| `zone_repick` | move with helpers; keep in root | Kept in root: it is a pub entry point that builds `Ctx` | implementer | approved |
| Root size | push for 2,500 or fewer; stop at the table | Stop at the table's three clusters: 2,588 lines | implementer, rebutted against council | seat raised it blocking in round 1, accepted in round 2, round 3 none |

Council (single-mode, claude seat on haiku, gemini and gpt skipped): round 1 DISAPPROVE 7 (root line count), round 2 APPROVE 7 (below the 8 gate; minor: no pre-change pass count), round 3 APPROVE 8, no problems. Fixed: recorded the HEAD `#[test]` count (1060 = 1060). Declined: none.

Verification: sorted names of 183 tactics tests identical; lib run 1060 passed; multiset diff of trimmed lines shows only `pub(super)`, `mod`, `use`; `bench baseline status` and `--spells` 0 stale; no other run was writing data/baseline (only defunct regen.sh processes). Skipped gates: no CI run, no PR (master runs CI). `deslop` found nothing to remove in a move-only diff. `scripts/slow-tests.sh` not run: no test body changed.
