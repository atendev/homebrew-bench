# Build repeat saves: decision report

Auto mode, child of wayfinder-master. The design was settled in ticket 038; this records the choices made while building and auditing.

## Gates

Runner gates used: council audit. The commit gate was answered by the master's brief (commit every time, never merge). CI steps skipped by the brief. No requirements-confirmation pause.

## Decisions

| Question | Options | Choice | Who |
| --- | --- | --- | --- |
| Show the DC in the public log? | hide, show | Show. ADR 0006 hides no DCs. | implementer (thread 2) |
| Where the load check runs | stat block entries only; also spell `effects` and `delayed` | All three, through `Effect::check_repeat_dc`. | implementer (thread 2) |
| What the CHANGELOG says stops loading | "saved encounters"; stat blocks and spell entries, copies in saved encounters included | The second, since the check runs on entry load. | main thread |
| Test the setting-off replay how? | hand-built state; start with the setting off and override a condition in | Override, which also checks that DC 40 stored on the instance is ignored for DC 10. | main thread |
| Intake wording for "at the end of each of its turns" | leave out; tell the agent to flag it | Flag it, because the engine rolls at turn start until the timing build lands. | main thread |

## Baselines

Curve, spell panel and spell lift were regenerated with the 0.1.56 binary on 4 threads. Each file changed one line, `engine_version`. No cell moved.

## Audit

| Round | Seats | Result |
| --- | --- | --- |
| 1 | all | claude APPROVE 8, gemini APPROVE 8, gpt DISAPPROVE 7 |
| 2 | gpt | APPROVE 9 |
| 3 | claude, gemini | gemini APPROVE 9, claude DISAPPROVE 7 |
| 4 | claude | APPROVE 9 |

Problems and outcomes:

- gpt, blocking: the load check skips Multiattack steps. Rebutted: steps hold only action ids and a spell reference (`effect.rs` `MultiattackStep`, `Cast`), and both targets are checked when they load. gpt dropped it.
- claude: no `dc` below 1 case inside `on_end`. Fixed. In round 3 claude read the test as not covering `on_end`; rebutted, and dropped in round 4.
- gemini: the no-DC case never went through `bench override`. Fixed with a live test.
- claude: the setting-off test asserts `replay().matches`, not a hash. Rebutted: `replay` compares every command's stored `state_hash`.

## Declined minor problems

1. The `dc: 0` spell save test stores the DC but does not roll against it (gemini). Rolling against a stored DC has its own test.
2. A recast of one spell on one target joins the earlier cast's group (claude). Decided in ticket 038 decision 5 and written in ADR 0005.

## Surfaced

None new. The three follow-ups from ticket 038 decision 8 are already on the map: repeat save timing, durations that end on concentration loss or a repeat save, and SRD spell entries with repeat saves.
