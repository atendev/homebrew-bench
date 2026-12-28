
### before, bane (7,405 samples)

bench 67%, libc.so.6 33%, libm.so.6 0%

| Self | Function |
|---|---|
| 10.2% | `fun_162360` |
| 4.4% | `fun_162ac0` |
| 4.2% | `_libc_free` |
| 4.0% | `fun_a0fe0` |
| 3.6% | `<std::hash::random::RandomState as core::hash::BuildHasher>::hash_one` |
| 3.4% | `<bench_core::encounter::EncounterState>::modifiers_on` |
| 3.3% | `malloc` |
| 3.2% | `<core::hash::sip::Hasher<core::hash::sip::Sip13Rounds> as core::hash::Hasher>::write` |
| 2.7% | `<bench_core::tactics::Ctx>::effect_value` |
| 2.2% | `bench_core::engine::rolls::disposition_with` |
| 2.1% | `core::ptr::drop_glue` |
| 2.1% | `fun_162a30` |
| 1.9% | `<core::iter::adapters::map::Map<core::iter::adapters::filter::Filter<core::iter::adapters::f...` |
| 1.6% | `<bench_core::spell::SpellBook>::get` |
| 1.4% | `<bench_core::effect::Effect as core::clone::Clone>::clone` |

| With callees | Function |
|---|---|
| 87.1% | `<bench_core::spell_lift::LiftRun>::pair` |
| 87.1% | `bench_core::baseline::run_parallel::<bench_core::spell_lift::Job, bench_core::spell_lift::Pa...` |
| 86.9% | `<std::thread::lifecycle::spawn_unchecked<bench_core::baseline::run_parallel<bench_core::spel...` |
| 86.8% | `bench_core::spell_lift::member_fights` |
| 86.2% | `bench_core::batch::fight::run_fights` |
| 85.2% | `bench_core::batch::fight::fight` |
| 84.4% | `bench_core::baseline::run_parallel::<(u8, u64), bench_core::batch::FightResult, bench_core::...` |
| 84.4% | `bench_core::baseline::run_parallel` |
| 84.4% | `bench_core::batch::fight::play` |
| 67.7% | `bench_core::tactics::choose` |
| 64.0% | `<bench_core::tactics::Ctx>::plan_for_inner` |
| 63.5% | `<bench_core::tactics::Ctx>::plan_written` |

### before, curve (35,243 samples)

bench 57%, libc.so.6 43%, libm.so.6 0%

| Self | Function |
|---|---|
| 8.4% | `fun_a0fe0` |
| 5.9% | `malloc` |
| 5.6% | `fun_162360` |
| 5.5% | `_libc_free` |
| 5.4% | `fun_162ac0` |
| 3.2% | `core::ptr::drop_glue` |
| 2.8% | `fun_9ebd0` |
| 2.5% | `fun_162a30` |
| 2.3% | `<core::hash::sip::Hasher<core::hash::sip::Sip13Rounds> as core::hash::Hasher>::write` |
| 2.3% | `<std::hash::random::RandomState as core::hash::BuildHasher>::hash_one` |
| 2.2% | `fun_a02e0` |
| 2.2% | `fun_9eaf0` |
| 1.8% | `<bench_core::encounter::EncounterState>::modifiers_on` |
| 1.6% | `<alloc::collections::btree::map::BTreeMap<alloc::string::String, serde_json::value::Value>>:...` |
| 1.4% | `<alloc::string::String as core::clone::Clone>::clone` |

| With callees | Function |
|---|---|
| 97.7% | `bench_core::baseline::run_parallel::<&bench_core::stat_block::StatBlock, bench_core::baselin...` |
| 97.6% | `<std::thread::lifecycle::spawn_unchecked<bench_core::baseline::run_parallel<&bench_core::sta...` |
| 92.0% | `bench_core::batch::fight::run_fights` |
| 71.6% | `bench_core::batch::fight::play` |
| 71.6% | `bench_core::baseline::run_parallel` |
| 71.6% | `bench_core::baseline::run_parallel::<(u8, u64), bench_core::batch::FightResult, bench_core::...` |
| 71.5% | `bench_core::batch::fight::fight` |
| 44.1% | `bench_core::tactics::choose` |
| 38.7% | `<bench_core::tactics::Ctx>::plan_for_inner` |
| 37.9% | `<bench_core::tactics::Ctx>::plan_written` |
| 18.6% | `<alloc::collections::btree::map::BTreeMap<u8, bench_core::encounter::Template> as core::iter...` |
| 18.5% | `<alloc::vec::Vec<(u8, bench_core::encounter::Template)> as alloc::vec::spec_from_iter::SpecF...` |

### after, bane (6,718 samples)

bench 66%, libc.so.6 33%, ? 0%

| Self | Function |
|---|---|
| 8.1% | `fun_162360` |
| 4.9% | `fun_a0fe0` |
| 4.6% | `malloc` |
| 4.4% | `_libc_free` |
| 3.9% | `fun_162ac0` |
| 3.1% | `<bench_core::tactics::Ctx>::effect_value` |
| 2.6% | `core::ptr::drop_glue` |
| 2.6% | `<core::iter::adapters::map::Map<core::iter::adapters::filter::Filter<core::iter::adapters::f...` |
| 2.2% | `<core::hash::sip::Hasher<core::hash::sip::Sip13Rounds> as core::hash::Hasher>::write` |
| 1.9% | `bench_core::engine::rolls::disposition_with` |
| 1.8% | `<std::hash::random::RandomState as core::hash::BuildHasher>::hash_one` |
| 1.7% | `fun_162a30` |
| 1.5% | `<bench_core::effect::Effect as core::clone::Clone>::clone` |
| 1.4% | `fun_a02e0` |
| 1.3% | `<bench_core::spell::SpellBook>::get` |

| With callees | Function |
|---|---|
| 84.7% | `bench_core::baseline::run_parallel::<bench_core::spell_lift::Job, bench_core::spell_lift::Pa...` |
| 84.7% | `<bench_core::spell_lift::LiftRun>::pair` |
| 84.5% | `<std::thread::lifecycle::spawn_unchecked<bench_core::baseline::run_parallel<bench_core::spel...` |
| 83.1% | `bench_core::spell_lift::member_fights` |
| 82.4% | `bench_core::batch::fight::run_fights` |
| 81.1% | `bench_core::batch::fight::fight` |
| 80.3% | `bench_core::baseline::run_parallel` |
| 80.3% | `bench_core::baseline::run_parallel::<(u8, u64), bench_core::batch::FightResult, bench_core::...` |
| 80.3% | `bench_core::batch::fight::play` |
| 61.7% | `bench_core::tactics::choose` |
| 57.5% | `<bench_core::tactics::Ctx>::plan_for_inner` |
| 57.0% | `<bench_core::tactics::Ctx>::plan_written` |

### after, curve (33,309 samples)

bench 57%, libc.so.6 43%, libm.so.6 0%

| Self | Function |
|---|---|
| 8.7% | `fun_a0fe0` |
| 6.5% | `malloc` |
| 5.7% | `_libc_free` |
| 5.6% | `fun_162ac0` |
| 4.4% | `fun_162360` |
| 3.9% | `core::ptr::drop_glue` |
| 3.1% | `fun_9ebd0` |
| 2.4% | `fun_162a30` |
| 2.4% | `fun_a02e0` |
| 2.2% | `fun_9eaf0` |
| 1.8% | `<core::hash::sip::Hasher<core::hash::sip::Sip13Rounds> as core::hash::Hasher>::write` |
| 1.6% | `<alloc::collections::btree::map::BTreeMap<alloc::string::String, serde_json::value::Value>>:...` |
| 1.6% | `<alloc::string::String as core::clone::Clone>::clone` |
| 1.5% | `<bench_core::tactics::Ctx>::effect_value` |
| 1.4% | `<std::hash::random::RandomState as core::hash::BuildHasher>::hash_one` |

| With callees | Function |
|---|---|
| 97.5% | `bench_core::baseline::run_parallel::<&bench_core::stat_block::StatBlock, bench_core::baselin...` |
| 97.5% | `<std::thread::lifecycle::spawn_unchecked<bench_core::baseline::run_parallel<&bench_core::sta...` |
| 91.5% | `bench_core::batch::fight::run_fights` |
| 69.8% | `bench_core::baseline::run_parallel::<(u8, u64), bench_core::batch::FightResult, bench_core::...` |
| 69.8% | `bench_core::batch::fight::play` |
| 69.8% | `bench_core::baseline::run_parallel` |
| 69.7% | `bench_core::batch::fight::fight` |
| 41.6% | `bench_core::tactics::choose` |
| 36.0% | `<bench_core::tactics::Ctx>::plan_for_inner` |
| 35.3% | `<bench_core::tactics::Ctx>::plan_written` |
| 19.5% | `<alloc::vec::Vec<(u8, bench_core::encounter::Template)> as alloc::vec::spec_from_iter::SpecF...` |
| 19.4% | `<core::iter::adapters::map::Map<core::slice::iter::Iter<u8>, bench_core::batch::fight::templ...` |
