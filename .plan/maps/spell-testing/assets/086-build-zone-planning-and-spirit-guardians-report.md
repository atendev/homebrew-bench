# 086 Build zone planning and Spirit Guardians: decision report

Engine 0.1.81, batch policy v15, ADR 0028. Repo-rules gate used: wayfinder-runner's (the repo defines no ticket loop); the master's overrides apply (commit without asking, no CI).

| Decision | Options | Choice | By | Verdict |
|---|---|---|---|---|
| Value of a zone cast | `appear` only; `appear` plus net trigger value per round over the buff horizon | `appear` value plus net of the other moments, one firing per member per round, weighted by the chance concentration holds; horizon cut to rounds left in the fight | ticket text (080) | pending audit |
| Net of a zone | opponents only; opponents minus allies | opponent-member value minus ally-member value, each capped at the creature's HP, as an area plan nets allies it catches | implementer | pending audit |
| First-round safety | all moments alike; split by moment | `start_turn`/`end_turn` earn a firing per round (no safe first round, like a concentration debuff); `source_start_turn`/`source_end_turn` keep the first round safe (like a self buff) | implementer | pending audit |
| Aura reading | read engagement only; project from band | three cases: melee formed -> members from engagement over the full horizon, `enter` not refired; opponent `near` -> project the size-class count capped by living opponents (ranked by value done), horizon less one round of closing, turn firings discounted once more by the keep chance, one `enter` firing at the keep chance; every opponent `far` -> no members, value 0 | ticket text (080) + implementer | pending audit |
| Aura at `far` | credit projected damage; zero | zero: the policy never moves the bearer to bring an aura to foes | ticket text (080) | pending audit |
| Placed zone members | re-project; reuse cast roster | reuse the area pick for `appear` and for later firings (no foe walks in or out in batch, ADR 0025 known limit) | implementer | pending audit |
| Ally-only zone | value; fall through | `spares: opponents` falls through to the old zero value (ticket 096 and later own the healing-zone valuation) | implementer | pending audit |
| No recast / no stack | allow recast to move; bar | a caster already holding the same zone plans nothing for it; a caster concentrating on one zone plans nothing for a second concentration zone | ticket text | pending audit |
| Spirit Guardians entry | model Speed halving as engine effect; agent clause | `self_` 15 ft Emanation, `enter` + `end_turn`, `spares: chosen`, Wis save 3d8 radiant half on success, `+1d8` per slot above 3; halved Speed is an agent clause (engine does not read Speed in an area) | ticket text | pending audit |
| Hand check | none; pin in a test | `spirit_guardians_batch_value_hand_checks_against_the_aura_reading`: one Ogre foe, DC 14, Wis +0 -> 13.5 x (0.65 + 0.35/2) = 11.14 per firing, times closing firings | ticket text | pending audit |
| Policy version | keep v14; bump | v15 (the derived policy hash moves with it) | ticket text | pending audit |
| Engine version | none; 0.1.81 | 0.1.81 (the entry is new data and the effects fingerprint moves); master reconciles with 098 (0.1.82) at merge | master brief | pending audit |
| Baselines | hand-merge; regenerate | regenerated once with `--threads 4`: curve, panel, spell lift, in that order (spell lift needs a rebuild after the panel, because the binary embeds the panel). Curve and panel move only in policy/version/effects-fingerprint fields (6 and 8 changed lines): no existing spell's behaviour moved. Spell lift gains one spell (`spirit-guardians`, 7 rows, all measured; headline win lift +0.027) | implementer | pending audit |
| Stale literal in a test | leave; fix | `batch_fights_decide_reaction_windows_and_log_why` asserted `tactics v14`; changed to v15 (the full suite then passes: 1020 tests) | implementer | pending audit |
| Docs | none; update batch reference | `references/batch-mode.md` names v15 and the zone valuation; CHANGELOG bullet, CONTEXT term "Zone valuation", ADR 0028 written earlier in the ticket | implementer | pending audit |
| `holy-aura` mismatch in `scripts/check-spell-effects.py` | fix here; surface | real defect on main (ticket 079): the entry's timed modifiers bear on `target`, SRD range is Self (30-ft Emanation). Not fixed here; surfaced as a follow-up | master brief | n/a |
| Zone damage not credited in the spell lift | fix here; surface | `damage_per_cast` reads 0.0 on all 7 `spirit-guardians` rows because `tally_casts` credits damage only to the caster's current cast or to a summon's spell. Reporting gap, outside this ticket's question; surfaced | implementer | pending audit |
| Gemini seat | wait; cancel on hang | seat runs with `auto-accept-edits` (no full-access, per master); cancel after 10 minutes and go Claude-only | master brief | n/a |

Audit: pending.
