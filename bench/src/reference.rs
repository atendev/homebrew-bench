//! The baseline tables embedded by `build.rs` (ADR 0013), handed to the engine.

include!(concat!(env!("OUT_DIR"), "/reference_data.rs"));

pub fn install() {
    bench_core::embedded::install(REFERENCE);
}
