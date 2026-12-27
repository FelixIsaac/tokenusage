//! The Blood port of `tu` translated back to Rust, function by function (daily report only). It is a
//! control for the benchmark: what is left between the two is the language and its library.
mod claude;
mod json;
mod prices;
mod prices_default;
mod store;
use claude::*;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use store::*;

#[derive(Clone, Copy, Default)]
struct Sum { inp: u64, cw: u64, cr: u64, out: u64, rs: u64, cost: i64 }
impl Sum {
    fn add(&mut self, o: &Sum) {
        self.inp += o.inp; self.cw += o.cw; self.cr += o.cr; self.out += o.out; self.rs += o.rs; self.cost += o.cost
    }
    fn put(&self, w: &mut String) {
        let _ = write!(w, "{{\"input_tokens\":{},\"cache_creation_input_tokens\":{},\"cache_read_input_tokens\":{},\"output_tokens\":{},\"reasoning_output_tokens\":{},\"total_tokens\":{},\"cost_usd\":{}}}",
            self.inp, self.cw, self.cr, self.out, self.rs, self.inp + self.cw + self.cr + self.out, self.cost as f64 / 1e12);
    }
}

#[derive(Default)]
struct Deal { shards: Vec<Vec<Ev>>, names: Names }
impl Deal {
    fn take(&mut self, d: &[u8], at: usize, local: &mut Names, to: &mut Vec<u16>) {
        let i = entry_names(d, at, local);
        to.clear();
        for n in &local.list { to.push(self.names.id(n.as_bytes())) }
        let mask = self.shards.len() as u64 - 1;
        for k in 0..entry_count(d, at) {
            let mut ev = load_event(d, i + k * EV_BYTES);
            ev.model = to[ev.model as usize];
            self.shards[((ev.hash >> 7) & mask) as usize].push(ev);
        }
    }
}

const NONE: u32 = u32::MAX;
fn dedupe(evs: &mut Vec<Ev>) {
    let mut cap = 16usize;
    while cap < evs.len() * 2 { cap *= 2 }
    let mut slots = vec![NONE; cap];
    let mut kept = 0usize;
    for i in 0..evs.len() {
        let ev = evs[i];
        let mut same = None;
        if ev.flags & HAS_HASH != 0 {
            let mut s = (ev.hash >> 20) as usize & (cap - 1);
            while slots[s] != NONE {
                if evs[slots[s] as usize].hash == ev.hash { same = Some(slots[s] as usize); break }
                s = (s + 1) & (cap - 1);
            }
            if same.is_none() { slots[s] = kept as u32 }
        }
        if let Some(j) = same {
            let mut m = evs[j].merge(ev);
            if ev.ts < m.ts { m.ts = ev.ts }
            evs[j] = m;
        } else { evs[kept] = ev; kept += 1 }
    }
    evs.truncate(kept);
}

fn zone_offset(secs: i64) -> i64 {
    unsafe { let mut tm: libc::tm = std::mem::zeroed(); libc::localtime_r(&secs, &mut tm); tm.tm_gmtoff }
}

fn date(day: i64) -> String { chrono::DateTime::from_timestamp(day * 86400, 0).unwrap().format("%Y-%m-%d").to_string() }

fn main() {
    let cached = !std::env::args().any(|a| a == "--no-cache");
    let home = std::env::var("HOME").unwrap();
    let caches = format!("{home}/Library/Caches/tokenusage");
    let path = if cached { format!("{caches}/parse-cache-twin-v1.bin") } else { String::new() };
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    let timing = std::env::args().any(|a| a == "--timing");
    let mut t = std::time::Instant::now();
    let mut mark = |what: &str| { if timing { eprintln!("{} us  {what}", t.elapsed().as_micros()) } t = std::time::Instant::now() };
    let mut prices = prices::Prices::new();
    for n in ["openrouter-pricing-v1.json", "litellm-pricing-v1.json"] { prices.add_list(&std::fs::read(format!("{caches}/{n}")).unwrap_or_default()) }
    mark("prices");
    let cache = Cache::open(&path);
    mark("open cache");
    let found = find_logs(&format!("{home}/.claude/projects"), &cache, workers);
    mark("find and read");

    let d = cache.map.bytes();
    let (nh, all) = (found.hits.len(), found.hits.len() + found.fresh.len());
    let next = AtomicUsize::new(0);
    const SHARDS: usize = 16;
    let deals = run_workers(workers, || {
        let mut deal = Deal { shards: vec![Vec::new(); SHARDS], names: Names::default() };
        let (mut local, mut to) = (Names::default(), Vec::new());
        loop {
            let from = next.fetch_add(64, Relaxed);
            if from >= all { break }
            for i in from..(from + 64).min(all) {
                if i < nh { deal.take(d, found.hits[i], &mut local, &mut to) } else { deal.take(&found.fresh[i - nh], 0, &mut local, &mut to) }
            }
        }
        deal
    });
    let mut names = Names::default();
    let maps: Vec<Vec<u16>> = deals.iter().map(|x| x.names.list.iter().map(|n| names.id(n.as_bytes())).collect()).collect();

    let turn = AtomicUsize::new(0);
    let sums = run_workers(workers.min(SHARDS), || {
        let mut out: U64Map<Sum> = Default::default();
        let rates: Vec<_> = names.list.iter().map(|n| prices.find(n)).collect();
        let mut evs: Vec<Ev> = Vec::new();
        let (mut hour, mut shift) = (-1i64, 0i64);
        // Requests come in runs of the same day and model, so a run is added up before it is looked up.
        let mut run: Option<(u64, Sum)> = None;
        loop {
            let s = turn.fetch_add(1, Relaxed);
            if s >= SHARDS { break }
            evs.clear();
            for (w, deal) in deals.iter().enumerate() {
                for ev in &deal.shards[s] { let mut ev = *ev; ev.model = maps[w][ev.model as usize]; evs.push(ev) }
            }
            dedupe(&mut evs);
            for ev in &evs {
                let h = ev.ts.div_euclid(3_600_000);
                if h != hour { hour = h; shift = zone_offset(ev.ts.div_euclid(1000)) }
                let day = (ev.ts + shift * 1000).div_euclid(86_400_000);
                let cost = if ev.flags & HAS_COST != 0 { ev.cost } else { rates[ev.model as usize].map_or(0.0, |r| r.cost(ev)) };
                let one = Sum {
                    inp: ev.inp as u64, cw: ev.cw as u64, cr: ev.cr as u64, out: ev.out as u64, rs: ev.rs as u64, cost: (cost * 1e12).round() as i64,
                };
                let key = (day + 1_000_000) as u64 * 65536 + ev.model as u64;
                match &mut run {
                    Some((k, sum)) if *k == key => sum.add(&one),
                    _ => if let Some((k, sum)) = run.replace((key, one)) { out.entry(k).or_default().add(&sum) },
                }
            }
        }
        if let Some((k, sum)) = run { out.entry(k).or_default().add(&sum) }
        out
    });
    let mut whole: HashMap<u64, Sum> = HashMap::new();
    for part in sums { for (k, v) in part { whole.entry(k).or_default().add(&v) } }
    let mut keys: Vec<(u64, &str)> = whole.keys().map(|&k| (k, names.list[(k % 65536) as usize].as_str())).collect();
    keys.sort_by(|a, b| (a.0 / 65536, a.1).cmp(&(b.0 / 65536, b.1)));

    let mut w = String::from("{\"daily\":[");
    let mut total = Sum::default();
    let mut i = 0;
    while i < keys.len() {
        let day = keys[i].0 / 65536;
        let n = keys[i..].iter().take_while(|k| k.0 / 65536 == day).count();
        let mut t = Sum::default();
        for k in &keys[i..i + n] { t.add(&whole[&k.0]) }
        total.add(&t);
        let _ = write!(w, "{}{{\"date\":\"{}\",\"totals\":", if i > 0 { "," } else { "" }, date(day as i64 - 1_000_000));
        t.put(&mut w);
        w.push_str(",\"models\":{");
        for (j, k) in keys[i..i + n].iter().enumerate() {
            let _ = write!(w, "{}\"{}\":", if j > 0 { "," } else { "" }, k.1);
            whole[&k.0].put(&mut w);
        }
        w.push_str("}}");
        i += n;
    }
    w.push_str("],\"totals\":");
    total.put(&mut w);
    w.push('}');
    mark("add up");
    if cached { cache.save(&path, &found) }
    println!("{w}");
    mark("save cache, print");
}
