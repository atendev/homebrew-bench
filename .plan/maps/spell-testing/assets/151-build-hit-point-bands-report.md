# 151 Build Hit Point bands: decision report

Branch `t3/hit-point-bands-auto-mode-3`. The design was settled by ticket 118. These are the choices made while building and auditing.

| # | Question | Options | Choice | Who |
| --- | --- | --- | --- | --- |
| 1 | Power Word Kill's agent clause | keep; drop | Dropped. The effect now does all the text says. | implementer |
| 2 | Solar's Slaying Bow | partly modeled; modeled | `modeled`, since bands cover the whole failure text. | implementer |
| 3 | Incubus's Nightmare clause | keep all; keep the waking part | Only "a creature within 5 feet can take an action to wake it" stays. | implementer |
| 4 | A band kill on a lower threat against a higher threat above the band | change `strike_plan`; pin and surface | Pinned in `a_strike_takes_a_band_kill_only_when_no_bigger_threat_is_above_the_band` and surfaced. In that test the bow takes about 54 damage off a 250 HP threat and passes over a sure kill on a 90 HP enemy. That pick is questionable, and it affects every strike plan, so it is a design question of its own. | implementer |
| 5 | Top-level bands with no `target_count` | refuse at load; give them target ids | `TargetCount::of` now reads them like other targeted effects. Before this fix they took no target ids. Red test first. | implementer |
| 6 | Engine version | keep 0.1.87; bump | 0.1.88 with a CHANGELOG line. A live save refold needs the version warning (118). `RULES_EPOCH` and the policy stay. | implementer |
| 7 | What `dies` is worth to the planner | HP; HP plus temporary HP | HP plus temporary HP, the amount kill credit asks of damage. ADR 0005 now says so. | implementer, after a claude seat finding |

## Evidence

- `cargo test`: 1206 passed, 0 failed.
- `bench baseline status` and `status --spells`: no stale rows.
- `bench baseline verify --sample 5`: 15 of 15 verified.
- No simulation test was added, so `scripts/slow-tests.sh` was not run.

## Audit

AUDIT_LINE

## Declined minor problems

DECLINED

## Gates

Auto mode and wayfinder-master child: no interview, no commit question, no CI run. The branch is not merged.

## Surfaced

- Strike plans prefer a band kill over a higher threat | grilling | blocked by nothing
