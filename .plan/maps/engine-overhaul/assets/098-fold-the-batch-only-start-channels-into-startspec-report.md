# 098 decision report

**Outcome.** `StartSpec` carries `batch: Option<BatchMode>`; the fight loop no longer sets the decider or `retarget_downed` after `start`. `execute` returns a `PlanError` that carries the reaction fault to `Log::plan_failed`. Pure refactor.

## Decisions

1. **Where the batch value lives.** Options: a `StartSpec` field, an argument to `Template::start`, or a field on `EncounterSettings`. Chose a `StartSpec.batch: Option<BatchMode { decider }>` field (implementer). `EncounterSettings` is stored in saves; the decider is not. A `start` argument would not arrive "through `StartSpec`". `Template` keeps a copy and applies it at the end of `start`, after initiative, the same point the loop set it before, so initiative draws and pre-casts are unchanged.
2. **`retarget_downed` is implied by `batch`.** Options: a second bool, or `Some(batch)` means retarget. Chose the implied form (implementer): the two only ever came together.
3. **Constants reach the templates.** `templates` and `start_spec` take `&PolicyConstants`, because the decider is the policy constants. One batch run uses one constants value, so building the template with it is equivalent to cloning per fight.
4. **Explicit fault return.** Options: wrap the fault into `EngineError` (touches every match on it, and engine files owned by tickets 066 and 067); change `step_events` to return a fault (engine entry, same conflict); or take the fault in `execute` at the failure point and return it in a `PlanError { spent, error, fault }` (implementer). Chose the third. The engine still writes `reactions.fault` while an error unwinds (`blame_reaction`), but only `execute` reads it, and `plan_failed` no longer reads or mutates state (`&EncounterState`). A full removal of the engine-side write needs an engine-wide error type; not surfaced as a ticket, since the cost is out of proportion to the gain.
5. **`live::start` ignores `batch`.** Rejected an error for it (declined minor, claude and gemini): no live caller sets it; the doc comment says only `prepare` and `build` read it.

## Evidence

- Fast binary before and after: `baseline generate`, `baseline panel`, `baseline generate --spells` at `--fights 1 --threads 4 --full`: curve (4463723 bytes), panel (1995541) and lift (230252) `cmp`-identical.
- `bench batch` for ogre, adult-red-dragon and mage (`--levels 3-12 --fights 20 --seed 77`): `diff -r` of the out folder (report.html and every log) identical. `--fight N` replays for N in 0, 33, 150, 199 on ogre, adult-red-dragon, lich and mage: `cmp` identical. Stdout differs only in the out-folder path.
- `cargo test`: 1223 passed, 0 failed; no `#[test]` added or removed. No `RULES_EPOCH` bump, no regen.
- Files outside the ticket's own: tests only (`StartSpec` literals gain `batch: None`; `turns.rs` reads `PlanError`). No engine file touched.

## Audit

Two seats (gemini and claude; gpt out of quota). Round 1: claude 9 APPROVE (minor: unverified doc claim about `live::start`, declined, it reads no `spec.batch`); gemini 7 DISAPPROVE (blocking: no replay and report byte-identity evidence). Fixed by adding the report and replay comparison above. Round 2: gemini 9 APPROVE. Declined minor: 1 (`live::start` ignoring the field).
