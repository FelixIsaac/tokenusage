//! Same as `blood/tu/prices.blood`.
use crate::claude::{Ev, FAST};
use std::collections::HashMap;

#[derive(Clone, Copy)]
pub struct Rates { pub inp: f64, pub out: f64, pub cw: f64, pub cw1: f64, pub cr: f64, pub rs: f64 }
#[allow(dead_code)]
pub struct Tier { pub over: u64, pub base: Rates, pub fast: Option<Rates>, pub ultra: Option<Rates> }
#[derive(Clone, Copy)]
pub struct Long { pub over: u64, pub base: Rates }
#[allow(dead_code)]
pub struct Rate { pub base: Rates, pub fast: Option<Rates>, pub ultra: Option<Rates>, pub tiers: Vec<Tier>, pub long: Option<Long> }
pub struct Prices { exact: HashMap<String, Rate>, prefixes: Vec<(String, Rate)> }

impl Rate {
    fn pick(&self, ev: &Ev) -> Rates {
        let prompt = ev.inp as u64 + ev.cw as u64 + ev.cr as u64;
        let fast = ev.flags & FAST != 0;
        for t in &self.tiers { if prompt > t.over { return if fast { t.fast.unwrap_or(t.base) } else { t.base } } }
        if self.tiers.is_empty() { if let Some(l) = self.long { if prompt > l.over { return l.base } } }
        if fast { self.fast.unwrap_or(self.base) } else { self.base }
    }

    pub fn cost(&self, ev: &Ev) -> f64 {
        let p = self.pick(ev);
        let rs = if p.rs > 0.0 { ev.rs } else { 0 };
        let out = if rs > ev.out { 0 } else { ev.out - rs };
        let hour = ev.h1.min(ev.cw);
        let m = 1_000_000.0;
        (ev.inp as f64 / m) * p.inp + ((ev.cw - hour) as f64 / m) * p.cw + (hour as f64 / m) * p.cw1
            + (ev.cr as f64 / m) * p.cr + (out as f64 / m) * p.out + (rs as f64 / m) * p.rs
    }
}

struct Reader<'a> { d: &'a [u8], at: usize, short: bool }
impl Reader<'_> {
    fn u64(&mut self) -> u64 {
        if self.at + 8 > self.d.len() { self.short = true; return 0 }
        self.at += 8;
        u64::from_le_bytes(self.d[self.at - 8..self.at].try_into().unwrap())
    }
    fn f64(&mut self) -> f64 { f64::from_bits(self.u64()) }
    fn u8(&mut self) -> u8 {
        if self.at >= self.d.len() { self.short = true; return 0 }
        self.at += 1;
        self.d[self.at - 1]
    }
    fn rates(&mut self) -> Rates {
        Rates { inp: self.f64(), out: self.f64(), cw: self.f64(), cw1: self.f64(), cr: self.f64(), rs: self.f64() }
    }
    fn maybe(&mut self, on: bool) -> Option<Rates> { if on { Some(self.rates()) } else { None } }
    fn maybe_f64(&mut self, other: f64) -> f64 { if self.u8() != 0 { self.f64() } else { other } }
}

fn clean_model(name: &str) -> String {
    let mut t = name.trim();
    for pre in ["f16x/", "svr/", "nov/", "f16/"] { if let Some(r) = t.strip_prefix(pre) { t = r; break } }
    t.split('[').next().unwrap_or(t).to_ascii_lowercase()
}

const ENDINGS: [&str; 13] = [
    "-extra-low", "-xhigh", "-high", "-medium", "-low", "-none", "-thinking", "-tiered", "-control", "-orchestrator", "-trial", "-n", "-r",
];

fn model_alias(key: &str) -> String {
    let mut base = key;
    for e in ENDINGS { if let Some(b) = key.strip_suffix(e) { base = b; break } }
    match base {
        "gemini-3.1-pro" => "gemini-3.1-pro-preview",
        "gemini-3-pro" => "gemini-3-pro-preview",
        "gemini-3-flash" => "gemini-3-flash-preview",
        "grok-proxy" | "grok-build" => "grok-4.5",
        b => b.strip_suffix("-build").unwrap_or(b),
    }.to_string()
}

impl Prices {
    pub fn new() -> Prices {
        let mut prefixes = crate::prices_default::default_prices();
        prefixes.sort_by(|a, b| b.0.len().cmp(&a.0.len()));
        Prices { exact: HashMap::new(), prefixes }
    }

    pub fn add_list(&mut self, d: &[u8]) {
        if d.len() < 20 || !d.starts_with(b"TUP1") { return }
        let count = u32::from_le_bytes(d[16..20].try_into().unwrap());
        let mut r = Reader { d, at: 20, short: false };
        for _ in 0..count {
            if r.at + 4 > d.len() { return }
            let klen = u32::from_le_bytes(d[r.at..r.at + 4].try_into().unwrap()) as usize;
            r.at += 4;
            if r.at + klen > d.len() { return }
            let Ok(key) = std::str::from_utf8(&d[r.at..r.at + klen]) else { return };
            r.at += klen;
            let (inp, out, cw, cr, rs) = (r.f64(), r.f64(), r.f64(), r.f64(), r.f64());
            let flags = r.u8();
            let cw1 = if flags & 1 != 0 { r.f64() } else { cw };
            let base = Rates { inp, out, cw, cw1, cr, rs };
            let fast = r.maybe(flags & 2 != 0);
            let ultra = r.maybe(flags & 4 != 0);
            let mut tiers = Vec::new();
            if flags & 8 != 0 {
                let n = r.u8() as u64 + r.u8() as u64 * 256;
                for _ in 0..n {
                    let over = r.u64();
                    let tb = r.rates();
                    let tf = r.u8();
                    let f = r.maybe(tf & 1 != 0);
                    let u = r.maybe(tf & 2 != 0);
                    if r.short { return }
                    tiers.push(Tier { over, base: tb, fast: f, ultra: u });
                }
            }
            let mut long = None;
            if flags & 16 != 0 {
                let over = if r.u8() != 0 { r.u64() } else { 200_000 };
                let from = r.at;
                let (linp, lout) = (r.maybe_f64(inp), r.maybe_f64(out));
                let own_cw = r.at < d.len() && d[r.at] != 0;
                let (lcw, lcr, lrs) = (r.maybe_f64(cw), r.maybe_f64(cr), r.maybe_f64(rs));
                if r.at - from > 5 {
                    long = Some(Long { over, base: Rates { inp: linp, out: lout, cw: lcw, cw1: if own_cw { lcw } else { cw1 }, cr: lcr, rs: lrs } });
                }
            }
            if r.short { return }
            self.exact.insert(clean_model(key), Rate { base, fast, ultra, tiers, long });
        }
    }

    fn listed(&self, key: &str) -> Option<&Rate> {
        if let Some(r) = self.exact.get(key) { return Some(r) }
        let (head, tail) = key.rsplit_once('-')?;
        if tail.len() != 8 || !tail.bytes().all(|b| b.is_ascii_digit()) { return None }
        self.exact.get(head)
    }

    fn by_prefix(&self, key: &str) -> Option<&Rate> { self.prefixes.iter().find(|p| key.starts_with(&p.0)).map(|p| &p.1) }

    pub fn find(&self, model: &str) -> Option<&Rate> {
        let key = clean_model(model);
        let slash = key.rfind('/').map_or(0, |i| i + 1);
        let bare = &key[slash..];
        if matches!(bare, "" | "<synthetic>" | "synthetic" | "opus" | "sonnet" | "haiku" | "fable") { return None }
        let other = model_alias(&key);
        let bare_other = model_alias(bare);
        self.listed(&key).or_else(|| self.listed(&other))
            .or_else(|| if slash > 0 { self.listed(bare).or_else(|| self.listed(&bare_other)) } else { None })
            .or_else(|| self.by_prefix(&key)).or_else(|| self.by_prefix(&other))
            .or_else(|| if slash > 0 { self.by_prefix(bare).or_else(|| self.by_prefix(&bare_other)) } else { None })
    }
}
