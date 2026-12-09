---
id: 049
title: Target caps on counted spells with no effects
type: grilling
mode: HITL
status: closed
blocked_by: [031]
claimed: false
---

## Question

Should counted spells with no effects, such as fly, carry a target cap, and how would an upcast raise it?

## Notes

- Skills: `domain-modeling`, `grilling`.
- Surfaced by [Build spell target caps](031-build-spell-target-caps.md). fly has no effects, so no `extra_targets` rule can scale a cap, and a cap of 1 would refuse a legal upcast. An agent enforces its one-creature limit by hand today.
- Decision report: [../assets/031-build-spell-target-caps-report.md](../assets/031-build-spell-target-caps-report.md).

## Resolution

fly gets a cap, and an entry with no effects raises its cap through a scaling rule that names no effect. teleport and etherealness stay uncapped.

This reverses the "fly stays uncapped" line left open by [Build spell target caps](031-build-spell-target-caps.md). Nothing changes until the surfaced build lands: today's engine refuses a scaling rule with no index (spell.rs:192-195), so fly stays uncapped and agent-enforced until then. Everything below describes the state after that build.

- **fly.** `target_count: 1` plus `scaling: [{"per_slot": {"extra_targets": {"count": 1}}}]`. A cast takes 1 id at level 3, 1 to 2 ids at level 4, and so on up to 1 to 7 ids at level 9. The build removes its `upcast_clause`, as bless and hold-person carry none, because the built engine applies what the clause said through the cap. The agent clause reads "Each target gains a Fly Speed of 60 feet and can hover for the duration." A fixed cap of 1 with no scaling was rejected because it refuses a legal upcast. Leaving fly uncapped was rejected because the engine already enforces every counted spell whose count a cap can express, and fly's can be.
- **Index-free rule.** A scaling rule may name neither `effect_index` nor `delayed_index` only when its `per_slot` is `extra_targets` and the entry has empty `effects` and empty `delayed`. It raises the spell-level cap by `count` per slot above the spell's level. It needs `target_count` and counts toward the limit of one cap-raising rule. Any other index-free rule still fails to parse, with a message that names the allowed case (spell.rs:192-195 today requires exactly one index). `engine::target_cap` (engine.rs:1476) sums it beside the open-effect rule. An entry with an open effect keeps naming that effect, so each case has one spelling.
- **Rejected forms.** A new entry field such as `extra_targets_per_slot` adds a second field for one idea. Turning `target_count` into `{base, per_slot}` breaks existing files. A placeholder effect widens the closed vocabulary (ADR 0005). A rule with no index names the cast, which is where ADR 0023 says the count belongs ("The number belongs to the cast, not to one effect", docs/adr/0023-spell-level-target-caps.md:7).
- **teleport.** Stays uncapped. It always moves the caster, so a cast with no other creature passes 0 ids, which a cap (floor 1) refuses. It can also take one object instead of creatures.
- **etherealness.** Stays uncapped. At level 7 it affects only the caster and passes no id, which a cap with a floor of 1 refuses, so no base cap is possible. Its upcast also counts the caster ("up to three willing creatures (including yourself)"), giving 2 and 5 other creatures at levels 8 and 9, a step of 2 then 3 that one `count` per slot cannot express.
- **Homebrew.** `spell-intake.md` writes the same form for a homebrew spell with no effects whose upcast adds targets, and flags the count when it is inferred, as it does today.
- **Baseline.** fly's upcast rows lose their `not_measured` reason (spell_lift.rs:127-130) and are measured; they are expected to read `never_cast`, as its base row does, because nothing casts a spell with no effects. The regeneration asserts that fly's rows are the only rows whose status or numbers change. The curve and panel are regenerated only if a test requires it.
- **Records.** ADR 0023's Upcast bullet is amended (no new ADR) and names why teleport and etherealness stay uncapped. The engine version bumps; the policy version does not.

Surfaced ticket, for the master to number and add:

- Build target caps on spells with no effects (build, blocked by none): the parse rule and its refusal messages, `target_cap`, the cast card and `bench schema spell`, the fly entry, `spell-intake.md`, the ADR 0023 amendment, the engine bump and the spell baseline regeneration. Tests cover each parse refusal and fly on the live, batch and stat block paths: 1 id at level 3, 2 at level 4, 0 refused, over the cap refused.

Why: one engine rule now holds for every counted spell with a linear upcast, effects or not, without widening the effect vocabulary or adding a field. The two spells left out cannot be expressed by a cap with a floor of 1 and a linear upcast, so the agent keeps enforcing them.

Decided in auto mode by the grilling subagent in one round, with every recommendation accepted. Decision report: [../assets/049-target-caps-on-counted-spells-with-no-effects-report.md](../assets/049-target-caps-on-counted-spells-with-no-effects-report.md).

Timing: wall 6m, active 5m, user 0s, wait 56s, blocked 0s | grill 2m, audit 2m (1 round), fix 1m | tools 64 (6 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 142k | cost $2.47 opus-5-5 + $0.01 haiku-5-5 + $0.11 sonnet-5-5
