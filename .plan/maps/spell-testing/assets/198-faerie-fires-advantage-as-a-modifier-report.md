# 198 Faerie Fire's Advantage as a modifier: decision report

Built in auto mode, as ticket 189 asked (engine 0.1.134).

## Decisions

| Question | Options | Choice | Who | Reason |
|---|---|---|---|---|
| Which part of the Restrained price | the Advantage term alone; also 0.5 of threat | Advantage term alone | implementer | The 0.5 of threat prices Restrained's Disadvantage, which Faerie Fire does not give. |
| How long it counts | the buff horizon alone; also stop at the dropping hit | both | implementer | Restrained's second round already stops at the hit that drops the target. |
| Target already Restrained or Blinded | take the overlap off; leave it | leave it | implementer | Recorded in ADR 0012 as a known double count. |
| SRD "if the attacker can see it" | agent clause; new sight-conditional modifier | agent clause | implementer | The vocabulary has no sight condition. ADR 0027 treats Blur's sight exception the same way. |
| Epoch | bump `RULES_EPOCH`; none | none | implementer | Only the Faerie Fire entry carries the modifier on an opponent, and its input change stales its row. |
| Version | keep 0.1.133; bump | 0.1.134 | implementer | Planner behaviour changed. |

## Moved rows

1 of 675 spell rows. No curve cell or panel row was stale.

| Row | Casts | Win lift | Change in losing a party member |
|---|---|---|---|
| Faerie Fire (party level 1) | 0 to 1510 | none to -0.015 [-0.047, +0.017] | none to +0.018 [-0.012, +0.049] |

Canary: `bench baseline verify --sample 40 --threads 4` passed, 120 rows.

## Audit

Council round 1: Claude (claude-opus-5-6) APPROVE 8, Gemini (gemini-4-neon) APPROVE 9. GPT skipped: 17 Copilot credits left.

Declined minor problems (Claude seat):

- The Advantage also applies to an attacker that can't see the target: disclosed by the agent clause.
- The term is not reduced on a target that already grants Advantage: accepted in ADR 0012.

The third, that the canary had no result yet, was settled by its pass.
