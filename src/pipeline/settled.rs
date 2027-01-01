//! Remembers what finished Claude Code logs add up to, so that a calendar report doesn't rebuild
//! every day from every request each time.
//!
//! A log is settled when it hasn't changed for a day and shares no request with a log that isn't
//! settled. The settled logs are kept as one sum per day, model, session and project, together with
//! the size and time of each log and the requests they hold. Every run still checks each log. The
//! sums are used only if all settled logs are there and unchanged, prices and time zone are the
//! same, and no other log repeats one of their requests. Otherwise everything is added up as usual
//! and the sums are made again.

use std::hash::Hasher;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::{DateTime, Local, Offset, TimeZone, Utc};
use rayon::prelude::*;
use rustc_hash::{FxHashMap, FxHashSet, FxHasher};

use super::parsing::{cache_file_key, cache_schema_key, read_file_fingerprint};
use super::{
    CachedFileMeta, DiscoveredFile, FileFingerprint, INCREMENTAL_CACHE_VERSION, LocalDayCache,
    TimeZoneMode,
};
use crate::types::{ParseStats, PricingTable, SourceKind, UsageAccumulator, UsageEvent};

/// Raise the number when sums made by an earlier build of the same version may be wrong.
const MAGIC: &[u8; 8] = b"TUDAYS2\n";
/// How long a log has to be left alone to count as settled.
const QUIET_SECS: i64 = 24 * 3600;
/// The sums are made again once they are a day old and this many more logs have gone quiet.
const REFRESH_LOGS: usize = 256;

/// One request as it was found in a log, before copies are merged.
#[derive(Debug)]
pub(super) struct Seen {
    pub file_path: Arc<str>,
    pub request: Option<u64>,
    pub unknown_price: bool,
}

/// A log's name as a number, and its size and time.
pub(super) type Mark = (u64, Option<FileFingerprint>);

/// Looks at every log once.
pub(super) fn marks(files: &[DiscoveredFile]) -> Vec<Mark> {
    files
        .par_iter()
        .map(|file| (path_key(&file.path), read_file_fingerprint(&file.path)))
        .collect()
}

fn path_key(path: &Path) -> u64 {
    hash(path.as_os_str().as_encoded_bytes())
}

fn hash(bytes: &[u8]) -> u64 {
    let mut hasher = FxHasher::default();
    hasher.write(bytes);
    hasher.finish()
}

#[derive(Debug, Default)]
pub(super) struct Settled {
    built_secs: i64,
    logs: FxHashMap<u64, FileFingerprint>,
    /// Sorted.
    requests: Vec<u64>,
    /// Each model with a fingerprint of the price that was used.
    rates: Vec<(Arc<str>, u64)>,
    lines_total: u64,
    lines_parsed: u64,
    lines_invalid_json: u64,
    lines_missing_usage: u64,
    lines_unknown_pricing: u64,
    events: Vec<UsageEvent>,
}

impl Settled {
    /// Where the sums for these log folders and this time zone are kept, beside the parse cache.
    /// `None` when there are no Claude Code logs.
    pub(super) fn place(
        cache_path: &Path,
        files: &[DiscoveredFile],
        timezone: &TimeZoneMode,
    ) -> Option<PathBuf> {
        let mut roots: Vec<&Path> = Vec::new();
        for file in files.iter().filter(|f| f.source == SourceKind::Claude) {
            if !roots.contains(&file.root.as_path()) {
                roots.push(&file.root);
            }
        }
        if roots.is_empty() {
            return None;
        }
        roots.sort_unstable();
        let mut name = zone_name(timezone).into_bytes();
        for root in roots {
            name.push(0);
            name.extend_from_slice(root.as_os_str().as_encoded_bytes());
        }
        Some(cache_path.with_file_name(format!("days-{:016x}.bin", hash(&name))))
    }

    /// The logs that aren't settled, or `None` if the sums can't be used.
    pub(super) fn rest(
        &self,
        files: &[DiscoveredFile],
        marks: &[Mark],
        now_secs: i64,
    ) -> Option<Vec<DiscoveredFile>> {
        let mut rest = Vec::new();
        let mut found = 0usize;
        let mut gone_quiet = 0usize;
        for (file, (key, print)) in files.iter().zip(marks) {
            if file.source == SourceKind::Claude {
                if let Some(known) = self.logs.get(key) {
                    if print.as_ref() != Some(known) {
                        return None;
                    }
                    found += 1;
                    continue;
                }
                gone_quiet += usize::from(is_quiet(print, now_secs));
            }
            rest.push(file.clone());
        }
        let outdated = gone_quiet > REFRESH_LOGS
            && now_secs.saturating_sub(self.built_secs).saturating_abs() > QUIET_SECS;
        (found == self.logs.len() && !outdated).then_some(rest)
    }

    pub(super) fn same_prices(&self, pricing: &PricingTable) -> bool {
        self.rates
            .iter()
            .all(|(model, rate)| *rate == rate_key(pricing, model))
    }

    /// Whether another log repeats a request of a settled one.
    pub(super) fn is_repeated_by(&self, seen: &[Seen]) -> bool {
        seen.iter()
            .filter_map(|s| s.request)
            .any(|request| self.requests.binary_search(&request).is_ok())
    }

    /// Adds the settled logs to what the other logs gave.
    pub(super) fn add_to(self, events: &mut Vec<UsageEvent>, stats: &mut ParseStats) {
        stats.files_discovered += self.logs.len();
        stats.lines_total += self.lines_total as usize;
        stats.lines_parsed += self.lines_parsed as usize;
        stats.lines_invalid_json += self.lines_invalid_json as usize;
        stats.lines_missing_usage += self.lines_missing_usage as usize;
        stats.lines_unknown_pricing += self.lines_unknown_pricing as usize;
        events.extend(self.events);
    }

    /// Sums up the settled logs after a full run. `marks` must be from before the logs were read:
    /// a log that changed meanwhile then no longer matches on the next run. `events` are the
    /// requests after copies were merged, `seen` those before.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn build(
        files: &[DiscoveredFile],
        marks: &[Mark],
        seen: &[Seen],
        events: &[UsageEvent],
        meta: &FxHashMap<String, CachedFileMeta>,
        pricing: &PricingTable,
        timezone: &TimeZoneMode,
        now_secs: i64,
    ) -> Option<Self> {
        let mut settled: FxHashMap<&str, usize> = FxHashMap::default();
        for (idx, (file, (_, print))) in files.iter().zip(marks).enumerate() {
            if file.source == SourceKind::Claude
                && is_quiet(print, now_secs)
                // Only if the cache holds all of it: not if it couldn't be opened, if reading it
                // stopped early, or if its last line is unfinished.
                && meta
                    .get(&cache_file_key(&file.path))
                    .is_some_and(|known| Some(known.fingerprint) == *print)
                && let Some(path) = file.path.to_str()
            {
                settled.insert(path, idx);
            }
        }

        // A request found in a log that isn't settled pulls every log that holds it out, and so on.
        let mut holders: FxHashMap<u64, Vec<&str>> = FxHashMap::default();
        let mut requests_of: FxHashMap<&str, Vec<u64>> = FxHashMap::default();
        let mut open: Vec<u64> = Vec::new();
        for s in seen {
            let path: &str = &s.file_path;
            match s.request {
                Some(request) if settled.contains_key(path) => {
                    holders.entry(request).or_default().push(path);
                    requests_of.entry(path).or_default().push(request);
                }
                Some(request) => open.push(request),
                None => {}
            }
        }
        while let Some(request) = open.pop() {
            for path in holders.remove(&request).unwrap_or_default() {
                if settled.remove(path).is_some() {
                    open.extend(requests_of.remove(path).unwrap_or_default());
                }
            }
        }
        if settled.is_empty() {
            return None;
        }

        let mut out = Settled {
            built_secs: now_secs,
            requests: holders.into_keys().collect(),
            ..Settled::default()
        };
        out.requests.sort_unstable();
        for &idx in settled.values() {
            let (key, print) = marks[idx];
            // Two names with one number would hide a log.
            if out.logs.insert(key, print?).is_some() {
                return None;
            }
            let stats = &meta.get(&cache_file_key(&files[idx].path))?.stats;
            out.lines_total += stats.lines_total as u64;
            out.lines_invalid_json += stats.lines_invalid_json as u64;
            out.lines_missing_usage += stats.lines_missing_usage as u64;
        }
        for s in seen.iter().filter(|s| settled.contains_key(&*s.file_path)) {
            out.lines_parsed += 1;
            out.lines_unknown_pricing += u64::from(s.unknown_price);
        }

        let mut days = LocalDayCache::new(timezone);
        let mut sums: FxHashMap<_, usize> = FxHashMap::default();
        let mut models: FxHashSet<Arc<str>> = FxHashSet::default();
        for event in events {
            if event.source != SourceKind::Claude || !settled.contains_key(&*event.file_path) {
                continue;
            }
            let day = days.date_of(event.timestamp);
            let group = (
                day,
                &*event.model,
                &*event.session,
                event.project.as_deref(),
            );
            if let Some(&at) = sums.get(&group) {
                let sum: &mut UsageEvent = &mut out.events[at];
                sum.usage.add(event.usage);
                sum.timestamp = sum.timestamp.min(event.timestamp);
            } else {
                sums.insert(group, out.events.len());
                models.insert(event.model.clone());
                out.events.push(UsageEvent {
                    file_path: Arc::from(""),
                    ..event.clone()
                });
            }
        }
        out.rates = models
            .into_iter()
            .map(|model| {
                let rate = rate_key(pricing, &model);
                (model, rate)
            })
            .collect();
        Some(out)
    }

    pub(super) fn load(place: &Path) -> Option<Self> {
        Self::decode(&std::fs::read(place).ok()?)
    }

    pub(super) fn save(&self, place: &Path) {
        // Another run may be saving too: each writes its own file, and the last rename wins.
        let temp = place.with_extension(format!("{}.tmp", std::process::id()));
        if std::fs::write(&temp, self.encode()).is_err() || std::fs::rename(&temp, place).is_err() {
            let _ = std::fs::remove_file(&temp);
        }
    }

    fn encode(&self) -> Vec<u8> {
        let mut table = Strings::default();
        let mut events = Vec::with_capacity(self.events.len() * 68);
        for event in &self.events {
            events.extend_from_slice(&event.timestamp.timestamp_millis().to_le_bytes());
            let project = event.project.as_ref().map_or(0, |p| table.number(p));
            for number in [
                table.number(&event.model),
                table.number(&event.session),
                project,
            ] {
                events.extend_from_slice(&number.to_le_bytes());
            }
            let u = &event.usage;
            for count in [
                u.input_tokens,
                u.cache_creation_input_tokens,
                u.cache_read_input_tokens,
                u.output_tokens,
                u.reasoning_output_tokens,
                u.cost_usd.to_bits(),
            ] {
                put(&mut events, count);
            }
        }

        let mut out = Vec::with_capacity(events.len() + self.requests.len() * 8 + 64);
        out.extend_from_slice(MAGIC);
        put(&mut out, made_by());
        put(&mut out, self.built_secs as u64);
        for count in [
            self.lines_total,
            self.lines_parsed,
            self.lines_invalid_json,
            self.lines_missing_usage,
            self.lines_unknown_pricing,
            self.logs.len() as u64,
        ] {
            put(&mut out, count);
        }
        for (key, print) in &self.logs {
            put(&mut out, *key);
            put(&mut out, print.size);
            put(&mut out, print.modified_unix_secs as u64);
            put(&mut out, u64::from(print.modified_unix_nanos));
        }
        put(&mut out, self.requests.len() as u64);
        for request in &self.requests {
            put(&mut out, *request);
        }
        put(&mut out, self.rates.len() as u64);
        for (model, rate) in &self.rates {
            put_text(&mut out, model);
            put(&mut out, *rate);
        }
        put(&mut out, table.list.len() as u64);
        for text in &table.list {
            put_text(&mut out, text);
        }
        put(&mut out, self.events.len() as u64);
        out.extend_from_slice(&events);
        let sum = checksum(&out);
        put(&mut out, sum);
        out
    }

    fn decode(data: &[u8]) -> Option<Self> {
        let (body, sum) = data.split_at_checked(data.len().checked_sub(8)?)?;
        if checksum(body).to_le_bytes() != sum {
            return None;
        }
        let mut input = Input(body);
        if input.take(8)? != MAGIC || input.number()? != made_by() {
            return None;
        }
        let mut out = Settled {
            built_secs: input.number()? as i64,
            lines_total: input.number()?,
            lines_parsed: input.number()?,
            lines_invalid_json: input.number()?,
            lines_missing_usage: input.number()?,
            lines_unknown_pricing: input.number()?,
            ..Settled::default()
        };
        let count = input.count(32)?;
        out.logs.reserve(count);
        for _ in 0..count {
            let key = input.number()?;
            let print = FileFingerprint {
                size: input.number()?,
                modified_unix_secs: input.number()? as i64,
                modified_unix_nanos: u32::try_from(input.number()?).ok()?,
            };
            out.logs.insert(key, print);
        }
        let count = input.count(8)?;
        out.requests = input
            .take(count * 8)?
            .chunks_exact(8)
            .map(|c| u64::from_le_bytes(c.try_into().unwrap_or_default()))
            .collect();
        for _ in 0..input.count(16)? {
            out.rates.push((input.text()?, input.number()?));
        }
        let count = input.count(8)?;
        let mut table = Vec::with_capacity(count);
        for _ in 0..count {
            table.push(input.text()?);
        }
        let count = input.count(68)?;
        out.events.reserve(count);
        let nothing: Arc<str> = Arc::from("");
        for _ in 0..count {
            let timestamp = DateTime::<Utc>::from_timestamp_millis(input.number()? as i64)?;
            let mut text = || {
                let number = u32::from_le_bytes(input.take(4)?.try_into().ok()?) as usize;
                Some((number > 0).then(|| table.get(number - 1).cloned()))
            };
            let (model, session, project) = (text()??, text()??, text()?);
            out.events.push(UsageEvent {
                timestamp,
                source: SourceKind::Claude,
                model: model?,
                session: session?,
                project: match project {
                    Some(name) => Some(name?),
                    None => None,
                },
                file_path: nothing.clone(),
                usage: UsageAccumulator {
                    input_tokens: input.number()?,
                    cache_creation_input_tokens: input.number()?,
                    cache_read_input_tokens: input.number()?,
                    output_tokens: input.number()?,
                    reasoning_output_tokens: input.number()?,
                    cost_usd: f64::from_bits(input.number()?),
                },
            });
        }
        Some(out)
    }
}

fn is_quiet(print: &Option<FileFingerprint>, now_secs: i64) -> bool {
    print.is_some_and(|p| p.modified_unix_secs < now_secs - QUIET_SECS)
}

/// Costs are kept ready-made, so the sums are only good for the version that made them.
fn made_by() -> u64 {
    let version = env!("CARGO_PKG_VERSION");
    hash(
        format!(
            "{version} {INCREMENTAL_CACHE_VERSION} {}",
            cache_schema_key()
        )
        .as_bytes(),
    )
}

fn rate_key(pricing: &PricingTable, model: &str) -> u64 {
    hash(format!("{:?}", pricing.find_rate(model)).as_bytes())
}

/// Tells time zones apart: the same name can also mean other rules after a system update.
fn zone_name(timezone: &TimeZoneMode) -> String {
    match timezone {
        TimeZoneMode::Utc => "UTC".to_string(),
        TimeZoneMode::Named(zone) => zone.to_string(),
        TimeZoneMode::Local => {
            let link = std::fs::read_link("/etc/localtime").unwrap_or_default();
            let mut name = format!("local {:?} {}", std::env::var_os("TZ"), link.display());
            // Every tenth day from 2023 to 2036.
            for step in 0..480i64 {
                if let Some(time) =
                    DateTime::<Utc>::from_timestamp(1_672_531_200 + step * 864_000, 0)
                {
                    let offset = Local.offset_from_utc_datetime(&time.naive_utc()).fix();
                    name.push_str(&format!(" {}", offset.local_minus_utc()));
                }
            }
            name
        }
    }
}

/// Numbers texts from 1; 0 stands for none.
#[derive(Default)]
struct Strings {
    numbers: FxHashMap<Arc<str>, u32>,
    list: Vec<Arc<str>>,
}

impl Strings {
    fn number(&mut self, text: &Arc<str>) -> u32 {
        if let Some(number) = self.numbers.get(text) {
            return *number;
        }
        self.list.push(text.clone());
        let number = self.list.len() as u32;
        self.numbers.insert(text.clone(), number);
        number
    }
}

struct Input<'a>(&'a [u8]);

impl<'a> Input<'a> {
    fn take(&mut self, len: usize) -> Option<&'a [u8]> {
        let (part, rest) = self.0.split_at_checked(len)?;
        self.0 = rest;
        Some(part)
    }

    fn number(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }

    /// How many items follow, each at least `least` bytes long.
    fn count(&mut self, least: usize) -> Option<usize> {
        let count = usize::try_from(self.number()?).ok()?;
        (count.checked_mul(least)? <= self.0.len()).then_some(count)
    }

    fn text(&mut self) -> Option<Arc<str>> {
        let len = usize::try_from(self.number()?).ok()?;
        std::str::from_utf8(self.take(len)?).ok().map(Arc::from)
    }
}

fn put(out: &mut Vec<u8>, number: u64) {
    out.extend_from_slice(&number.to_le_bytes());
}

fn put_text(out: &mut Vec<u8>, text: &str) {
    put(out, text.len() as u64);
    out.extend_from_slice(text.as_bytes());
}

fn checksum(data: &[u8]) -> u64 {
    let step = |sum: u64, word: u64| (sum ^ word).wrapping_mul(0x0100_0000_01b3).rotate_left(29);
    let words = data.chunks_exact(8);
    let rest = words.remainder();
    let sum = words.fold(data.len() as u64, |sum, word| {
        step(sum, u64::from_le_bytes(word.try_into().unwrap_or_default()))
    });
    rest.iter().fold(sum, |sum, b| step(sum, u64::from(*b)))
}
