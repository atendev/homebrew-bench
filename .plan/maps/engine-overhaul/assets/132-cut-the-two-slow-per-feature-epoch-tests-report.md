# 132 decision report: cut the two slow per-feature epoch tests

## Decisions

1. **Cheapen the tests or cut them?** Options: move them to the slow tier, cut one, run them on a small synthetic world, or compute each row's feature list once. Chosen: compute once (implementer). The tests still read the real embedded data and nothing leaves the default run. A bump changes only the `features` entry of a row's parts, so one pass at epoch 1 names every row each of the five bumps would stale.
2. **Keep a real bump?** Yes, one: `Zones` (implementer). It links the feature list to a changed fingerprint. It costs one pass, against five before.
3. **Text oracle.** The curve-row check now reads spell ids out of the serialized text instead of searching the text once per spell (implementer). It still reads no effect walk.
4. **Gain test.** One edited world where five different panel members each gain one feature, instead of one world per feature (implementer). The expected rows come from the key structure (`fights`), not from a second fingerprint diff.
5. **Docs.** `AGENTS.md`, the verify skill and `assets/timings.md` carry the new times (implementer).

Production code is unchanged, so no rules epoch, baseline or version moves.

## Evidence

- Lib binary alone: 19.1 to 19.7 s before, 11.6 to 12.0 s after (load 4 to 6).
- Edit-to-green probe: 31.2 to 33.5 s (target under 40 s).
- `scripts/slow-tests.sh`: no test over 10 s.
- Mutations: dropping panel member features from lift rows, and hiding a `reactions` entry, each fail the gain test.
- `cargo test --no-fail-fast`: 1,283 passed, 0 failed.

## Audit

APPROVE in round 1. Two seats (claude haiku 8, gemini-4-neon 9); the gpt seat was skipped (auto mode: Copilot credits 17 <= 20). Declined minor problems, both from the claude seat:

- The lib takes 11.0 to 12.0 s, not 10 s. Declined: those runs were at load 4 to 6, and 081 measured 10.0 to 10.2 s with both tests removed outright, on a quieter machine.
- Panel, control and lift rows are not checked against text markers. Declined: they never were; `fights` and the gain test cover them.

## Gate

Auto mode under wayfinder-master: committed without asking. No CI run; the master runs it on the merged batch.
