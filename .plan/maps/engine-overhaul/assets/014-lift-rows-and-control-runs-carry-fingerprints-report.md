# 014 Lift rows and control runs carry fingerprints: decision report

Branch `t3/lift-rows-control-fingerprints-4`, base `wayfinder/engine-overhaul-master` (00f271e). Task ticket, no grilling and no research subagents.

| # | Question | Options | Choice | Who | Verdict |
|---|---|---|---|---|---|
| 1 | What is the unit of staleness for the panel? | one stamp per panel; one per level; one per cell | One fingerprint per `PanelLevel` (hash of every member's cell, single then group, file order). Ticket 019 splits it into cells. | implementer, per ticket Notes backfill rule | see audit |
| 2 | How does a lift row read stale? | table stamp; per-row fingerprint | `Row.fingerprint` (optional, skipped when empty). A missing stamp reads as stale. Table `version` is 2; top-level `fingerprints` is gone. | implementer | see audit |
| 3 | What does generation do when a panel level's cells are stale? | refuse the table; leave the level out | Leave the level out, name it in `left_out` and in the `generate` JSON (`left_out_panel_levels`). | implementer, per ticket scope change | see audit |
| 4 | What does a `--test-spell` run count as stale? | whole table; rows it reads | Only the peer rows a placement reads (`SpellBaseline::peer_keys`, `read_rows_status`), plus stale panel levels it fights (`stale_panel_levels`). | implementer | see audit |
| 5 | How do control runs get keys? | separate cache key struct; `RowKey::Control` | `ControlCache` is keyed by `RowKey::Control`; `keys()` lists what was asked. Stored control rows stay ticket 020. | implementer | see audit |
| 6 | How are the committed rows adopted? | regen; stamp in place | Panel stamped as one unit with the hidden `bench baseline stamp-spells --panel`. Lift rows stay unstamped (453 of 453), so the two spell freshness tests stay red until ticket 018. The same command takes `--lift <spell> --because <why>` and prints each stamp. | implementer | see audit |
| 7 | Does a `jq` diff of the data files stay empty? | n/a | `spell-panel.json` differs only in level `fingerprint`. `spell-lift.json` loses `fingerprints` and gains version 2. | implementer | see audit |

Deslop pass (handoff 3): removed a dummy `SpellRows` built only to get a key (`lift_key` takes the spell id), and a `write!` into a `String` (now `push_str`). The rest of the diff read clean.

Docs check: ADR 0020 line 25 still describes the old table-level stamp, as history ("as built", superseded by ADR 0033); left alone. Skills do not mention the old field.

Tests: `cargo test --workspace` passes except `committed_spell_baseline_is_current_and_covers_every_srd_spell_row` and `baseline_check_with_spells_compares_the_embedded_spell_table`, red because every lift row is unstamped (ticket 018).

The edit test allows level-17 lift rows of other spells, because a level-17 panel member casts `meteor-swarm`.

## Audit round 1

- Claude seat: DISAPPROVE 7. Blocking: no jq diff shown for `spell-lift.json`. Rebutted with evidence: `jq -S 'del(.version,.fingerprints)'` on the master file and `jq -S 'del(.version)|.spells|=map(.rows|=map(del(.fingerprint,.provenance)))'` on this one give identical md5 (85639b9d...). Fixed minor: `journal_digest` now includes the party levels left out, so a journal cannot be reused after a level goes stale. Minor declined: the key-order test reparses reversed JSON; the hash is over the parsed entry, so the claim under test is that a reparse gives the same row fingerprints.
- Gemini seat round 1: DISAPPROVE 6. (1) blocking, `--assume policy.*` not staling rows: rebutted, `baseline_use` skipped `policy.` assumptions before this ticket (existing test "policy constants are not stale by themselves"). (2) blocking, `bench baseline status` panel ignored stale levels: fixed, panel reasons now include `stale_panel_levels`. (3) blocking, journal digest ignoring skipped levels: fixed in the earlier commit. (4) minor, status checked at the table's own fights: fixed, `table_status` uses the default fights and rounds a regen would use. (5) minor, stamp by whole spell not by row: declined, ticket 018 decides row by row and the command prints every row it stamps; named-row stamping can be added there. (6) minor, cross-level headline rows in `reads_like` not in `reads`: declined, unchanged placement behavior, noted for ticket 018.
- Round 2: Gemini APPROVE 9, none. Claude DISAPPROVE 7 with four minors. Fixed: `journal_digest` reuses `stale_panel_levels` (one line, no second panel build); a test shows a table fought at 1 fight reads stale in `table_status`. Declined: `stale_panel_levels` is outside the round-2 diff but is the same helper the regen path uses (`spell_baseline.rs`, built from the embedded fixtures, spells and default constants).
- Round 3: Claude APPROVE 8 (one unverified minor about unused variables; the build has 0 warnings). Final: COUNCIL APPROVE, round 3, claude 8, gemini 9 (gpt skipped, Copilot credits 18 <= 20). Gemini's round 2 approval predates two small refactors (digest reuses `stale_panel_levels`, one added test), which Claude re-checked.
