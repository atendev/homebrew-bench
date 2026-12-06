# Spell lift report: decisions (ticket 017)

All by the main thread unless noted. Council audit: APPROVE in round 1 (full, three seats): claude 8, gemini 9, gpt 9.

- Module: new `bench-core/src/spell_report.rs` owns placement, staleness and the text report. `Row` gains `placement`, skipped when None, so the committed table's shape is unchanged.
- `LiftSpec.baseline` carries the table, as `BatchSpec.baseline` does. `spell_baseline::generate` passes None.
- Peers: SRD spells of the tested spell's level with a row at the same party level and cast level, the tested spell excluded. Only measured rows count; never_cast and not_measured peers are counted separately.
- Thin data: fewer than three measured peers. No percentile, no range, no "reads like"; neighbours still named.
- Percentile: mid-rank by mean lift (lower count plus half the equal count, over measured peers).
- Level with: 95% intervals overlap, touching included (ADR 0020).
- Neighbours: up to two nearest by mean lift on each side, listed highest first. Above/level/below counts over all peers are reported too.
- Outside own range: every measured same-level peer reads below it (or every one above). A spell level with the strongest peer is not outside.
- "Reads like level K": headline and cantrip rows only (an upcast row is not the spell at its own level). Search away from the own level, nearest first, among levels 1 to 9 with three or more measured headline peers (party 2K-1) for one the spell is not outside. Compares across panels, which the text must say.
- Stale: `SpellBaseline::stale_reasons` plus differing max rounds, lighting, and non-`spells.` non-`policy.` assumptions. Placement still shown, with a warning. No table: warning, no placement.
- Homebrew: report carries `homebrew_spells` and clause `findings` through helpers shared with the monster batch.
- Text report: `spell_report::render_text`, written to `report.txt` and returned as `text` and `text_path`; `lift.json` keeps the structured fields only. Lift shown in percentage points.
- "Reads like" basis: a cantrip row at party level 1 matched to level 1 shares the party level and panel, so the text says that instead of "different".
- Commit trailer: the user chose "Reword the copy". Moving the ref of `-2` onto re-created commits was denied by the auto mode classifier, so they were cherry-picked onto the new branch `-3`, which moves no existing ref.
- Code review (two sonnet reviewers), fixed: "No other level holds it" was false for a one-direction search, so the line now says "No higher level" or "No lower level" (search stays one-directional, because lifts are not monotonic across levels and a strong level 5 spell reading like level 1 would mislead). A mean past the printed SRD range whose interval still overlaps a spell now says why it is not outside. Cheap cleanups: measured-peer struct, shared `headline_party_level`, `level_label`, `Relation::word`, `BaselineUse::is_stale`, band text from `spell_panel::BAND`, private-fn comments removed, CONTEXT.md thin data now says measured.
- Code review, declined: "reads like" on upcast rows (an upcast row is not the spell at its own level); a two-variant side type for `outside` (not worth the churn).
- Thin data counts measured SRD spells where the ticket says modeled: a never_cast or not_measured spell has no lift to rank against.
- Council minor, declined (claude only): measured versus modeled wording. Documented deviation, reason above.
- Council minor, declined (claude only): CHANGELOG shortens the "reads like" condition. Wording only; ADR 0020 states it in full.
- Council minor, declined (claude only): percentile can sit beside "0 read below it". Each line names its basis (mean lift, interval overlap).
- Verification: 654 tests pass, 1 ignored. Curve, spell panel and spell lift table regenerated at 0.1.48; `engine_version` is the only difference and `baseline check --spells` is current. The `shape` unused warning in spell_lift.rs predates this ticket.
- The first attempt at curve regeneration in this thread was cut off with the session and wrote nothing; it was rerun detached.
- Real runs of `batch --test-spell` wrote their reports to the tool's default folder under `~/.bench/reports/`.
