//! Remembers what each log folder held, so that an unchanged folder isn't listed again.
//!
//! Listing is work for one thread per folder, and a busy Claude Code project can hold 13,000 logs.
//! A folder's change time (`ctime`) moves whenever something in it is added, removed or renamed,
//! and unlike its modification time no program can set it, so `rsync -a` or `touch` can't hide a
//! new log. If it hasn't moved, the names known from last time are still right.
//!
//! Only names are kept here. Every log's own size and time are still checked on every run.
//! The file is only a shortcut: without it, or when any of it looks wrong, folders are listed.

use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use rayon::prelude::*;

const MAGIC: &[u8; 8] = b"TULIST01";
/// A folder that changed this recently could change again without its time moving, because some
/// file systems only keep whole seconds or two-second steps.
const SETTLE_NS: i64 = 3_000_000_000;

/// The names in one folder that matter: folders to go into and logs to read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Folder {
    /// Nanoseconds since 1970, or 0 when the folder has to be listed next time.
    changed: i64,
    dirs: Vec<Vec<u8>>,
    logs: Vec<Vec<u8>>,
}

/// What is known about the folders under one root.
#[derive(Debug, Default)]
pub(super) struct Listing {
    path: Option<PathBuf>,
    /// The rules the names were chosen by. Names chosen by other rules are of no use.
    rules: u64,
    known: HashMap<Vec<u8>, Folder>,
}

fn now_ns() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_nanos()).unwrap_or(i64::MAX))
}

/// When a folder last changed, or `None` when it isn't a folder. Only the root may be a link.
fn changed_at(path: &Path, is_root: bool) -> Option<i64> {
    let meta = if is_root {
        std::fs::metadata(path).ok()?
    } else {
        std::fs::symlink_metadata(path).ok()?
    };
    meta.is_dir()
        .then(|| meta.ctime().saturating_mul(1_000_000_000) + meta.ctime_nsec())
}

impl Listing {
    /// Loads the names kept in `path`, if they were chosen by the same `rules`. With `relist` it
    /// starts from nothing, lists everything and replaces what was kept.
    pub(super) fn load(path: PathBuf, rules: u64, relist: bool) -> Self {
        let known = (!relist)
            .then(|| std::fs::read(&path).ok())
            .flatten()
            .and_then(|data| decode(&data, rules))
            .unwrap_or_default();
        Self {
            path: Some(path),
            rules,
            known,
        }
    }

    /// Every log under `root`. `keep_dir` and `keep_log` choose what matters; they get the full
    /// path, and `keep_log` only ever sees regular files.
    pub(super) fn logs(
        &mut self,
        root: &Path,
        keep_dir: &(impl Fn(&Path) -> bool + Sync),
        keep_log: &(impl Fn(&Path) -> bool + Sync),
    ) -> Vec<PathBuf> {
        let mut before = std::mem::take(&mut self.known);
        let known_before = before.len();
        let root_key = root.as_os_str().as_bytes();
        let now = now_ns();
        let mut next: HashMap<Vec<u8>, Folder> = HashMap::with_capacity(before.len() + 1);
        let mut out = Vec::new();
        let mut dirty = false;

        // Ask all known folders at once whether they changed, then walk down from the root.
        let same: HashSet<Vec<u8>> = before
            .par_iter()
            .filter(|(path, folder)| {
                let dir = Path::new(OsStr::from_bytes(path));
                folder.changed != 0
                    && changed_at(dir, path.as_slice() == root_key) == Some(folder.changed)
            })
            .map(|(path, _)| path.clone())
            .collect();

        let mut level = vec![root.to_path_buf()];
        while !level.is_empty() {
            let found: Vec<(PathBuf, Option<Folder>, bool)> = level
                .into_par_iter()
                .map(|dir| {
                    if same.contains(dir.as_os_str().as_bytes()) {
                        return (dir, None, false);
                    }
                    let folder = list(&dir, dir == root, now, keep_dir, keep_log);
                    (dir, folder, true)
                })
                .collect();

            level = Vec::new();
            for (dir, fresh, listed) in found {
                let key = dir.as_os_str().as_bytes().to_vec();
                let old = before.remove(&key);
                dirty |= listed && old != fresh;
                let Some(folder) = (if listed { fresh } else { old }) else {
                    continue;
                };
                level.extend(folder.dirs.iter().map(|n| dir.join(OsStr::from_bytes(n))));
                out.extend(folder.logs.iter().map(|n| dir.join(OsStr::from_bytes(n))));
                next.insert(key, folder);
            }
        }
        dirty |= next.len() != known_before;
        self.known = next;
        if dirty {
            self.save();
        }
        out
    }

    fn save(&self) {
        let Some(path) = &self.path else { return };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        // Another run may be saving too: each writes its own file, and the last rename wins.
        let temp = path.with_extension(format!("{}.tmp", std::process::id()));
        if std::fs::write(&temp, encode(&self.known, self.rules)).is_err()
            || std::fs::rename(&temp, path).is_err()
        {
            let _ = std::fs::remove_file(&temp);
        }
    }
}

/// Lists one folder. `None` when it can't be read, so that nothing is remembered about it.
fn list(
    dir: &Path,
    is_root: bool,
    now: i64,
    keep_dir: &(impl Fn(&Path) -> bool + Sync),
    keep_log: &(impl Fn(&Path) -> bool + Sync),
) -> Option<Folder> {
    // The time from before the listing, so that a log added meanwhile is found next time.
    let changed = changed_at(dir, is_root)?;
    let mut folder = Folder {
        changed: if now.saturating_sub(changed) > SETTLE_NS {
            changed
        } else {
            0
        },
        ..Folder::default()
    };
    for entry in std::fs::read_dir(dir).ok()? {
        let Ok(entry) = entry else {
            folder.changed = 0;
            continue;
        };
        let Ok(kind) = entry.file_type() else {
            folder.changed = 0;
            continue;
        };
        let path = entry.path();
        if kind.is_dir() {
            if keep_dir(&path) {
                folder.dirs.push(entry.file_name().as_bytes().to_vec());
            }
        } else if kind.is_file() && keep_log(&path) {
            folder.logs.push(entry.file_name().as_bytes().to_vec());
        }
    }
    folder.dirs.sort_unstable();
    folder.logs.sort_unstable();
    Some(folder)
}

/// FNV-1a over eight bytes at a time: enough to notice a damaged file, and quick for a big one.
fn checksum(data: &[u8]) -> u64 {
    let step = |sum: u64, word: u64| (sum ^ word).wrapping_mul(0x0100_0000_01b3).rotate_left(29);
    let words = data.chunks_exact(8);
    let rest = words.remainder();
    let sum = words.fold(data.len() as u64, |sum, word| {
        step(sum, u64::from_le_bytes(word.try_into().unwrap_or_default()))
    });
    rest.iter().fold(sum, |sum, b| step(sum, u64::from(*b)))
}

fn put(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(bytes);
}

fn encode(known: &HashMap<Vec<u8>, Folder>, rules: u64) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&rules.to_le_bytes());
    out.extend_from_slice(&(known.len() as u32).to_le_bytes());
    for (path, folder) in known {
        put(&mut out, path);
        out.extend_from_slice(&folder.changed.to_le_bytes());
        for names in [&folder.dirs, &folder.logs] {
            out.extend_from_slice(&(names.len() as u32).to_le_bytes());
            for name in names {
                put(&mut out, name);
            }
        }
    }
    let sum = checksum(&out);
    out.extend_from_slice(&sum.to_le_bytes());
    out
}

fn decode(data: &[u8], rules: u64) -> Option<HashMap<Vec<u8>, Folder>> {
    let (body, sum) = data.split_at_checked(data.len().checked_sub(8)?)?;
    if checksum(body).to_le_bytes() != sum {
        return None;
    }
    let mut at = 0usize;
    let mut take = |n: usize| {
        let part = body.get(at..at.checked_add(n)?)?;
        at += n;
        Some(part)
    };
    if take(8)? != MAGIC || u64::from_le_bytes(take(8)?.try_into().ok()?) != rules {
        return None;
    }
    let count = u32::from_le_bytes(take(4)?.try_into().ok()?) as usize;
    let mut known = HashMap::with_capacity(count.min(1 << 16));
    for _ in 0..count {
        let len = u32::from_le_bytes(take(4)?.try_into().ok()?) as usize;
        let path = take(len)?.to_vec();
        let changed = i64::from_le_bytes(take(8)?.try_into().ok()?);
        let mut lists = [Vec::new(), Vec::new()];
        for names in &mut lists {
            let n = u32::from_le_bytes(take(4)?.try_into().ok()?) as usize;
            names.reserve(n.min(1 << 16));
            for _ in 0..n {
                let len = u32::from_le_bytes(take(4)?.try_into().ok()?) as usize;
                names.push(take(len)?.to_vec());
            }
        }
        let [dirs, logs] = lists;
        known.insert(
            path,
            Folder {
                changed,
                dirs,
                logs,
            },
        );
    }
    Some(known)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tu-listing-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("root/a/b")).unwrap();
        dir
    }

    fn names(listing: &mut Listing, root: &Path) -> Vec<String> {
        let mut out: Vec<String> = listing
            .logs(root, &|d| !d.ends_with("skip"), &|f| {
                f.extension().is_some_and(|e| e == "jsonl")
            })
            .iter()
            .map(|p| p.strip_prefix(root).unwrap().display().to_string())
            .collect();
        out.sort();
        out
    }

    /// Makes every folder look as if it had been left alone for a while.
    fn settle(listing: &mut Listing) {
        for (path, folder) in &mut listing.known {
            folder.changed = changed_at(Path::new(OsStr::from_bytes(path)), false).unwrap();
        }
    }

    #[test]
    fn finds_added_moved_and_deleted_logs() {
        let dir = temp("changes");
        let root = dir.join("root");
        std::fs::write(root.join("one.jsonl"), "").unwrap();
        std::fs::write(root.join("a/two.jsonl"), "").unwrap();
        std::fs::write(root.join("a/b/notes.txt"), "").unwrap();
        std::fs::create_dir(root.join("skip")).unwrap();
        std::fs::write(root.join("skip/hidden.jsonl"), "").unwrap();

        let mut listing = Listing::default();
        assert_eq!(names(&mut listing, &root), ["a/two.jsonl", "one.jsonl"]);
        settle(&mut listing);
        assert_eq!(names(&mut listing, &root), ["a/two.jsonl", "one.jsonl"]);

        // A new log in a folder whose modification time is put back, as `rsync -a` does.
        let time = std::fs::metadata(root.join("a/b"))
            .unwrap()
            .modified()
            .unwrap();
        std::fs::write(root.join("a/b/three.jsonl"), "").unwrap();
        std::fs::File::open(root.join("a/b"))
            .unwrap()
            .set_modified(time)
            .unwrap();
        std::fs::rename(root.join("one.jsonl"), root.join("a/one.jsonl")).unwrap();
        assert_eq!(
            names(&mut listing, &root),
            ["a/b/three.jsonl", "a/one.jsonl", "a/two.jsonl"]
        );
        settle(&mut listing);
        std::fs::remove_dir_all(root.join("a/b")).unwrap();
        assert_eq!(names(&mut listing, &root), ["a/one.jsonl", "a/two.jsonl"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unchanged_folders_are_not_listed_and_recent_ones_are() {
        let dir = temp("shortcut");
        let root = dir.join("root");
        let mut listing = Listing::default();
        assert!(names(&mut listing, &root).is_empty());
        // Everything here is seconds old, so nothing may be taken for unchanged.
        assert!(listing.known.values().all(|f| f.changed == 0));
        settle(&mut listing);
        // A made-up name shows that the folder was not read again.
        let key = root.as_os_str().as_bytes().to_vec();
        listing
            .known
            .get_mut(&key)
            .unwrap()
            .logs
            .push(b"ghost.jsonl".to_vec());
        assert_eq!(names(&mut listing, &root), ["ghost.jsonl"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_damaged_or_differently_chosen_listing_is_ignored() {
        let dir = temp("file");
        let root = dir.join("root");
        std::fs::write(root.join("one.jsonl"), "").unwrap();
        let file = dir.join("listing-test.bin");
        let mut listing = Listing::load(file.clone(), 7, false);
        names(&mut listing, &root);
        assert_eq!(Listing::load(file.clone(), 7, false).known, listing.known);
        assert!(Listing::load(file.clone(), 8, false).known.is_empty());

        let mut data = std::fs::read(&file).unwrap();
        for cut in 0..data.len() {
            assert!(decode(&data[..cut], 7).is_none());
        }
        let middle = data.len() / 2;
        data[middle] ^= 1;
        assert!(decode(&data, 7).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
