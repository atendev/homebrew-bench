---
id: 018
title: First incremental regen turns main green
type: task
mode: AFK
status: closed
blocked_by: [011, 015, 017]
---

## Question

`main` is red because `data/baseline/spell-lift.json` is stale: it records engine 0.1.85 and the effects hash from before the holy-aura fix. Turn it green by regenerating only the rows that really changed. This is the ticket that turns `main` green. It runs no full regen.

## Done when

- [x] `bench baseline status --spells` reports zero stale rows in all three tables.
- [x] `nice -n 19 cargo test --no-fail-fast` has zero failures. The two formerly red tests pass without being weakened.
- [x] No `--full` run happened. The report records the rows adopted, the rows re-run, the fights run, the wall time, and the canary samples with their results.
- [x] The commit changes `data/baseline/spell-lift.json` and the report, and nothing else under `data/`.
- [x] The version hold in the map's Notes is lifted in the Resolution.

## Notes

- Skills: `verify-homebrew-bench`, `homebrew-bench`. One heavy job at a time.
- Sources: the brief for this map, Q1 ("the two red tests need a real regen"), A1 (backfill). The differential probe is added by the merge agent. Follow ADR 0033's adoption rule where it differs.
- From [Lift rows and control runs carry fingerprints](014-lift-rows-and-control-runs-carry-fingerprints.md): `stamp-spells --lift` stamps by whole spell. Add stamping of individual rows by party and cast level. Include the cross-level headline rows that `spell_report::reads_like` reads when a spell falls outside its own level's range in the rows a placement reads (`reads` in `spell_lift.rs`).
- Steps:
  1. Find the commit that last regenerated the spell table. The audit names 7b0bfff (policy v18, engine 0.1.85); confirm with `git log --oneline -- data/baseline/spell-lift.json`. Later commits on that file only edited stamps.
  2. Build that commit in a scratch folder: `git archive <sha>` into scratch, with its own target dir (about 43 s).
  3. Differential probe: run `baseline generate --spells --fights 2 --threads 4 --out <scratch>` with the old binary and with the current one. Diff the rows by spell, party level and cast level. About 2 to 3 CPU-min each.
  4. Adopt: a row that is identical in the probe, and whose spell entry did not change since that commit, is stamped from current inputs with the dev-only command from ticket 014.
  5. Regenerate: `scripts/regen.sh generate --spells`. Only the rows still stale run. Expected: holy-aura's rows (its entry changed) and the rows of zone spells (spell-testing ticket 131 changed their damage and healing credit).
  6. Canary: `bench baseline verify --table spells --sample 20` over the adopted rows, and `--table curve --sample 40`. If a row moved, regenerate it, double the sample and repeat until a pass is clean.
- From [Incremental generation with a full rebuild option](016-incremental-generation-with-a-full-rebuild-option.md): its first done-when line ("zero fights, byte-identical on an unchanged repo") held for the lift table only after `stamp-spells`, because the committed lift rows carry no fingerprints. Check the original wording on a real run after the stamps land. The generators print `N rows reused ... M ran` and `--full` ignores `--out`, so a plain run is incremental.
- From [Panel level currency ignores non-member fixtures](085-panel-level-currency-ignores-non-member-fixtures.md): a panel level is kept when its member fixtures are current, even if a non-member fixture changed. Run the panel with `--full`, or run this ticket after 085 merges.
- If the probe shows most rows moved, stop and report. That would mean a full spell regen, which is the user's call.
- Baseline: regenerates the stale spell rows. The curve and the panel are untouched.

## Scope change from ADR 0033 (ticket 001)

Its differential run is the one adoption procedure for all three tables. Exposure lists come from a mechanical walk, and rows of undetermined exposure are regenerated.

## Resolution

`data/baseline/spell-lift.json` is current: `bench baseline status --spells` shows 0 stale of 6,820 curve rows, 0 of 453 spell rows and a current panel. `cargo test --no-fail-fast`: 1,142 pass, 0 fail, the two formerly red tests unchanged. No `--full` run, no code change; only `spell-lift.json` changed under `data/`.

- **Adopted 445 rows** (114 spells) with `stamp-spells --lift`, whole spells, so no per-row selector was needed. **Re-ran 8 rows**: holy-aura 1 (entry changed; numbers came out the same) and spirit-guardians 7 (zone credit moved all 7). `scripts/regen.sh generate --spells`: "445 rows reused, 8 ran", about 26 s and about 9,600 fights.
- **Evidence.** Differential probe, 7b0bfff against HEAD at 2 fights per member: 446 of 453 rows bit-identical, the 7 moved rows all spirit-guardians. Decision 2b is the mechanical exposure walk: only spirit-guardians has a zone effect, only the Priest casts it and the Priest is in no panel level; holy-aura is cast by no monster or party member; the rest of the tree diff holds no rule change. The probe is a thin detector (2 fights where the table runs 100), and the report says so.
- **Canaries**, all clean: spells sample 20 rows (24,000 fights), 22 hand-picked zone and area rows (26,400 fights), curve sample 40 rows (4,000 fights).
- **Audit.** Single-mode council. Claude seat APPROVE 8 at round 5. Gemini's last verdict is DISAPPROVE 6 from round 1 and was never re-checked (quota); gpt skipped (credits). One minor declined. Report: [018 report](../assets/018-first-incremental-regen-turns-main-green-report.md).
- **Version hold lifted.** The crate version is in no fingerprint (ADR 0033, tickets 012 to 014), so a bump stales nothing from here on. The map's Notes hold ("Keep version at 0.1.86 until 018 closes") ends with this ticket.

Timing: wall 28m, active 26m, user 0s, wait 1m, blocked 0s | implement 21m, audit 7m (4 rounds) | tools 85 (10 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 148k | cost $2.35 sonnet-5-5 + $0.03 haiku-5-5
