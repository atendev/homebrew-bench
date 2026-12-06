# Decision report: Intake flags on spell entries (027)

Mode: wayfinder-runner auto mode, child of wayfinder-master. Grilling: main thread wrote questions with recommendations, a sonnet grilling subagent answered them (2 rounds, 13 questions). Audit: council-audit, auto mode (claude haiku, gemini-4-neon, Copilot default). Gates used: the runner's own (repo AGENTS.md defines no ticket loop). Skipped gates: user commit question (master brief: commit every time), CI and PR (master brief), map.md edit (master adds the Decisions line).

## Grilling decisions

| # | Question | Options | Choice | Made by |
| --- | --- | --- | --- | --- |
| Q1 | Structured field and shape | (a) reuse monster `IntakeFlag {path, note}`; (b) spell-specific type with a kind enum; (c) keep flags in `notes` | (a), optional, skipped when empty | grilling subagent accepted recommendation |
| Q2 | Homebrew only? | (a) refused on SRD entries like `pasted_source`; (b) allowed anywhere | (a); effects-file hash and spell baseline unchanged | grilling subagent accepted |
| Q3 | Validation | (a) shape only; (b) non-blank path and note; (c) (b) plus path must resolve | (b), trimmed; path stays free text since flags can point at absent fields | grilling subagent accepted, added trimming |
| Q4 | Fingerprint covers flags? | (a) yes, hash as stored; (b) strip flags and notes | (a); empty list serializes to nothing, so existing fingerprints hold | grilling subagent accepted |
| Q5 | Batch and spell-lift reports list flags? | (a) `HomebrewSpellRow` gains the list in JSON, txt, HTML; (b) count; (c) not listed | (a); listing does not grade the spell | grilling subagent accepted |
| Q6 | Cast card prints flags? | (a) `Flag: <path>: <note>` after `Note:` lines; (b) no | (a) | grilling subagent accepted |
| Q7 | Replay header and live `SPELL` line | (a) full list; (b) count suffix; (c) nothing | (b), omitted at zero so existing log text is unchanged | grilling subagent accepted, added the zero rule |
| Q8 | Existing entries with flags in `notes` | (a) no migration, skill moves flags when it rewrites a file; (b) engine parses `notes`; (c) migration command | (a) | grilling subagent accepted |
| Q9 | Schema export | (a) derived schema as is; (b) add a doc comment | (b) | grilling subagent accepted |
| Q10 | Build slicing | (a) engine ticket plus skill ticket; (b) one ticket | (a), later split to three slices by the council | grilling subagent accepted; revised in audit round 1 |
| R2-Q1 | Version bump and baselines | (a) patch bump and regenerate baselines; (b) no bump; (c) bump without regenerating | (a), as earlier build tickets did | grilling subagent accepted |
| R2-Q2 | Flags in both `notes` and `intake_flags` | (a) skill moves, never copies; (b) engine warns | (a) | grilling subagent accepted |
| R2-Q3 | Report fields readable from old JSON | (a) `default` plus `skip_serializing_if`; (b) skip only | (a) | grilling subagent accepted |

Grilling subagent notes taken as facts, not decisions: the effects file goes through `SpellEffect::parse`, so the Q2 refusal covers SRD entries; `HomebrewSpellRow` is built by struct literal in batch.rs:400 and a spell_report test, so the build slice must touch both.

## Audit

Verdict: COUNCIL APPROVE | round 3 auto (full) | claude 8 | gemini 9 | gpt 9.

| Round | claude (haiku) | gemini (gemini-4-neon) | gpt (Copilot) |
| --- | --- | --- | --- |
| 1 | DISAPPROVE 7 | APPROVE 8 | APPROVE 9 |
| 2 | APPROVE 8 (dissenter only) | - | - |
| 3 | APPROVE 8 | APPROVE 9 | APPROVE 9 |

Ledger:

| Id | Seat | Severity | Problem | Status | Resolution (made by main thread) |
| --- | --- | --- | --- | --- | --- |
| L1 | claude | blocking | One engine ticket bundled everything, against the thin-slice rule | fixed | Split into three slices: field and cast card; reports and header counts; skill docs |
| L2 | claude | minor | Replay header not named | fixed | Named as the batch fight log header that `--fight <index>` prints (batch.rs:1098-1105); count suffix |
| L3 | claude | minor | Schema export regeneration not stated | fixed | Schema derives at run time (schema.rs:8-14); none checked in |
| L4 | claude | minor | No ordering rule for `deny_unknown_fields` | fixed | Skill slice blocked by the field slice; an older engine refuses the key |
| L5 | gemini | minor | "Spell baseline unchanged" contradicted the version bump | fixed | Only the effects-file hash holds; the bump marks baselines stale and each engine slice regenerates them |
| L6 | gemini | minor | Checks in `parse` miss saved encounter state | fixed | Checks live in `check_source`, called by `parse` and `check_homebrew_list` |
| L7 | claude | minor | Old files' flags in `notes` show nowhere; consequence unstated | fixed | Stated in Existing entries |
| L8 | claude | minor | "Only the version stamp moves" is asserted, not shown | declined | A decision ticket can't regenerate baselines; the engine slices verify it when they regenerate |

## Surfaced tickets

1. Intake flags field on spell entries | task (engine) | blocked by none
2. Intake flags in batch reports and log headers | task (engine) | blocked by Intake flags field on spell entries
3. Skill: intake flags field | task (docs) | blocked by Intake flags field on spell entries, Intake flags in batch reports and log headers
