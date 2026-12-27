use std::cell::RefCell;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

pub const NAMES: [&str; 10] = ["ranked_opponents_keeping", "bearer_value", "rider_value", "rounds_left", "action_value", "threat", "damage_threat", "dice_mean", "parse_dice", "decide_total"];
static SELF_NS: [AtomicU64; 10] = [const { AtomicU64::new(0) }; 10];
static INCL_NS: [AtomicU64; 10] = [const { AtomicU64::new(0) }; 10];
static CALLS: [AtomicU64; 10] = [const { AtomicU64::new(0) }; 10];
thread_local! { static CHILD: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) }; }

pub struct Guard { id: usize, start: Instant }
pub fn guard(id: usize) -> Guard {
    CALLS[id].fetch_add(1, Relaxed);
    CHILD.with(|c| c.borrow_mut().push(0));
    Guard { id, start: Instant::now() }
}
pub fn count(id: usize) { CALLS[id].fetch_add(1, Relaxed); }
impl Drop for Guard {
    fn drop(&mut self) {
        let el = self.start.elapsed().as_nanos() as u64;
        let child = CHILD.with(|c| { let mut c = c.borrow_mut(); let ch = c.pop().unwrap_or(0); if let Some(p) = c.last_mut() { *p += el; } ch });
        SELF_NS[self.id].fetch_add(el.saturating_sub(child), Relaxed);
        INCL_NS[self.id].fetch_add(el, Relaxed);
    }
}
pub fn report() {
    let t = Instant::now();
    let mut acc = 0.0;
    for i in 0..20_000_000u32 { acc += crate::effect::dice_mean(std::hint::black_box(if i & 1 == 0 { "2d6" } else { "1d8" })); }
    let ns = t.elapsed().as_nanos() as f64 / 20_000_000.0;
    eprintln!("PROBE dice_mean microbench {ns:.2} ns/call (acc {acc})");
    for (i, n) in NAMES.iter().enumerate() {
        eprintln!("PROBE {n:28} calls {:>12} self_ms {:>9} incl_ms {:>9}", CALLS[i].load(Relaxed), SELF_NS[i].load(Relaxed) / 1_000_000, INCL_NS[i].load(Relaxed) / 1_000_000);
    }
}
