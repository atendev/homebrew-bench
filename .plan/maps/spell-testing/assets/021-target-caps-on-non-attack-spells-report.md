# Decision report: Target caps on non-attack spells (021)

Auto mode. The main thread wrote the questions and recommendations from code facts. A sonnet grilling subagent decided each one over three rounds. The council audited.

## Facts the questions rest on

- Only Attack and Area carry `target_count`. The engine truncates extra ids on them. Every other effect resolves against every id passed (`engine.rs` resolve_effect).
- `extra_targets` (`add_targets`) only touches Attack and Area. Nine SRD entries carry it on another effect, so it is documentary: bane, bless, charm-person, command, hold-person, invisibility, charm-monster, hold-monster, chain-lightning.
- Live `check_action_targets` uses `TargetCount::of`, so open effects read "1 or more". Live Bane accepts ten ids.
- Batch tactics pass one id for every non-area plan (modifier, heal and single-target plans). Batch never exceeds a cap, and it under-targets Bless, Bane and Mass Healing Word.
- Magic Missile is three Damage effects, each applied to every id, so three ids deal nine darts.
- Fireball, lightning-bolt, shatter and burning-hands are plain saves with no Area, so batch reads them as single-target. Fireball's baseline headline lift is -0.22, and lightning-bolt's is -0.27.
- `spell-lift.json` fingerprints the effects file. `curve.json` does not.

## Decisions

All by the grilling subagent. Every recommendation was accepted.

| # | Question | Options | Choice | Reason |
|---|---|---|---|---|
| Q1 | Who enforces the cap | engine cast path / live layer only / agent | engine cast path | One rule covers live, batch and stat block casts. Batch never trips it today. |
| Q2 | Where the cap is written | spell-level `target_count` / per-effect count / agent clause | spell-level | Matches the SRD's per-spell wording. Bless would otherwise repeat it. Leaves the vocabulary alone. |
| Q3 | Excess ids | refuse / truncate | refuse for casts | Truncation hides mistakes. Monster Attack and Area truncation stays. |
| Q4 | Absent cap | every id / 1 / required | every id | Keeps area-like saves and old homebrew working. |
| Q5 | Batch targeting | separate ticket / in this build / never | separate ticket | Filling targets is a policy choice that moves baselines. |
| Q6 | Cap against Attack/Area counts | refuse when cap is below / require equality / no rule | refuse when below | A lower cap makes the Attack's count unreachable. A higher one is legal. The subagent withdrew its round-1 "must agree" rule. After audit round 1 the main thread narrowed it: an entry with an Area takes no spell-level cap, and the refusal checks only the spell-level cap, because batch area plans can pass more ids than an Area's count and rely on the engine truncating them (tactics.rs:1202-1210, engine.rs:792). |
| Q7 | Upcast | reuse `extra_targets` / new scaling kind | reuse | The nine entries become real with no new kind. An open-effect `extra_targets` with no cap fails to parse. |
| Q8 | SRD backfill | every counted spell / only the nine | every counted spell | Cure Wounds should read "takes 1 target id". Counts come from SRD text. |
| Q9 | Magic Missile | cap 1 / split darts in engine / leave | cap 1 | Stops nine-dart damage. Split darts would be a new rule. |
| Q10 | Homebrew | intake writes and flags, documentary scaling fails / grandfather | intake writes and flags | A clear refusal beats a silent field. |
| Q11 | Fingerprints | regenerate and assert rows match / defer / re-stamp | regenerate and assert | Proves batch did not move. |
| Q12 | Records and tickets | ADR 0023 plus three tickets / fold area shapes into batch targeting | ADR 0023 plus three tickets | Area shapes are a separate data and policy error. |
| Q13 | Chain Lightning | cap 4 plus 1 per slot / exempt | cap 4 | A counted spell, not an area. The main thread had listed it as an area by mistake, and this round corrected it. |
| Q14 | Fewer ids than the cap | 1 to N / exactly N | 1 to N | The SRD says "up to". |

The subagent also raised three points for the build, now part of the resolution. A monster cast over its cap is an engine error in batch, not a silent skip. The cap counts ids passed, never the caster. The card and the refusal read the cap at the same cast level.

## Surfaced tickets

- **Build spell target caps** (build, blocked by none): the field, parse rules, engine refusal, upcast, SRD backfill from SRD text, card wording, skill docs, ADR 0023, and spell baseline regeneration with a row-equality assertion.
- **Batch targets up to a spell's cap** (grilling, blocked by Build spell target caps): which allies or foes tactics pick for Bless, Bane, Mass Healing Word and the like, the policy bump, and the regeneration.
- **SRD area spells without an area shape** (grilling, blocked by none): fireball, lightning-bolt, shatter and burning-hands are plain saves, so batch reads them as single-target, and their baseline lift is wrong.

## Audit

Filled in after the council.
