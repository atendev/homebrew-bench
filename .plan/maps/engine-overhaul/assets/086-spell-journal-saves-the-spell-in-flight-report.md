# 086 Spell journal saves the spell in flight: decision report

| Question | Options | Choice | By |
| --- | --- | --- | --- |
| Journal unit for a spell pass | whole spell (as before); one line per finished row; one line per panel-member job | per job (`spell/<id>/job/<n>`, a `Paired` result). A row is built from several jobs and only exists once they all land, so the job is the smallest unit the pool finishes. | main thread |
| Keep the per-spell line too | keep both; job lines only | job lines only: a finished spell reloads every job and rebuilds its rows without a fight, so a second line was redundant. | main thread |
| Storing `Paired` | enable serde `rc`; wire struct | wire struct (`PairedStored`) with `serde(from, into)`: no new feature flag. `FightRecord` gained `Deserialize`, `Paired` `Clone`. | implementer |
| Stored controls after a resume | rebuild from the cache only; adopt the journaled control | The test failed here first: a restored job never asked the `ControlCache`, so the controls table lost rows. `ControlCache::adopt` registers the journaled control, so the key counts as asked and nothing is simulated twice. | implementer (found by the test) |
| Test shape | kill a process; truncate the journal | truncate the journal of a full one-spell pass to half its lines, resume, count the jobs run again, compare the table byte for byte with an uninterrupted run. Small: well under 10 s. | main thread |
| Docs | | `features/baselines.md` stop-and-resume line and the verification skill's journal sentence say jobs are saved as they finish; `N rows reused` counts jobs on a spell pass. | implementer |

Audit: single-mode Claude seat, round 1, APPROVE 8.
Declined minors: (1) rows/jobs wording: the doc quotes the stderr line, which prints "rows"; (2) no assert on adopt counts: the byte-identical table and the jobs-run count cover it.
Evidence: `cargo test --workspace` passes (1060 lib tests); `scripts/slow-tests.sh` lists no test over 10 s. Moves no numbers, no regen. Files outside the brief's ownership touched: `bench-core/src/spell_lift.rs` (serde on `Paired`/`FightRecord`, `ControlCache::adopt`).
