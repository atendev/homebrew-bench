# 185 decision report

| # | Question | Options | Choice | Who |
|---|---|---|---|---|
| 1 | Where to refuse | `deny_unknown_fields` on `Damage` only; also on the `damage` effect | Both. The effect's object is the event's first damage entry, so a typo there was dropped too | main thread |
| 2 | How, given serde cannot combine `deny_unknown_fields` with `flatten` | flat copy struct in a manual `Deserialize`; read into a JSON map and split off `plus` | Flat copy. A map read would silently accept duplicate keys | main thread |
| 3 | Schema | leave; `#[schemars(deny_unknown_fields)]` | Set it, so `bench schema spell` agrees with the parser | main thread |
| 4 | Version | bump; keep | 0.1.101. Parse strictness only: no vintage step, no epoch, `baseline status` 0 stale rows, so no regen | main thread |

Audit: APPROVE, round 1, auto (single): claude 8, gemini skipped (weekly quota used up), gpt skipped (17 Copilot credits).

Declined minor (claude): the flat copy repeats `Damage`'s fields. `Damage` is built with a full struct literal there, so a new field is a compile error until added.

Gates skipped: commit question (master brief), CI (master runs it).
