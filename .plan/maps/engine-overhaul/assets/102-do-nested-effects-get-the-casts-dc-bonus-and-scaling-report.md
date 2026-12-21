# 102 report: do nested effects get the cast's DC, bonus and scaling?

Answer: no. It is a latent gap, and it moves no row today.

Evidence
- `cast_effects` and `cast_delayed` are the only callers of `bind_effect`; every cast goes through them. `bind_in_place` recurses only through `wrapped_mut()` (Area/Zone), and `add_dice` / `add_modifier` do the same. Nothing enters `on_hit`, `on_failure` or `on_end`.
- No resolver supplies the DC later: `resolve_effect` uses `save.dc` as stored (`resolve.rs`), and only `bind_repeat_dc` / `bind_escape_dc` copy the parent save's DC into until_save conditions and escapes, which is a separate documented path.
- `data/spells/effects.json` nests only `condition`, `forced_move`, `timed_modifier` and `choose_one` in those lists, none with dice, attacks, saves, heals or summons. So no spell row is affected. Monster fixtures are never bound, and carry explicit numbers.

Pinned by `engine/tests/nested_binding.rs` (8 tests): direct `bind_effect` for on_hit, on_failure and on_end; `cast_effects` end to end (top attack gets bonus and upcast, nested save keeps dc 0; nested damage does not grow on upcast); `resolve_effect` with a caster `save_dc` of 40 (nested dc 0 passes, dc 99 control fails, so no resolver falls back); a catalog guard that fails the day a spell nests anything needing binding. The existing summon test already pinned the nested Summon case.

Decisions
1. Do not fix here (main thread; the ticket and the batch brief say a gap is surfaced, not fixed). Fixing changes outcomes for any future nested effect, so it needs a RULES_EPOCH bump (ADR 0033).
2. Surfaced ticket: "Bind and scale effects nested in on_hit, on_failure and on_end lists | task | none". Rules change: make `bind_in_place`, `add_dice`, `add_modifier` fold over `children_mut()`; bump `RULES_EPOCH` 1 to 2. Regen budget: the bump stales every row, so a full regen of about 46 min at `--threads 4`, which needs the user's say-so. Because no catalog spell nests such effects, a verify-sample canary should show zero changed outcomes; the user may prefer to defer until a spell needs it.
3. Catalog guard scans the whole serialized subtree of each nested list, not just the first key (Gemini round 1).

Audit (two seats, claude + gemini; gpt out of quota): round 1 claude 8, gemini 6; round 2 claude 8, gemini 7; round 3 claude 8, gemini 7; round 4 claude 8, gemini 9 APPROVE. Fixes: end-to-end cast and resolve tests, subtree guard, a save_dc of 40 so the resolver test cannot pass by luck, dropped a misleading assertion.
Declined minors: the upcast test pins on_hit only (the same code path serves the other lists, covered by the bind tests); the catalog guard covers the one spell file, which is the only cast source.

Tests: bench-core lib 1137 pass. No data file touched, no row moves.
