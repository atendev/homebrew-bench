# Spell lift report: decisions (draft, ticket 017)

All by the main thread unless noted. Not yet audited.

- Module: new `bench-core/src/spell_report.rs` owns placement, staleness and (still to write) the text report. `Row` gains `placement`, skipped when None, so the committed table's shape is unchanged.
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
