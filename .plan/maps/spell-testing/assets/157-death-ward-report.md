# 157 Death Ward: decision report

Mode: auto. The main thread wrote each question and recommendation. A Sonnet grilling subagent answered in two rounds. The resolution is in the [ticket](../tickets/157-death-ward.md).

| # | Question | Options | Choice | Who |
| --- | --- | --- | --- | --- |
| 1 | Shape | `death_ward` modifier target; new effect; general Hit Point floor | Modifier target | recommendation, accepted |
| 2 | What it catches | Damage only; damage, `drop_to_zero` and `dies` | All three. `dies` changes nothing, the others leave 1. Not `vanishes` | recommendation, accepted |
| 3 | A creature already at 0 | Ward ignores it; ward stops `dies` only | Stops `dies` only | recommendation, accepted |
| 4 | Order | Before or after the damage hooks | Before, so concentration rolls its save and a summon stays | recommendation, accepted |
| 5 | Two wards | One event spends one or all | One | recommendation, accepted |
| 6 | Load rules | Free; `none` only and no `ends_on_damage` | Refuse both, with the reason in the error | recommendation, accepted; the reason in the error is the subagent's |
| 7 | Batch price | One hit with a cutoff; smooth chance; twice the bearer's threat; unpriced | One hit with a cutoff | recommendation, accepted. The subagent first asked for a target stability check and dropped it: a cast is one-shot |
| 8 | Ties | Caster then id; threat first | Threat first, only for abilities that hold a ward | subagent chose threat; main thread limited it to wards |
| 9 | Bearer already warded by another source | Priced; 0 | 0 | subagent raised it, main thread widened it to any source |
| 10 | Kill bonus against a warded creature | Leave; drop it for one-event plans | Drop it for one-event plans, Multiattack stays a known limit | subagent, over the recommendation to leave it |
| 11 | `dies` and `drop_to_zero` against a ward | 0 and Hit Points minus 1; unchanged | 0 and Hit Points minus 1 | recommendation, accepted |
| 12 | Undead Fortitude, Relentless Endurance | Model; clause, ward first | Clause, ward first | subagent raised it |
| 13 | Healing at 1 Hit Point | Damping; none | None | subagent raised it |
| 14 | Monster casters | Same price; none | Same price | subagent raised it |
| 15 | Versions | Epoch or vintage step; none | None, as ADR 0005 records for the band and `drop_to_zero` builds | subagent flagged it, precedent checked, flag withdrawn |
| 16 | Tickets | One build; split | One build | recommendation, accepted |
| 17 | Records | Glossary; new ADR | Glossary term now, bullets in ADR 0005 and 0012 at build | recommendation, accepted |

Evidence read: `bench-core/src/engine/damage.rs`, `engine/hooks.rs`, `engine/summoned.rs:204`, `engine/concentration.rs:104`, `encounter.rs:713`, `tactics/value.rs`, `tactics/heal.rs`, `tactics/buff.rs`, `tactics/reaction.rs:64`. The current lift row for Death Ward is `never_cast`.

No engine code changed and no fight was run, so the price is a design choice that the build's rows will test.

## Audit

Council in auto mode, two seats. `gpt` was skipped in both rounds: Copilot had 17 credits left.

| Round | claude (haiku) | gemini (gemini-4-neon) | Problems |
| --- | --- | --- | --- |
| 1 | APPROVE 8 | APPROVE 8 | No blocking. Three minor from gemini, all fixed; one minor from claude, rebutted |
| 2 | APPROVE 8 | APPROVE 9 | No blocking. One minor from claude, declined |

Fixed after round 1: the massive damage wording, the "Active creature" framing above `dies`, and the price cutoff, which now uses the modifier's own `horizon`.

Declined: claude did not re-run the check that the healer has the spell at levels 7 to 20. The main thread did: `death-ward` is in `standard-healer-07.json` through `standard-healer-20.json`, 14 files. Its only lift row (`data/baseline/spell-lift.json:6103`) is `never_cast`.

## Gates skipped

Auto mode: no user interview and no commit question. The master runs CI and merges.
