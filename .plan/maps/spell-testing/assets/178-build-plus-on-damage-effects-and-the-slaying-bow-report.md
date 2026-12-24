# 178 Build `plus` on damage effects and use it for the Slaying Bow: decision report

Audit: APPROVE, round 2, single mode (Claude haiku seat; Gemini and GPT had no quota). Round 1: 8. Round 2: 9.

| # | Question | Options | Choice | Who |
|---|---|---|---|---|
| 1 | Where does `plus` live? | on `Damage`; a `DamageEffect` wrapper | Wrapper, flattened, so lists cannot carry a modelled `plus` and an entry without it serializes unchanged | implementer |
| 2 | Are the dice rolled once or per target? | once; per target | Once per entry, shared across targets, as a `damage` effect already did | implementer |
| 3 | Which entry does an upcast grow? | first type match in `plus` only; first match in list order, else first | List order, as in a save's list | council seat (round 1), fixed test first |
| 4 | Which entry takes a scaling modifier? | first; all | First, as `add_modifier` does for a save's list. Seat's problem rebutted and dropped | implementer |
| 5 | Refuse a `plus` written inside a damage list or another `plus`? | refuse now; document | Documented in the intake text. Unknown keys on damage entries were already ignored; surfaced as a ticket | implementer |
| 6 | Version | bump; keep | Engine 0.1.94, policy v19, no vintage step, no epoch: only the Solar fixture uses the key, and its change is a fingerprinted input | implementer |
| 7 | Fixture | importer; hand edit | Hand edit. The importer already drops the Solar's and Incubus's hand-written bands (checked before the change, then reverted) | implementer |

Regen (stale rows only, never `--full`): curve 20 ran, spell panel 9 ran, spell lift 414 ran and 47 reused (`status` named 83 lift rows stale before the panel moved). `baseline check --spells` passes and `verify --sample 10` verified 30 rows, both before the round 1 upcast fix; `check` passed again after it. Full `cargo test` passes. `slow-tests.sh` lists nothing over 10 s.

Declined problems: none.

Skipped gates: the commit question (child of wayfinder-master), CI (the master runs it).
