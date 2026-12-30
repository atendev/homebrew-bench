# Build pre-cast summons: decision report

Ticket: [251](../tickets/251-build-pre-cast-summons.md). The rules come from [202](../tickets/202-pre-cast-summons.md); these are the choices left to the build.

## Decisions

| Question | Options | Choice | Who |
| --- | --- | --- | --- |
| How the engine knows a summon is pre-cast | a flag on the state; a field on the effect | a serde-skipped `Summon.pre_cast`, set in `pre_cast_spell` on top-level summons only, so auras rise at the right range | main thread |
| Summon in a modifier's `on_turn_start` | allow; refuse | refuse, since 202 allows only a carried modifier's end | main thread |
| Summon at the end of a modifier that does not carry | allow; refuse | refuse, since it would be dropped | main thread |
| New rules vintage name | | `PreCastSummons` | main thread |
| Version | none; patch | 0.1.139, as each engine change has done | main thread |

## Audit

Round 1: claude (claude-opus-5-6) 8 APPROVE. Gemini skipped (5h quota 7% left), GPT skipped (17 Copilot credits). Verdict: APPROVE.

- Minor, fixed: ADR 0022 did not name a `cast_level` summon formula as an upcast rule.

Declined: none.

Gates skipped: none.
