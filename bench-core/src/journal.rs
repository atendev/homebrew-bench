//! The row journal: a local crash log of finished generator rows, and the atomic write of the final table.
//!
//! A generator appends one JSON line per finished row to `<out>.journal.jsonl`. A restarted run reuses every
//! line whose digest matches the run's inputs and runs the rest. The journal is never a source of truth:
//! it is git-ignored and deleted once the final table is renamed into place (ADR 0033).

use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::batch::BatchError;

#[derive(Serialize)]
struct Line<'a, R> {
    id: &'a str,
    digest: &'a str,
    result: &'a R,
}

#[derive(Deserialize)]
struct StoredLine {
    id: String,
    digest: String,
    result: Value,
}

/// The journal flushes to disk once this many rows are unsynced, or once a row is appended after this long
/// since the last flush, and at the end of each `run_journaled` phase.
const SYNC_EVERY_ROWS: usize = 256;
const SYNC_EVERY: Duration = Duration::from_secs(5);

struct Appender {
    file: File,
    unsynced: usize,
    last_sync: Instant,
}

impl Appender {
    fn sync(&mut self) -> std::io::Result<()> {
        self.file.sync_data()?;
        self.unsynced = 0;
        self.last_sync = Instant::now();
        Ok(())
    }
}

/// Finished rows of one generator run, keyed by row id.
pub struct Journal {
    path: PathBuf,
    digest: String,
    file: Mutex<Appender>,
    stored: BTreeMap<String, Value>,
    ignored: usize,
    reused: AtomicUsize,
    ran: AtomicUsize,
}

/// The journal file that belongs to `out`.
pub fn journal_path(out: &Path) -> PathBuf {
    sibling(out, ".journal.jsonl")
}

fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.file_name().map(|n| n.to_os_string()).unwrap_or_default();
    name.push(suffix);
    path.with_file_name(name)
}

fn io_error(what: &str, path: &Path, e: std::io::Error) -> BatchError {
    BatchError::Io(format!("cannot {what} {}: {e}", path.display()))
}

impl Journal {
    /// Open the journal beside `out`. Lines whose digest differs from `digest`, and a torn last line, are
    /// dropped. `discard` starts clean.
    pub fn open(out: &Path, digest: String, discard: bool) -> Result<Self, BatchError> {
        let path = journal_path(out);
        if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir).map_err(|e| io_error("create", dir, e))?;
        }
        let mut stored = BTreeMap::new();
        let mut ignored = 0;
        if discard {
            let _ = std::fs::remove_file(&path);
        } else if let Ok(bytes) = std::fs::read(&path) {
            for line in String::from_utf8_lossy(&bytes).lines().filter(|l| !l.trim().is_empty()) {
                match serde_json::from_str::<StoredLine>(line) {
                    Ok(row) if row.digest == digest => {
                        stored.insert(row.id, row.result);
                    }
                    _ => ignored += 1,
                }
            }
        }
        let kept: String = stored.iter().map(|(id, result)| encode(&Line { id, digest: &digest, result })).collect();
        write_atomic(&path, kept.as_bytes())?;
        let file = OpenOptions::new().append(true).open(&path).map_err(|e| io_error("open", &path, e))?;
        Ok(Self { path, digest, file: Mutex::new(Appender { file, unsynced: 0, last_sync: Instant::now() }), stored, ignored, reused: AtomicUsize::new(0), ran: AtomicUsize::new(0) })
    }

    /// Rows found in the journal that match this run.
    pub fn found(&self) -> usize {
        self.stored.len()
    }

    /// Journal lines dropped because their digest did not match this run, or because they were torn.
    pub fn ignored(&self) -> usize {
        self.ignored
    }

    /// Rows reused from the journal and rows run so far.
    pub fn counts(&self) -> (usize, usize) {
        (self.reused.load(Ordering::SeqCst), self.ran.load(Ordering::SeqCst))
    }

    /// The stored result for `id`. A result that no longer parses as `R` counts as absent.
    pub(crate) fn take<R: DeserializeOwned>(&self, id: &str) -> Option<R> {
        let row = serde_json::from_value(self.stored.get(id)?.clone()).ok()?;
        self.reused.fetch_add(1, Ordering::SeqCst);
        Some(row)
    }

    /// Append a finished row. The write reaches the OS at once, so a killed process loses no row. The flush to
    /// disk is batched (see `SYNC_EVERY_ROWS`), so a power cut can lose the rows since the last flush; they run
    /// again on the next start.
    pub(crate) fn record<R: Serialize>(&self, id: &str, result: &R) -> Result<(), BatchError> {
        let line = encode(&Line { id, digest: &self.digest, result });
        let mut appender = self.file.lock().expect("lock");
        let appended = appender.file.write_all(line.as_bytes()).and_then(|()| {
            appender.unsynced += 1;
            if appender.unsynced >= SYNC_EVERY_ROWS || appender.last_sync.elapsed() >= SYNC_EVERY { appender.sync() } else { Ok(()) }
        });
        appended.map_err(|e| io_error("append to", &self.path, e))?;
        self.ran.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    /// Flush every appended row to disk now.
    pub fn sync(&self) -> Result<(), BatchError> {
        self.file.lock().expect("lock").sync().map_err(|e| io_error("sync", &self.path, e))
    }

    /// Delete the journal. Call it after the final table is in place.
    pub fn finish(self) -> Result<(), BatchError> {
        self.file.lock().expect("lock").unsynced = 0;
        std::fs::remove_file(&self.path).map_err(|e| io_error("remove", &self.path, e))
    }
}

impl Drop for Journal {
    fn drop(&mut self) {
        let Ok(mut appender) = self.file.lock() else { return };
        if appender.unsynced > 0 {
            let _ = appender.sync();
        }
    }
}

fn encode<R: Serialize>(line: &Line<R>) -> String {
    let mut text = serde_json::to_string(line).expect("journal rows serialize");
    text.push('\n');
    text
}

/// Write `bytes` to a temp file beside `path`, flush it to disk and rename it over `path`. A kill at any
/// point leaves the old file intact.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), BatchError> {
    let tmp = sibling(path, &format!(".tmp-{}", std::process::id()));
    let written = File::create(&tmp).and_then(|mut f| f.write_all(bytes).and_then(|()| f.sync_all())).and_then(|()| std::fs::rename(&tmp, path));
    written.map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        io_error("write", path, e)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::testing::TempDir;

    fn scratch(name: &str) -> TempDir {
        TempDir::new(&format!("journal-{name}"))
    }

    #[test]
    fn a_reopened_journal_hands_back_the_rows_it_recorded() {
        let dir = scratch("reopen");
        let out = dir.path().join("curve.json");
        let first = Journal::open(&out, "d1".into(), false).unwrap();
        first.record("a", &vec![1, 2]).unwrap();
        first.record("b", &vec![3]).unwrap();
        drop(first);
        let second = Journal::open(&out, "d1".into(), false).unwrap();
        assert_eq!(second.found(), 2);
        assert_eq!(second.take::<Vec<i32>>("a"), Some(vec![1, 2]));
        assert_eq!(second.take::<Vec<i32>>("c"), None);
        assert_eq!(second.counts(), (1, 0));
    }

    fn unsynced(journal: &Journal) -> usize {
        journal.file.lock().unwrap().unsynced
    }

    #[test]
    fn the_journal_flushes_once_per_batch_of_rows_and_on_demand() {
        let dir = scratch("batch");
        let journal = Journal::open(&dir.path().join("curve.json"), "d".into(), false).unwrap();
        for i in 0..SYNC_EVERY_ROWS - 1 {
            journal.record(&i.to_string(), &i).unwrap();
        }
        assert_eq!(unsynced(&journal), SYNC_EVERY_ROWS - 1, "no flush before the batch is full");
        journal.record("last", &0).unwrap();
        assert_eq!(unsynced(&journal), 0, "the full batch flushes");
        journal.record("next", &0).unwrap();
        assert_eq!(unsynced(&journal), 1);
        journal.sync().unwrap();
        assert_eq!(unsynced(&journal), 0);
    }

    #[test]
    fn a_phase_end_flushes_the_rows_it_ran_and_a_resume_reuses_them_all() {
        let items = items(10);
        let dir = scratch("phase");
        let out = dir.path().join("curve.json");
        let first = Journal::open(&out, "d".into(), false).unwrap();
        square_all(&items, &first, None, &AtomicUsize::new(0)).unwrap();
        assert_eq!(unsynced(&first), 0, "the phase end flushed");
        let stopped = Journal::open(&dir.path().join("other.json"), "d".into(), false).unwrap();
        assert!(square_all(&items, &stopped, Some(7), &AtomicUsize::new(0)).is_err());
        assert_eq!(unsynced(&stopped), 0, "a stopped phase flushed too");
        assert_eq!(stopped.counts().1, 7, "rows 0 to 6 ran before the stop");
        drop((first, stopped));
        let resumed = Journal::open(&out, "d".into(), false).unwrap();
        assert_eq!(resumed.found(), 10);
    }

    #[test]
    fn a_dropped_journal_flushes_and_a_reopen_finds_every_row_of_a_partial_batch() {
        let dir = scratch("drop");
        let out = dir.path().join("curve.json");
        let first = Journal::open(&out, "d".into(), false).unwrap();
        for i in 0..10 {
            first.record(&i.to_string(), &i).unwrap();
        }
        assert_eq!(unsynced(&first), 10);
        drop(first);
        assert_eq!(Journal::open(&out, "d".into(), false).unwrap().found(), 10);
    }

    #[test]
    fn rows_with_another_digest_are_ignored_and_dropped() {
        let dir = scratch("digest");
        let out = dir.path().join("curve.json");
        let first = Journal::open(&out, "old".into(), false).unwrap();
        first.record("a", &1).unwrap();
        drop(first);
        let second = Journal::open(&out, "new".into(), false).unwrap();
        assert_eq!((second.found(), second.ignored()), (0, 1));
        assert_eq!(second.take::<i32>("a"), None);
        assert!(!std::fs::read_to_string(journal_path(&out)).unwrap().contains("\"old\""));
    }

    #[test]
    fn a_torn_last_line_is_dropped_and_the_next_row_starts_on_its_own_line() {
        let dir = scratch("torn");
        let out = dir.path().join("curve.json");
        let first = Journal::open(&out, "d".into(), false).unwrap();
        first.record("a", &1).unwrap();
        drop(first);
        let mut torn = OpenOptions::new().append(true).open(journal_path(&out)).unwrap();
        torn.write_all(b"{\"id\":\"b\",\"dig\xE2\x82").unwrap();
        drop(torn);
        let second = Journal::open(&out, "d".into(), false).unwrap();
        assert_eq!((second.found(), second.ignored()), (1, 1));
        second.record("c", &3).unwrap();
        drop(second);
        let third = Journal::open(&out, "d".into(), false).unwrap();
        assert_eq!(third.found(), 2);
    }

    #[test]
    fn discard_starts_clean() {
        let dir = scratch("discard");
        let out = dir.path().join("curve.json");
        let first = Journal::open(&out, "d".into(), false).unwrap();
        first.record("a", &1).unwrap();
        drop(first);
        let second = Journal::open(&out, "d".into(), true).unwrap();
        assert_eq!(second.found(), 0);
    }

    #[test]
    fn a_disk_error_is_an_io_error() {
        let dir = scratch("io");
        std::fs::write(dir.path().join("blocker"), b"").unwrap();
        let err = Journal::open(&dir.path().join("blocker").join("curve.json"), "d".into(), false).err().expect("the parent is a file");
        assert!(matches!(err, BatchError::Io(_)), "{err:?}");
    }

    #[test]
    fn finish_removes_the_journal() {
        let dir = scratch("finish");
        let out = dir.path().join("curve.json");
        let journal = Journal::open(&out, "d".into(), false).unwrap();
        journal.finish().unwrap();
        assert!(!journal_path(&out).exists());
    }

    fn items(n: u32) -> Vec<String> {
        (0..n).map(|i| i.to_string()).collect()
    }

    fn square_all(items: &[String], journal: &Journal, fail_at: Option<u32>, calls: &AtomicUsize) -> Result<Vec<u32>, BatchError> {
        let work = |item: &String| {
            calls.fetch_add(1, Ordering::SeqCst);
            let n: u32 = item.parse().unwrap();
            if Some(n) == fail_at {
                return Err(BatchError::Invalid("stopped".into()));
            }
            Ok(n * n)
        };
        crate::baseline::run_journaled(items, 1, |s: &String| s.as_str(), work, &|_, _, _| {}, Some(journal), "row")
    }

    #[test]
    fn a_stopped_run_resumes_from_its_journal_and_matches_an_uninterrupted_run() {
        let items = items(8);
        let dir = scratch("resume");
        let out = dir.path().join("curve.json");
        let stopped = Journal::open(&out, "d".into(), false).unwrap();
        assert!(square_all(&items, &stopped, Some(5), &AtomicUsize::new(0)).is_err());
        drop(stopped);

        let calls = AtomicUsize::new(0);
        let resumed = Journal::open(&out, "d".into(), false).unwrap();
        assert_eq!(resumed.found(), 5);
        let rows = square_all(&items, &resumed, None, &calls).unwrap();
        assert_eq!(calls.load(Ordering::SeqCst), 3, "only rows 5 to 7 run again");
        assert_eq!(resumed.counts(), (5, 3));

        let clean_dir = scratch("clean");
        let clean = Journal::open(&clean_dir.path().join("curve.json"), "d".into(), false).unwrap();
        assert_eq!(rows, square_all(&items, &clean, None, &AtomicUsize::new(0)).unwrap());
    }

    #[test]
    fn a_row_journaled_under_other_inputs_is_not_reused() {
        let items = items(4);
        let dir = scratch("stale");
        let out = dir.path().join("curve.json");
        let old = Journal::open(&out, "fights=1".into(), false).unwrap();
        square_all(&items, &old, None, &AtomicUsize::new(0)).unwrap();
        drop(old);

        let calls = AtomicUsize::new(0);
        let now = Journal::open(&out, "fights=2".into(), false).unwrap();
        square_all(&items, &now, None, &calls).unwrap();
        assert_eq!(calls.load(Ordering::SeqCst), 4, "every row runs again");
        assert_eq!(now.counts(), (0, 4));
    }

    #[cfg(unix)]
    #[test]
    fn the_atomic_write_replaces_the_file_instead_of_truncating_it() {
        let dir = scratch("atomic");
        let out = dir.path().join("table.json");
        std::fs::write(&out, "old\n").unwrap();
        let keeper = dir.path().join("old-inode");
        std::fs::hard_link(&out, &keeper).unwrap();
        write_atomic(&out, b"new\n").unwrap();
        assert_eq!(std::fs::read_to_string(&out).unwrap(), "new\n");
        assert_eq!(std::fs::read_to_string(&keeper).unwrap(), "old\n");
        let leftovers: Vec<_> = std::fs::read_dir(dir.path()).unwrap().map(|e| e.unwrap().file_name()).filter(|n| n.to_string_lossy().contains(".tmp-")).collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
    }

    #[test]
    fn a_failed_atomic_write_leaves_the_old_file_and_no_temp_file() {
        let dir = scratch("failed");
        let out = dir.path().join("table.json");
        std::fs::create_dir(&out).unwrap();
        assert!(write_atomic(&out, b"new").is_err());
        assert!(out.is_dir());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }
}
