//! Same as `blood/tu/store.blood`, with the same cache format. It asks for each file's size on its
//! own, like the Blood version does under `--stat-each`.
use crate::claude::*;
use crate::json::BAD;
use memchr::{memmem::Finder, memrchr};
use std::collections::HashMap;
use std::ffi::CString;
use std::hash::{BuildHasherDefault, Hasher};
use std::os::fd::AsRawFd;
use std::os::unix::{ffi::OsStrExt, fs::FileExt};
use std::sync::atomic::{AtomicUsize, Ordering::*};
use std::sync::{Condvar, Mutex};

const MAGIC: u32 = 0x3142_5554;
const HEAD: usize = 40;
pub const EV_BYTES: usize = 52;
const CHUNK: usize = 4_194_304;
const LONGEST_LINE: usize = 10_485_760;
const SKIP_DIRS: [&[u8]; 15] = [
    b".git", b".hg", b".svn", b"node_modules", b"target", b"dist", b"build", b".next", b".turbo", b".cache",
    b"__pycache__", b".venv", b"venv", b"tool-results", b"memory",
];

/// The keys are already hashes, so one multiplication is enough.
#[derive(Default)]
pub struct Mix(u64);
impl Hasher for Mix {
    fn finish(&self) -> u64 { self.0 }
    fn write(&mut self, _: &[u8]) { unreachable!() }
    fn write_u64(&mut self, n: u64) { self.0 = n.wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(26) }
}
pub type U64Map<V> = HashMap<u64, V, BuildHasherDefault<Mix>>;

pub fn run_workers<T: Send>(n: usize, f: impl Fn() -> T + Sync) -> Vec<T> {
    // Blood's runtime asks macOS for this priority on every worker thread; Rust's doesn't.
    let ask = std::env::var_os("TWIN_PLAIN_THREADS").is_none();
    std::thread::scope(|s| {
        let all: Vec<_> = (0..n).map(|_| s.spawn(|| {
            if ask { unsafe { libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_USER_INITIATED, 0) }; }
            f()
        })).collect();
        all.into_iter().map(|h| h.join().unwrap()).collect()
    })
}

pub struct Map { p: *const u8, len: usize }
unsafe impl Sync for Map {}
impl Map {
    fn open(path: &str) -> Map {
        let none = Map { p: std::ptr::null(), len: 0 };
        let Ok(f) = std::fs::File::open(path) else { return none };
        let len = f.metadata().map_or(0, |m| m.len() as usize);
        if len == 0 { return none }
        let p = unsafe { libc::mmap(std::ptr::null_mut(), len, libc::PROT_READ, libc::MAP_PRIVATE, f.as_raw_fd(), 0) };
        if p == libc::MAP_FAILED { none } else { Map { p: p as *const u8, len } }
    }
    pub fn bytes(&self) -> &[u8] { if self.len == 0 { &[] } else { unsafe { std::slice::from_raw_parts(self.p, self.len) } } }
}

pub struct Cache { pub map: Map, index: U64Map<usize>, end: usize }

fn u16_at(d: &[u8], i: usize) -> usize { u16::from_le_bytes(d[i..i + 2].try_into().unwrap()) as usize }
fn u32_at(d: &[u8], i: usize) -> u32 { u32::from_le_bytes(d[i..i + 4].try_into().unwrap()) }
fn u64_at(d: &[u8], i: usize) -> u64 { u64::from_le_bytes(d[i..i + 8].try_into().unwrap()) }
fn path_hash(p: &[u8]) -> u64 { fnv(0xcbf29ce484222325, p) }

impl Cache {
    pub fn open(path: &str) -> Cache {
        let map = Map::open(path);
        let d = map.bytes();
        let mut index = U64Map::with_capacity_and_hasher(d.len() / 1024, Default::default());
        let mut at = 0;
        while at + HEAD <= d.len() {
            let size = u32_at(d, at + 4) as usize;
            if u32_at(d, at) != MAGIC || size < HEAD || at + size > d.len() { break }
            index.insert(path_hash(entry_path(d, at)), at);
            at += size;
        }
        Cache { end: at, index, map }
    }

    pub fn save(&self, path: &str, found: &Found) {
        if found.fresh.is_empty() { return }
        let d = self.map.bytes();
        let live: usize = found.hits.iter().map(|&h| u32_at(d, h + 4) as usize).sum();
        let added = found.fresh.concat();
        let dead = self.end - live;
        if self.end == 0 || self.end < d.len() || dead * 3 > self.end + added.len() {
            let mut all = Vec::with_capacity(live + added.len());
            for &at in &found.hits { all.extend_from_slice(&d[at..at + u32_at(d, at + 4) as usize]) }
            all.extend_from_slice(&added);
            let tmp = format!("{path}.new");
            if std::fs::write(&tmp, &all).is_ok() { let _ = std::fs::rename(&tmp, path); }
        } else if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(path) {
            use std::io::Write;
            if f.lock().is_ok() && f.metadata().is_ok_and(|m| m.len() as usize == self.end) { let _ = f.write_all(&added); }
        }
    }
}

fn entry_path(d: &[u8], at: usize) -> &[u8] { &d[at + HEAD..at + HEAD + u16_at(d, at + 38)] }

pub fn entry_names(d: &[u8], at: usize, out: &mut Names) -> usize {
    let mut i = at + HEAD + u16_at(d, at + 38);
    out.list.clear();
    for _ in 0..u16_at(d, at + 36) {
        let n = u16_at(d, i);
        out.list.push(std::str::from_utf8(&d[i + 2..i + 2 + n]).unwrap_or("unknown").to_string());
        i += 2 + n;
    }
    i
}

pub fn entry_count(d: &[u8], at: usize) -> usize { u32_at(d, at + 32) as usize }

#[inline]
pub fn load_event(d: &[u8], i: usize) -> Ev {
    let d = &d[i..i + EV_BYTES];
    Ev {
        ts: u64_at(d, 0) as i64, hash: u64_at(d, 8), cost: f64::from_bits(u64_at(d, 16)),
        inp: u32_at(d, 24), cw: u32_at(d, 28), cr: u32_at(d, 32), out: u32_at(d, 36), rs: u32_at(d, 40), h1: u32_at(d, 44),
        model: u16_at(d, 48) as u16, flags: d[50],
    }
}

struct Job { path: Vec<u8>, size: u64, mtime: i64, old: usize }

fn write_entry(job: &Job, read_to: u64, names: &Names, evs: &[Ev]) -> Vec<u8> {
    let size = HEAD + job.path.len() + evs.len() * EV_BYTES + names.list.iter().map(|n| 2 + n.len()).sum::<usize>();
    let mut b = Vec::with_capacity(size);
    b.extend_from_slice(&MAGIC.to_le_bytes());
    b.extend_from_slice(&(size as u32).to_le_bytes());
    b.extend_from_slice(&job.size.to_le_bytes());
    b.extend_from_slice(&job.mtime.to_le_bytes());
    b.extend_from_slice(&read_to.to_le_bytes());
    b.extend_from_slice(&(evs.len() as u32).to_le_bytes());
    b.extend_from_slice(&(names.list.len() as u16).to_le_bytes());
    b.extend_from_slice(&(job.path.len() as u16).to_le_bytes());
    b.extend_from_slice(&job.path);
    for n in &names.list {
        b.extend_from_slice(&(n.len() as u16).to_le_bytes());
        b.extend_from_slice(n.as_bytes());
    }
    for e in evs {
        b.extend_from_slice(&e.ts.to_le_bytes());
        b.extend_from_slice(&e.hash.to_le_bytes());
        b.extend_from_slice(&e.cost.to_bits().to_le_bytes());
        for n in [e.inp, e.cw, e.cr, e.out, e.rs, e.h1] { b.extend_from_slice(&n.to_le_bytes()) }
        b.extend_from_slice(&e.model.to_le_bytes());
        b.push(e.flags);
        b.push(0);
    }
    b
}

fn read_log(cache: &[u8], job: &Job, usage: &Finder, buf: &mut Vec<u8>) -> Option<Vec<u8>> {
    let mut names = Names::default();
    let mut evs = Vec::new();
    let mut seen: U64Map<u32> = Default::default();
    let mut from = 0u64;
    if job.old != BAD && u64_at(cache, job.old + 8) <= job.size {
        from = u64_at(cache, job.old + 24);
        let i = entry_names(cache, job.old, &mut names);
        for k in 0..entry_count(cache, job.old) {
            let ev = load_event(cache, i + k * EV_BYTES);
            if ev.flags & HAS_HASH != 0 { seen.insert(ev.hash, k as u32); }
            evs.push(ev);
        }
    }
    let f = std::fs::File::open(std::ffi::OsStr::from_bytes(&job.path)).ok()?;
    if buf.len() < CHUNK { *buf = vec![0; CHUNK] }
    let (mut at, mut kept, mut done) = (from, 0usize, from);
    loop {
        let got = f.read_at(&mut buf[kept..], at).ok()?;
        at += got as u64;
        let have = kept + got;
        if got == 0 {
            if have > 0 && have <= LONGEST_LINE { read_claude_text(&buf[..have], usage, &mut names, &mut seen, &mut evs) }
            break;
        }
        match memrchr(b'\n', &buf[..have]) {
            Some(nl) => {
                read_claude_text(&buf[..nl + 1], usage, &mut names, &mut seen, &mut evs);
                kept = have - (nl + 1);
                done = at - kept as u64;
                buf.copy_within(nl + 1..have, 0);
            }
            None => {
                kept = have;
                if kept == buf.len() { buf.resize(kept * 2, 0) }
            }
        }
    }
    Some(write_entry(job, done, &names, &evs))
}

struct Pool { dirs: Mutex<Vec<Vec<u8>>>, more: Condvar, live: AtomicUsize }

fn is_log(leaf: &[u8]) -> bool { leaf.len() > 6 && leaf[leaf.len() - 6..].eq_ignore_ascii_case(b".jsonl") }

fn walk_some(pool: &Pool, cache: &Cache) -> (Vec<usize>, Vec<Job>) {
    let d = cache.map.bytes();
    let (mut hits, mut jobs) = (Vec::new(), Vec::new());
    loop {
        let dir = {
            let mut q = pool.dirs.lock().unwrap();
            loop {
                if let Some(x) = q.pop() { break x }
                if pool.live.load(Acquire) == 0 { return (hits, jobs) }
                q = pool.more.wait(q).unwrap();
            }
        };
        let c = CString::new(dir.clone()).unwrap();
        unsafe {
            let h = libc::opendir(c.as_ptr());
            if !h.is_null() {
                let fd = libc::dirfd(h);
                loop {
                    let e = libc::readdir(h);
                    if e.is_null() { break }
                    let name = std::ffi::CStr::from_ptr((*e).d_name.as_ptr());
                    let leaf = name.to_bytes();
                    if leaf == b"." || leaf == b".." { continue }
                    let is_dir = (*e).d_type == libc::DT_DIR;
                    if !is_dir && ((*e).d_type != libc::DT_REG || !is_log(leaf)) { continue }
                    if is_dir && SKIP_DIRS.contains(&leaf) { continue }
                    let mut path = Vec::with_capacity(dir.len() + 1 + leaf.len());
                    path.extend_from_slice(&dir);
                    path.push(b'/');
                    path.extend_from_slice(leaf);
                    if is_dir {
                        pool.live.fetch_add(1, AcqRel);
                        pool.dirs.lock().unwrap().push(path);
                        pool.more.notify_one();
                        continue;
                    }
                    let mut st: libc::stat = std::mem::zeroed();
                    if libc::fstatat(fd, name.as_ptr(), &mut st, 0) != 0 { continue }
                    let size = st.st_size as u64;
                    let mtime = st.st_mtime * 1_000_000_000 + st.st_mtime_nsec;
                    let mut old = BAD;
                    if let Some(&at) = cache.index.get(&path_hash(&path)) { if entry_path(d, at) == path { old = at } }
                    if old != BAD && u64_at(d, old + 8) == size && u64_at(d, old + 16) as i64 == mtime { hits.push(old) }
                    else { jobs.push(Job { path, size, mtime, old }) }
                }
                libc::closedir(h);
            }
        }
        if pool.live.fetch_sub(1, AcqRel) == 1 { let _q = pool.dirs.lock().unwrap(); pool.more.notify_all() }
    }
}

pub struct Found { pub hits: Vec<usize>, pub fresh: Vec<Vec<u8>> }

pub fn find_logs(root: &str, cache: &Cache, workers: usize) -> Found {
    let pool = Pool { dirs: Mutex::new(vec![root.as_bytes().to_vec()]), more: Condvar::new(), live: AtomicUsize::new(1) };
    let mut found = Found { hits: Vec::new(), fresh: Vec::new() };
    let mut jobs = Vec::new();
    for (h, j) in run_workers(workers, || walk_some(&pool, cache)) { found.hits.extend(h); jobs.extend(j) }
    if jobs.is_empty() { return found }
    jobs.sort_unstable_by(|a, b| b.size.cmp(&a.size));
    let next = AtomicUsize::new(0);
    let usage = Finder::new(b"\"usage\"");
    for m in run_workers(workers.min(jobs.len()), || {
        let (mut out, mut buf) = (Vec::new(), Vec::new());
        loop {
            let i = next.fetch_add(1, Relaxed);
            if i >= jobs.len() { break }
            if let Some(e) = read_log(cache.map.bytes(), &jobs[i], &usage, &mut buf) { out.push(e) }
        }
        out
    }) { found.fresh.extend(m) }
    found
}
