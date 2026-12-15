# 098 Build sealed-off enclosures: decision report

Scope: the `seal` effect and everything around it from ticket 082's build list (engine, planner legality, batch results, live refusals, loader, ADR 0029, CONTEXT.md, CHANGELOG, engine 0.1.82). Planner valuation of a seal and the three entries are tickets 099 and later.

| Question | Options | Choice | Made by |
|---|---|---|---|
| Where does "across a seal" live? | one predicate, or a check per path | one predicate `seal::across(a, b)` (different enclosure id; outside is one shared place) called from every path | implementer |
| Seal lifetime | track by effect instances, or an enclosure instance per cast | `state.seals`: one `SealInstance` per cast, mirroring `ZoneInstance` (concentration, rounds, by_source) | implementer |
| Win by seal | per-side "all sealed" or per-pair | every standing non-summon pair across a seal ends the fight; side with a creature outside every enclosure wins (`won_by_seal`); neither free = `Outcome::Draw`; a shared enclosure keeps the fight on | implementer |
| Draw vs stalemate | reuse Stalemate | new `Outcome::Draw`, separate result line, not a party win, counts no win/loss | implementer |
| `hit_window` gating | gate it | not gated: the opening attack is already refused across a seal | implementer |
| Live `Override` | gate it | ungated, DM authority; stated in ADR 0029 | implementer |
| Planner | filter opponents only, or allies too | `opponents()` and `allies()` both drop across-seal creatures; seal valuation left to its ticket | implementer |
| Loader placement | permit anywhere | top level or under on_hit/on_failure/area; refuse in delayed, a zone or on_end; duration only rounds/minutes/hours/days; no-duration needs concentration | implementer |
| Baselines | regenerate | no regen (no shipped entry; code is a no-op with no seals); `engine_version` strings edited to 0.1.82 so the embedded-baseline CLI tests pass | master directive, implementer |
| ADR number | 0028 | 0029 (086 takes 0028); stale "ADR 0028" doc comments fixed | master directive |

Tests: 961 lib tests and the 40 CLI tests pass (`nice -n 19 cargo test --workspace`; lib 961, bench cli 40). Seal behavior tests are in `engine/tests/seal.rs` (18) plus live, batch (4), tactics (1) and spell loader (1).

Audit: see the council result below.
