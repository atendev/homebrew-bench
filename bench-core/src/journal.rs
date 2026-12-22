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

/// Finished rows of one generator run, keyed by row id.
pub struct Journal {
    path: PathBuf,
    digest: String,
    file: Mutex<File>,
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
        Ok(Self { path, digest, file: Mutex::new(file), stored, ignored, reused: AtomicUsize::new(0), ran: AtomicUsize::new(0) })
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

    /// Make a finished row durable before the run goes on.
    pub(crate) fn record<R: Serialize>(&self, id: &str, result: &R) -> Result<(), BatchError> {
        let line = encode(&Line { id, digest: &self.digest, result });
        let mut file = self.file.lock().expect("lock");
        file.write_all(line.as_bytes()).and_then(|()| file.sync_data()).map_err(|e| io_error("append to", &self.path, e))?;
        self.ran.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    /// Delete the journal. Call it after the final table is in place.
    pub fn finish(self) -> Result<(), BatchError> {
        drop(self.file);
        std::fs::remove_file(&self.path).map_err(|e| io_error("remove", &self.path, e))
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
