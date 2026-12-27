# 107 Replay-divergent committed saves: decision report

## Decision 1: vintage step or accept, per save
- Question: for each of the four saves that diverge on replay (0.1.5 at command 2, 0.1.6 at 4, 0.1.45-sleep at 1, pre-srd-clauses at 5), add a `RulesVintage` step or accept and document.
- Options: (a) add a step per rule (Haste cast, Sleep expiry, SRD clause text); (b) accept and document.
- Choice: (b) for all four. Made by the main thread.
- Reason: a new step becomes `CURRENT`. Saves written at today's `DelayedEffects` already hold the new rules, so the step would have to keep the old behaviour for them. That changes what current-version saves compute and needs new legacy branches, since these rules never had a flag. The ticket's Notes forbid that.

## Decision 2: how to document
- ADR 0035 gets an "Accepted divergences" section naming the four saves, commands and causes.
- `saved_states.rs` doc comment on `COMMITTED_SAVES` gives the cause per save. The existing tests already pin each divergence command and check load, tamper check and re-serialization to the same JSON.
- `CONTEXT.md` Rules vintage entry mentions the accepted divergences.

## Verification
- `cargo test -p bench-core --lib saved_states`: 9 pass.
- `bench baseline status`: all three tables current; `check --spells` exit 0 (equality pass).
- `bench baseline verify --sample 15 --threads 4`: 45 rows, 20,250 fights, exit 0 (canary).
- No engine, fingerprint or `RULES_EPOCH` change. No numbers move.

## Audit
APPROVE in round 2 (two seats, claude 8, gemini 9). Round 1: gemini 7 blocked on a wrong claim that a step needs the legacy branches 061 retired; fixed in the ADR. Declined minors: claude asked for evidence of load and tamper checks (the existing test covers it); gemini asked for the full test suite (docs and comments only changed).
