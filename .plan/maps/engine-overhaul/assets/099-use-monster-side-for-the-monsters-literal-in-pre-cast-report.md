# 099 decision report
- Decision: replace the `"monsters"` literal at pre_cast.rs:438 (inside the test module) with `crate::batch::MONSTER_SIDE`. Made by implementer; one-line change, no alternatives worth weighing.
- Other `"monsters"` literals in bench-core (left alone, out of scope): encounter.rs:978 (display-name match arm), and test fixtures in tactics/tests*.rs, live/tests*.rs.
- Audit: single-seat review of a one-line diff, no problems. Council not dispatched (ticket is a one-literal change).
- Tests: `cargo test --workspace --quiet`, 1218 pass, 0 fail. No outcome change, no regen.
