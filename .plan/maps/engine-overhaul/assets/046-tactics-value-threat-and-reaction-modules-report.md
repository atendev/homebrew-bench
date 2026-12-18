# 046 tactics.rs: value, threat and reaction modules, decision report

Pure move of three `impl Ctx` clusters out of `tactics.rs` into `tactics/value.rs`, `tactics/threat.rs` and `tactics/reaction.rs`. Each file is `use super::*;` plus one `impl<'a> Ctx<'a>` block. Moved methods went from private to `pub(super)`. `tactics.rs` fell from 2,588 to 1,691 lines (+3 `mod` lines).

## Decisions

1. **Where does `rounds_left` go?** The ticket's table put lines 696-855 (threat) first, and `rounds_left` sits inside that range. The ticket's Notes say `value.rs` holds the hot path `bearer_value`, `rider_value`, `rounds_left`, `action_value`. Options: threat.rs (table), value.rs (notes). Chose value.rs, following the Notes, because tickets 035 and 036 tune the hot path there. Made by the implementer. The auditor called it reasonable and minor.
2. **`bearer_value` and `rider_value` stay in `tactics.rs`.** They lie outside the table's valuation range (1863-2187 at 1177f6e), and the ticket says a pure move of the three listed clusters. Moving them is a follow-up (surfaced). Implementer's choice; auditor flagged only as a note.
3. **Line ranges re-found by method name.** Ticket 045 shifted lines by about 69. Ranges: valuation `ability_value`..`nested`; threat `threat`..`breaks_own_concentration` minus `rounds_left`; reaction `step_out_penalty`..`cast_buff_value`. Doc comments travel with their methods.
4. **No new `use` lines.** The children use `use super::*;` like `read.rs`; `cargo check --tests` was warning-free.

## Verification

- Sorted-line diff of old `tactics.rs` against the concatenated new files (visibility stripped): only 3 impl headers, 3 `use super::*;`, 3 closing braces, 3 `mod` lines and one blank line differ.
- `cargo test -p bench-core --lib tactics`: 183 passed; `tests.rs` untouched.
- `bench baseline verify --sample 15` on curve, panel and spells with the release binary: 15 of 15 rows reproduced each. No regen.

## Audit

Council single-mode (Claude seat only; gemini and gpt out of quota). Round 1: APPROVE, 9/10. Minor problems declined: 1 (the `rounds_left` placement note, recorded above).
