# 018 First incremental regen turns main green: decision report

## Result

`data/baseline/spell-lift.json` is current: `bench baseline status --spells` reports 0 stale of 6,820 curve rows, 0 stale of 453 spell rows, and the panel current. `nice -n 19 cargo test --no-fail-fast` passes 1,142 tests, 0 failures, including `committed_spell_baseline_is_current_and_covers_every_srd_spell_row` and `baseline_check_with_spells_compares_the_embedded_spell_table`, unchanged. No `--full` run. No code change. Only `data/baseline/spell-lift.json` changed under `data/`.

## Numbers

| Item | Count |
| --- | --- |
| Rows adopted (stamped, not fought) | 445 (114 spells) |
| Rows re-run | 8 (holy-aura 1, spirit-guardians 7) |
| Rows reused by the generator | 445 of 453 |
| Probe fights | 2 per panel member, 453 rows, both binaries (about 10,900 fights each) |
| Regen fights | 8 rows at about 1,200 fights a row, about 9,600 |
| Canary fights | 24,000 + 26,400 + 4,000 |
| Wall time | old build 40 s, probe 32 s + 18 s, regen 26 s (plus a 46 s release build), canaries about 160 s, tests 4 min 21 s |

## Decisions

1. **Last spell-table regen.** Question: which commit? Options: 7b0bfff, a later one. Choice: 7b0bfff (policy v18, engine 0.1.85). `git log` shows the later commit 2ced424 only added fingerprints to the file. Made by the implementer.
2. **What changed since 7b0bfff.** `git diff 7b0bfff HEAD -- data` shows one data edit: `bearer: self` on two `timed_modifier` effects of holy-aura. So the only spell whose entry changed is holy-aura. Code changes since (ticket 131 zone credit, others) are covered by the probe.
2b. **Mechanical exposure walk (ADR 0033: rows whose fights can exercise a changed rule are regenerated, never adopted).** The rule changes in the tree diff `git diff 7b0bfff HEAD` outside the regen tooling are: zone credit (`batch.rs` `tally_casts`, ticket 131), holy-aura bearer (`effects.json`, ticket 130), and the fight-setup refactor `encounter::setup` (24c0b1c). The rest of the tree diff was read and holds no rule change: `live.rs` (the setup code moved out to `encounter::setup`), `spell_report.rs` (row status plumbing), `spell.rs` (a test expectation for the holy-aura fix), `calibration.rs` and the regen tooling. The refactor is not proven neutral by reading alone; its evidence is the probe, which compared row numbers bit for bit on 453 rows (24 fights each, same seeds). That probe is a thin detector: it ran 2 fights per panel member where the table runs 100. `data/srd` fixtures, party and policy are unchanged. Walk, all by command:
   - Zone credit fires only on a `zone` event. The only entry with a zone effect in `effects.json` is spirit-guardians (`jq` over every entry for "zone"); `effects.json` is the only source of runtime effects (`Effect::Zone` comes from it alone), so the SRD spell text file cannot emit one. The only monster that casts spirit-guardians is the Priest (`python3` over `5e-SRD-Monsters.json`), and the Priest is a member of no panel level (`jq` over `spell-panel.json` singles and groups). The party data names no zone spell. So a lift row's fights emit a zone event only when the tested spell is spirit-guardians. Exposed rows: the 7 spirit-guardians rows. Regenerated.
   - Holy-aura bearer: holy-aura is cast by no SRD monster (`python3`) and by no party member; the spell closure in each row fingerprint already marks exactly the 1 holy-aura row stale. Exposed: that 1 row. Regenerated.
   - Every other row has no exposure to a changed rule, and the probe found it bit-identical, so it is adopted. A row whose exposure could not be determined would have been regenerated; none was left undetermined.
   - Commit 8526726 (`ControlCache`, one control run per generator run) was read: the key is party level, control spell level, member, shape, seed, fights and max rounds. A control fight never reads the tested spell, and every spell in one generator run shares party, panel, lighting and assumptions (the cache's documented validity), so no key input is missing. The probe ran on the current binary with the cache, and its 446 identical rows back that.
   - Replay of the walk: `jq -r 'to_entries[]|select(.value|tostring|test("zone";"i"))|.key' data/spells/effects.json` prints only `spirit-guardians`. `python3` over `data/srd/2024/5e-SRD-Monsters.json` for the strings `spirit-guardians` and `holy-aura` prints `priest` and nothing. `jq '[.levels[].single[].id,.levels[].group[].id]|unique|index("priest")' data/baseline/spell-panel.json` prints `null`. `bench baseline status --spells` after the stamps lists exactly 8 stale rows: holy-aura 1, spirit-guardians 7.
3. **Differential probe.** Built 7b0bfff with `git archive` into a scratch folder (40 s), ran `generate --spells --fights 2 --threads 4 --out` with the old and the current binary, and compared every row (453 each) by spell, party level and cast level, ignoring `fingerprint` and `provenance`. Result: 446 rows bit-identical, 7 moved, all of spirit-guardians (the zone spell ticket 131 changed). Far from "most rows moved", so no stop. Made by the implementer.
4. **Adopt by whole spell, with no new code.** The ticket suggests adding per-row stamping. Options: add a row selector to `stamp-spells`, or stamp whole spells. The moved set is whole spells (spirit-guardians 7 of 7 rows, holy-aura 1 of 1), so `stamp-spells --lift <id>` for the other 114 spells does the job and leaves the two spells unstamped. Chose whole spells: no code, no new surface. `spell_report::reads_like` reads peer spells' headline rows at other levels, but it only builds a report from them and feeds no row's fingerprint, so no cross-level stamping is needed. The peers it reads are all current after the regen. Made by the implementer.
5. **Regenerate.** `scripts/regen.sh generate --spells` printed "445 rows reused from the committed table, 8 ran", exactly the 8 stale rows, matching the ticket's expectation. This is the original wording of ticket 016's check: an unchanged repo runs zero fights once the rows carry stamps. Regen against the committed file, so `--out` was not needed.
6. **Regeneration evidence.** holy-aura's regenerated row equals the old numbers at the table's 100 fights per panel member (about 1,200 fights a row over the 12 panel members); its fingerprint changed, so it had to re-run. spirit-guardians' 7 rows moved, as the probe showed. Semantic diff of the committed file against HEAD, ignoring stamps: spirit-guardians 7 rows, nothing else.
7. **Panel and curve.** Both were already current (`status` shows the panel current, curve 0 stale). The ticket's panel note needs no `--full` and no regen here: the panel's fingerprints were stamped by ticket 014 and no panel member changed.
8. **Canary.** `verify --table spells --sample 20 --seed 1801`: 20 rows, 24,000 fights, no row moved. A targeted canary, picked by hand from the zone and area spells and only a detector (rows with no cast, such as the unmeasured wall rows, re-run their fights and must still match bit for bit; the fight count is `verify`'s own): all 22 adopted rows of the zone-like spells darkness, fire-storm, hypnotic-pattern, ice-storm, sleep, sunbeam, wall-of-fire, wall-of-ice, web: 26,400 fights, no row moved. `verify --table curve --sample 40 --seed 1802`: 40 rows, 4,000 fights, no row moved. Per ADR 0033 the canary is only a detector, never the adoption evidence: that is the walk in 2b and the probe in 3. A clean pass found no sign that the walk missed a row.
9. **Version hold.** Lifted. The crate version is no longer in any fingerprint (ADR 0033, tickets 012 to 014), `status` is current at 0.1.86, and a version bump is free from here.

## Audit

Two seats (claude haiku, gemini; gpt had 18 Copilot credits). Round 1: claude DISAPPROVE 6, gemini DISAPPROVE 6, both for relying on the 2-fight probe without an exposure walk; fixed by Decision 2b. Round 2: claude APPROVE 7 (3 minor, fixed in the wording); gemini failed on quota (resets in about 89 h), failed again on retry. Round 3: claude APPROVE 8 (1 minor: probe is a thin detector, now said). Gemini never re-checked, so the gate is not open: STOPPED.

## Declined minor problems

None yet.
