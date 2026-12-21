# 104 Refuse a summon inside a zone at load: decision report

## Decisions
1. **Where the refusal lives.** Question: loader or spell validation? Options: `Spell::check_summons` in spell.rs, or `Effect::check_summons` in effect.rs. Choice (implementer): `Effect::check_summons` gets a `Zone` arm that errors when the inner effect `holds_summon()`. It sits on the existing walker, so it covers a summon nested at any depth inside the zone, and `spell.rs` is untouched (parallel tickets 044 and 065 edit nearby code). `Spell::check_summons` already wraps the error as `spell <id>: ...`, so the message names the spell.
2. **Error text.** "a summon may not sit inside a zone: it would fire once per member's own firing, so the count would follow the roster, not the cast."
3. **Pinning test.** Question: keep the two 101 tests? Choice (implementer): `zone_summon.rs` now holds three refusal tests (direct summon names the spell; a summon nested in an area inside the zone is refused; a zone with a damage effect still loads). The 101 concentration-tag test cannot run, since a zone summon can no longer be loaded; tagging stays unit-tested in `engine/tests/summon.rs`. The `effect.rs` unit test `a_zones_inner_summon_and_condition_are_seen_like_an_areas` now asserts the refusal reason.
4. **Engine tag code in `zone::register`.** Left in place: harmless, covered by the summon.rs unit test, and removing it is a separate cleanup.
5. **ADR 0026.** One added sentence in "Where a summon may sit" (via `domain-modeling`): the loader refuses a summon inside a `zone`, why, and that the error names the spell. No new ADR, no CONTEXT.md term.
6. **Epoch and regen.** Proven none needed: a scan of `data/**/*.json` (baseline files excluded) found no `summon` under a `zone`; `bench baseline status` and `--spells` report 0 stale rows. `RULES_EPOCH` unchanged, no baseline file touched.

## Checks
`cargo test --workspace` passes (bench-core lib 1140 passed, 0 failed).

## Audit
Two-seat council (claude, gemini; gpt skipped, Copilot credits 17), round 1: APPROVE. claude 8, gemini 8. Declined minor problems: (a) dead zone-tag path and its unit test stay (claude): the 101 fix is harmless and out of this ticket's files; (b) the nested-in-area test wraps with an `area` that `check_zones` also forbids (gemini): the loader runs `check_summons` first, and the test's point is the recursive check.

## Surfaced
None.
