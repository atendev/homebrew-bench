---
id: 064
title: Build shared-pool counter pricing
type: task
mode: AFK
status: open
blocked_by: [066]
claimed: true
---

## Question

Build the decision from [Mage still reads easier than before counters](051-mage-still-reads-easier-than-before-counters.md): a counter from a per-day pool shared with a reserve-priced reaction also pays a use cost equal to the reaction reserve (policy v9).

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Read the Resolution of 051 first ("The rule", "Fallback", "Acceptance yardstick", "Records"), then its decision report: [../assets/051-mage-still-reads-easier-than-before-counters-report.md](../assets/051-mage-still-reads-easier-than-before-counters-report.md) and the evidence file [../assets/051-counter-ab-evidence.md](../assets/051-counter-ab-evidence.md).
- Edit `decide_counter` and the reason line. Bump the policy to v9 and the engine version. ADR 0019 gets the "as built" bullet 051 describes.
- Acceptance is the same-engine A/B yardstick in 051, with the gated rule first and the ungated fallback if it misses. If the fallback also misses, stop and surface a grilling ticket on counter pricing instead of tuning a constant.
- This is a regen ticket: do not batch it with the other regen tickets (048, 050, 062, 063). [Build spell-cast reaction effect pricing](067-build-spell-cast-reaction-effect-pricing.md) waits for it because both edit `decide_counter` and the policy version.
- Regenerate baselines with `nice -n 19` and `--threads 4` or lower, and diff every cell.

## Stopped

The A/B yardstick missed after the fallback. See [../assets/064-build-shared-pool-counter-pricing-report.md](../assets/064-build-shared-pool-counter-pricing-report.md) and [../assets/064-counter-ab-evidence.md](../assets/064-counter-ab-evidence.md). Not resolved; branch t3/shared-pool-counter-pricing-auto holds the gated build, tests green.

## Resolution

<Filled in at close: the decision and the reason for it.>

Last child thread: thread:delegated-task:command%3Amcp%3A63737091-d8d5-4147-a69d-687ead28757a%3Adelegate-task%3Ab09c8237-2bbc-49f3-b646-49b06e833203 | branch t3/shared-pool-counter-pricing-auto

## Handoff

Branch t3/shared-pool-counter-pricing-auto, merged with wayfinder/spell-testing-master (066 decided; merge clean). Council round 0 (no audit yet). Tag wfm-spell-testing-064-1796805033.

Scope now: both terms (v9 use charge + 066 revive value), one policy v9 / engine 0.1.67. Read the 066 Resolution ("The rule", "Build") and assets/066-revive-value-ab.md, and assets/064-counter-ab-evidence.md.

Done: gated use charge (`counter_spends_scarce_use`, `engine::per_day_group_left`, reason `reserve R + use U + cost C`), version bump, 5 unit tests, A/B scripts at the session scratchpad (`ab.sh <label> <fixture|path> <levels> <seed>` prints wins; no-counter fixture copies in scratchpad `ab/`; may be gone, rebuild by dropping reaction `protective-magic-counterspell` from data/fixtures/{mage,archmage}.json). Use `target/release/bench batch ... --seed 20261102 --fights 1000`, JSON `data.levels[].wins`.

Left, in order:
1. Cast origin: no ability id reaches the window. `resolve_effect` (engine.rs ~543, 23 call sites) has none. Plan: transient `casting_ability: Option<String>` on `state.reactions` (skip-serialized), set where `spend_usage` runs (~line 319) and in `resolve_nested_action`, restored after; `cast_spell` (~976) passes it to `spell_cast_countered` (~1116) and onto `WindowTrigger::SpellCast` (reaction.rs:24, serde default/skip-if-none; fix the construct/match sites listed by cargo). Usage is spent BEFORE effects (line 319), so ready = `ability_ready` as-is, no subtraction; pin with a test.
2. `cast_value` (tactics.rs ~1849): downed heal = 1x revived_threat if origin ability ready for the caster, else 2x; no origin keeps 2x. Reason tag `revive 1 round` after spell name only when applied. Update tests' reason strings. Unit tests per 066 Build.
3. Confirm gated counters-on equals variant A (Mage 53,548,816; Archmage L5-8 317,447,530,823), trace diffs.
4. Yardstick: Mage 2-4, Archmage 5,6,7,8,9,11,12 (bound 30; miss<=20 rerun second seed; else fallback ungated use + revive; else STOP, surface grilling ticket). Lich diff; if a cell moves run Lich A/B.
5. Regen baselines (nice -n 19, --threads 4), diff every cell; CHANGELOG; ADR 0019 as-built bullet; skill docs (batch-mode.md reason line); council audit (5 rounds); report; PR vs wayfinder/spell-testing-master, link_pull_request.
