# Decision report: Model the monsters' Charmed effects

Ticket: [275](../tickets/275-model-the-monsters-charmed-effects.md). Super-auto.

| Question | Options | Choice | Who |
|---|---|---|---|
| "Until the start of its next turn" (Sprite, Pirate) | `rounds: 1`; a new duration | `rounds: 1`, no engine change | implementer |
| Harpy's repeat save on damage | `on_damage`; agent clause | Clause: `on_damage` would also fire on the harpy's own damage | implementer |
| Vampire's Charm | cast `charm-person`; hand-written save | Cast the spell | implementer |
| Mist-form Charm | keep the cast; leave unmodeled | Leave unmodeled: mist can't take actions, so no Bonus Action | council (Claude), accepted |
| Pirate's 30-foot range | agent clause; name in the answer | Answer only, as other ranged saves carry no clause | implementer |
| "Target is unaware" | leave out; add clause | Add clause | council (Claude), accepted |

## Audit

Council APPROVE in round 2. Claude (claude-opus-5-6) 8, GPT (Copilot default model, reply gave no model ID, so its company is unconfirmed) 10. Gemini skipped: weekly quota used up. Round 1 found one blocking problem (mist form), fixed and re-checked. Both minor problems fixed; none declined.

## Skipped (super-auto)

`code-review` (ask-first skill). No command was held.
