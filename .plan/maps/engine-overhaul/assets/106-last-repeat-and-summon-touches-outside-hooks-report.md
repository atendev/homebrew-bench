# 106 Last repeat and summon touches outside hooks: decision report

## Decisions
1. **Summon vanish in `die_outright`** now runs through a new `ON_DIES_OUTRIGHT` hook list (`summoned::on_dies_outright`, returns true when the target is finished). `die_outright` zeroes hp and temp hp, then calls `hooks::on_dies_outright`, the same point as the old inline `summon.is_some()` check (implementer).
2. **Pre-cast arming** in `pre_cast_spell` now runs through `ON_PRE_CAST` (`repeat::on_pre_cast`), called after `commit_cast`, arming an existing grant exactly as before (implementer).
3. **Turn arming at `repeat_save.rs:313`** was already inside a turn-end hook (`repeat_save::on_turn_end`, from the turn-hooks ticket), so the ticket's premise was stale. It still named the repeat grant inside the repeat-save module, so the `EndOpen` arm moved to `repeat::on_turn_end` and `repeat_save::on_turn_end` keeps only `EndResolve`. `ON_TURN_END` now lists `[summoned, zone, repeat, repeat_save, delayed]`: the repeat arm sits in the old slot, so the order at `EndOpen` is unchanged and no RNG is involved (implementer).
4. **Nothing stays outside.** All three touches now sit behind hooks.
5. **Not run: formal `deslop` skill.** The diff is 62 added and 22 removed lines, written to the style baseline and read over; no restating comments.

## Proof
- Base (`02f9e04e`) and new `fast` binaries, `baseline panel`, `baseline generate`, `baseline generate --spells --panel <panel>`, `--fights 1 --threads 4`, into scratch. `cmp`: panel 1,995,541 B, curve 4,463,723 B, lift 230,252 B, all byte-identical.
- `baseline verify --sample 20 --threads 4`: status ok.
- `cargo test -p bench-core -p bench`: all pass (1148 lib tests). No test file touched.
- Live (`vb`): start ogre party=striker seed 7, move, attack, end-turn, `replay`: matches=true, first_divergence null.
- No `RULES_EPOCH` bump, no regen, no `data/baseline` file touched.

## Audit
Council auto, two seats (gpt out of quota: Copilot credits 17). Round 1: claude 8 APPROVE, gemini 10 APPROVE.
Declined minor problems:
- Equality ran at `--fights 1`, thinner than the full count (claude): a refactor that moves no RNG draw gives the same stream at any fight count, and the 20-row canary re-simulates committed rows at their stored fight counts.

## Files
`bench-core/src/engine/{hooks,damage,summoned,cast,repeat,repeat_save,turn}.rs`.
