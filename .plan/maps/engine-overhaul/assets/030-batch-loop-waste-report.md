# 030 batch-loop waste: decision report

| Question | Options | Choice | Who |
|---|---|---|---|
| How to skip log formatting when logging is off | check `enabled` at every call site; take a closure | `Log::line_with(impl FnOnce() -> String)`; converted every `log.line(format!(..))` in `fight` and the legendary loop. Header and RESULT lines already return early when logging is off. | implementer |
| Fixture parse per job | cache parsed block per member id; pass a parsed block through the spec | static `Mutex<BTreeMap<String, StatBlock>>` in `LiftSpec::fixture`, keyed by member id (same key as `embedded::fixture_json`). Smallest change inside the owned lines. | implementer |
| Poisoned cache lock | recover with `into_inner`; `expect` | `expect("fixture cache lock")`, after the audit called silent recovery against the no-silent-fallback rule | council seat, round 1 |
| Two clones of monster and party blocks per fight | remove both | Not done. The first is the `Entrant` build in `fight`, which `encounter::build` takes by value. The second is `add_snapshot` in encounter.rs, outside this ticket's files. Surfaced as a new ticket. | implementer |

Proof: curve, panel and spell-lift tables at `--fights 1 --threads 4` are byte-identical (`cmp`) between the base and new release binaries. Three sample logs from `bench batch ogre --levels 5 --fights 20 --seed 1` are identical (`diff -r`), and the replay of fight 80 equals its log. Curve pass at 1 fight on 1 thread: base 21.1 s, new 21.2 s median, no measurable change (see timings.md). Tests: bench-core `batch::` 65 pass, spell_lift 18 pass.

Audit: single-mode, Claude seat. Round 1 APPROVE 7/10 (below the gate). Round 2 APPROVE 8/10. Minor problems declined: 0. Deslop: the diff is 137 lines, all in new or converted lines with no comments added.
