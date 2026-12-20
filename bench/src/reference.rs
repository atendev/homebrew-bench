//! The reference data embedded by `build.rs` (ADR 0013), handed to the engine.

use crate::cli::Commands;

include!(concat!(env!("OUT_DIR"), "/reference_data.rs"));

/// Baseline maintenance reads the checkout's `data` folder, so an edit shows without a rebuild.
/// Every other command, and a baseline command outside a checkout, reads the embedded copy.
pub fn install(command: &Option<Commands>) {
    let disk = matches!(command, Some(Commands::Baseline { .. })).then(checkout_data).flatten();
    bench_core::embedded::install(disk.unwrap_or(REFERENCE));
}

fn checkout_data() -> Option<bench_core::embedded::ReferenceData> {
    let cwd = std::env::current_dir().ok()?;
    let data = cwd.ancestors().map(|dir| dir.join("data")).find(|dir| dir.join("baseline").is_dir())?;
    bench_core::embedded::load_disk(&data)
}
