# 183 Build the wake cost: decision report

## Decisions

| Question | Options | Choice | Who |
| --- | --- | --- | --- |
| 176's test line says `advantage` costs less to hit than `normal`, against its own formula | follow the line / follow the formula | Formula. A repeat save with Advantage is likelier to end the condition, so waking costs more. Test asserts normal < advantage < ends_on_damage. | builder |
| Magic Missile takes one target in this engine | skip the fill test / homebrew spell | A homebrew three-dart spell tests the fill | builder |
| Does `F` count behavior tables | yes / no | Conditions only, as 176 words it | builder |
| Does "would drop" respect a ward | yes / no | Yes, as `strike_plan`'s kill test does | builder |
| Only sleepers left: may an area catch a second one | yes / no | Yes, when that nets more; it pays | builder |
| A kill-band candidate whose wake cost eats its worth | allow / skip | Skip, like any other first target | council r1, builder |
| Several zones in one cast, the first deals no damage | charge on first reach / on first cost | Charge at the first zone that costs something | council r1, builder |

## Audit

Council APPROVE in round 2. Claude (claude-opus-5-6) 6 then 9, Gemini (gemini-4-neon) 7 then 9. GPT skipped: 17 Copilot credits left.

Round 1 found three problems, all fixed with a test: a fill target the use would drop was charged if it could not act; a zone with no damage could mark a creature as charged; the kill-band path skipped the net-worth check.

Declined: none.

## Checks

- `cargo test --no-fail-fast`: only the five committed-row tests fail, until 223.
- `scripts/slow-tests.sh`: no test over 10 s (run before the round 1 fixes; it is marked incomplete because of those five).
- `cargo clippy`: no warning traced to this change.
- Not checked: the effect on baseline numbers, since no regeneration runs here.
