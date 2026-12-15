# 092 Batch policy for summons: decision report

| Decision | Options | Choice | By | Verdict |
|---|---|---|---|---|
| Value of the command Bonus Action | flat constant; damage of commanded summons vs Dodge | damage its uncommanded summons deal if commanded (each summon's best Action plan on a fresh turn); Dodge = 0 | implementer, per ticket | approved |
| Value of a summon cast | per-summon damage x count x horizon; also soak/control | damage only, one summon per effect x count (max 10) x weighted rounds; soak/control unvalued (recorded in ADR 0012) | ticket text | approved |
| Dismissal | ignore; subtract from score | subtract commanded per-round value x weighted rounds as negative survival; same-spell recast nets zero and is barred | implementer | approved |
| Dodge in batch | no-op fallback; real Dodge | real logged Dodge for uncommanded bonus_action summons | implementer | approved |
| Baselines | regenerate; move version fields | `policy_version` 13->14 and the derived `policy` hash only (hash from `tactics::fingerprint`); no regen | ticket Notes | approved |
| Engine version bump | bump; none | none: batch policy only; avoids collisions with 079/111 | implementer | approved |
| Gemini seat | wait; cancel | cancelled after 10 minutes, Claude seat alone | master instruction | n/a |

Audit: round 1 claude 7 DISAPPROVE (blocking: command plan untested through take_turn; minor: baselines not in diff, ADR said DECISION line). Fixed with a take_turn test and ADR wording; baseline claim rebutted with the exact changed lines. Round 2 claude 9 APPROVE. Minor problems declined: 0. GPT seat skipped (Copilot credits 18).
