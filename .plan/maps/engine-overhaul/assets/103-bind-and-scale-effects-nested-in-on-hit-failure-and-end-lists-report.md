# 103 report: bind and scale effects nested in on_hit, on_failure and on_end lists

Done: `bind_in_place`, `add_dice` and `add_modifier` now walk `children_mut()`, so a nested effect gets the cast's DC, attack bonus, cantrip dice and upcast. Saves older than the new `NestedBinding` rules vintage keep the old walk.

## Decisions

1. **RULES_EPOCH stays 2** (implementer). The ticket and brief assumed it was 1. Ticket 112 had already taken 2, and the committed tables are stamped 2. No batch row can move here, so no bump and no rebuild are needed for this ticket. If another ticket in this batch needs a bump to force a rebuild, the next value is 3; writing 2 stales nothing.
2. **Add a `NestedBinding` rules vintage step** (implementer; AGENTS.md and ADR 0035). A homebrew spell in a live save could now resolve differently.
3. **Bands and choose_one are covered too** (implementer), because `children_mut` includes them.
4. **Every node with matching dice grows** (ticket's instruction). `add_dice` errors only when no node grows.
5. **Nine pins flipped**, one more than the ticket counted (a summon in a hit list, in `summon.rs`). The catalog guard is deleted: it existed to fail when a spell nested something unbound, and nesting is now bound.

## Evidence

- A temporary, uncommitted test compared every catalog spell (117) at every cast level (651 casts) under the old and new vintage, immediate and delayed effects: no differences.
- `bench baseline status`: current, 0 stale rows. `bench baseline verify --sample 40 --threads 4`: 120 rows verified, ok.
- `cargo test --no-fail-fast`: 1283 passed, 0 failed, 6 ignored.
- `scripts/slow-tests.sh`: one test over 10 s, the existing `row_fingerprint` per-feature epoch test (15.9 s). Nothing new.

## Audit

COUNCIL APPROVE, round 2: claude 8, gemini 8, gpt skipped (Copilot credits 17, at or under 20).
Round 1: claude 7 (blocking: the no-row-moves claim rested on a sample), answered by the exhaustive comparison above. Gemini 8.

Declined minors:
- Gemini: a typed `extra_dice` rule can grow a nested node of another damage type with the same die size (top-level already falls back to the first entry). No catalog spell is affected. Surfaced as a ticket.
- Claude: the load check now accepts a rule that only nested dice satisfy. Intended; `upcast_dice_and_modifier_enter_nested_lists` covers `add_dice` succeeding that way.
- Claude: no permanent catalog guard (see decision 5).
- Claude: test output was not in the brief (it is above).

Gate used: the wayfinder-master brief (commit every time, no CI from this child).
