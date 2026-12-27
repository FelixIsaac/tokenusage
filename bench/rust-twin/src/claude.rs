//! Same as `blood/tu/claude.blood`.
use crate::json::*;
use crate::store::U64Map;
use memchr::memmem::Finder;

pub const HAS_HASH: u8 = 1;
pub const FAST: u8 = 2;
pub const HAS_COST: u8 = 4;

#[derive(Clone, Copy)]
pub struct Ev {
    pub ts: i64, pub hash: u64, pub cost: f64,
    pub inp: u32, pub cw: u32, pub cr: u32, pub out: u32, pub rs: u32, pub h1: u32,
    pub model: u16, pub flags: u8,
}

fn newer(a: &Ev, b: &Ev) -> bool {
    if a.out != b.out { return a.out > b.out }
    let (ca, cb) = (a.cr as u64 + a.cw as u64, b.cr as u64 + b.cw as u64);
    if ca != cb { return ca > cb }
    if a.cr != b.cr { return a.cr > b.cr }
    if a.inp != b.inp { return a.inp > b.inp }
    a.rs > b.rs
}

impl Ev {
    #[inline]
    pub fn total(&self) -> u64 { self.inp as u64 + self.cw as u64 + self.cr as u64 + self.out as u64 }

    pub fn merge(self, src: Ev) -> Ev {
        let wins = newer(&src, &self);
        let h1 = if src.cw == self.cw { src.h1.max(self.h1) } else if wins { src.h1 } else { self.h1 };
        let mut out = self;
        if wins { out.inp = src.inp; out.cw = src.cw; out.cr = src.cr; out.out = src.out; out.rs = src.rs }
        out.h1 = h1;
        if src.flags & HAS_COST != 0 && (self.flags & HAS_COST == 0 || src.cost > self.cost) {
            out.cost = src.cost;
            out.flags |= HAS_COST;
        }
        out
    }
}

#[derive(Default)]
pub struct Names { pub list: Vec<String> }

impl Names {
    pub fn id(&mut self, name: &[u8]) -> u16 {
        for (i, have) in self.list.iter().enumerate() { if have.as_bytes() == name { return i as u16 } }
        self.list.push(std::str::from_utf8(name).unwrap_or("unknown").to_string());
        (self.list.len() - 1) as u16
    }
}

#[derive(Clone, Copy, Default)]
struct Counts {
    inp: Option<u64>, inp2: Option<u64>, cw: Option<u64>, cw2: Option<u64>,
    cr: Option<u64>, cr2: Option<u64>, cd: Option<u64>, cd2: Option<u64>,
    out: Option<u64>, out2: Option<u64>, rs: Option<u64>, rs2: Option<u64>, rs3: Option<u64>,
}

impl Counts {
    fn read(&mut self, d: &[u8], key: Span, at: usize) {
        let k = &d[key.a..key.b];
        if k.len() < 11 { return }
        if k == b"input_tokens" { self.inp = count_at(d, at) }
        else if k == b"cache_creation_input_tokens" { self.cw = count_at(d, at) }
        else if k == b"cache_read_input_tokens" { self.cr = count_at(d, at) }
        else if k == b"output_tokens" { self.out = count_at(d, at) }
        else if k == b"reasoning_output_tokens" { self.rs = count_at(d, at) }
        else if k == b"inputTokens" { self.inp2 = count_at(d, at) }
        else if k == b"outputTokens" { self.out2 = count_at(d, at) }
        else if k == b"cacheCreationInputTokens" { self.cw2 = count_at(d, at) }
        else if k == b"cacheReadInputTokens" { self.cr2 = count_at(d, at) }
        else if k == b"cached_input_tokens" { self.cd = count_at(d, at) }
        else if k == b"cachedInputTokens" { self.cd2 = count_at(d, at) }
        else if k == b"reasoningOutputTokens" { self.rs2 = count_at(d, at) }
    }
}

#[inline]
fn small(n: Option<u64>) -> u32 { n.unwrap_or(0).min(u32::MAX as u64) as u32 }

struct Usage { n: Counts, h1: u64, fast: bool, model: Option<Span>, steps: usize }
impl Default for Usage {
    fn default() -> Self { Usage { n: Counts::default(), h1: 0, fast: false, model: None, steps: BAD } }
}

fn count_in(d: &[u8], at: usize, name: &[u8]) -> Option<u64> {
    let mut o = Obj::open(d, at)?;
    let mut got = None;
    while let Some(k) = o.next(d) {
        if is_word(d, k, name) { got = count_at(d, o.i) }
        let e = skip_value(d, o.i);
        o.done(e);
        if o.bad { return None }
    }
    got
}

fn read_usage(d: &[u8], at: usize) -> Option<Usage> {
    let mut o = Obj::open(d, at)?;
    let mut u = Usage::default();
    while let Some(k) = o.next(d) {
        let v = o.i;
        if is_word(d, k, b"cache_creation") { u.h1 = count_in(d, v, b"ephemeral_1h_input_tokens").unwrap_or(0) }
        else if is_word(d, k, b"speed") { if let Some(s) = string_at(d, v) { u.fast = is_word(d, s, b"fast") } }
        else if is_word(d, k, b"model") { u.model = string_at(d, v) }
        else if is_word(d, k, b"iterations") { u.steps = v }
        else if is_word(d, k, b"output_tokens_details") { u.n.rs3 = count_in(d, v, b"reasoning_tokens") }
        else { u.n.read(d, k, v) }
        let e = skip_value(d, v);
        o.done(e);
    }
    if o.bad { None } else { Some(u) }
}

fn time_at(d: &[u8], at: usize) -> Option<i64> {
    if let Some(s) = string_at(d, at) {
        let t = std::str::from_utf8(&d[s.a..s.b]).ok()?;
        return chrono::DateTime::parse_from_rfc3339(t).ok().map(|t| t.timestamp_millis());
    }
    let n = count_at(d, at)?;
    if n == 0 { return None }
    Some(if n > 10_000_000_000 { n as i64 } else { n as i64 * 1000 })
}

#[inline]
pub fn fnv(from: u64, bytes: &[u8]) -> u64 {
    let mut h = from;
    for &b in bytes { h = (h ^ b as u64).wrapping_mul(0x100000001b3) }
    h
}

fn model_name(d: &[u8], s: Option<Span>) -> Option<Span> {
    let mut r = s?;
    while r.a < r.b && d[r.a] == b' ' { r.a += 1 }
    while r.b > r.a && d[r.b - 1] == b' ' { r.b -= 1 }
    if r.a == r.b || is_word(d, r, b"<synthetic>") { None } else { Some(r) }
}

struct Message { id: Option<Span>, model: Option<Span>, usage: usize, ts: Option<i64>, made: Option<i64>, meta: Option<Span> }

fn string_in(d: &[u8], at: usize, name: &[u8]) -> Option<Span> {
    let mut o = Obj::open(d, at)?;
    let mut got = None;
    while let Some(k) = o.next(d) {
        if is_word(d, k, name) { got = string_at(d, o.i) }
        let e = skip_value(d, o.i);
        o.done(e);
        if o.bad { return None }
    }
    got
}

fn read_message(d: &[u8], at: usize, m: &mut Message) -> usize {
    let Some(mut o) = Obj::open(d, at) else { return skip_value(d, at) };
    while let Some(k) = o.next(d) {
        let v = o.i;
        if is_word(d, k, b"id") { m.id = string_at(d, v) }
        else if is_word(d, k, b"model") { m.model = string_at(d, v) }
        else if is_word(d, k, b"usage") { if d.get(v) == Some(&b'{') { m.usage = v } }
        else if is_word(d, k, b"timestamp") { m.ts = time_at(d, v) }
        else if is_word(d, k, b"created_at") { m.made = time_at(d, v) }
        else if is_word(d, k, b"metadata") { m.meta = string_in(d, v, b"model") }
        let e = skip_value(d, v);
        o.done(e);
    }
    if o.bad { BAD } else { o.i }
}

pub fn read_claude_line(d: &[u8], names: &mut Names, out: &mut Vec<Ev>) {
    let Some(mut o) = Obj::open(d, skip_space(d, 0)) else { return };
    let mut m = Message { id: None, model: None, usage: BAD, ts: None, made: None, meta: None };
    let (mut ts, mut made, mut made2) = (None, None, None);
    let (mut msg_id, mut req, mut req2, mut model, mut payload) = (None, None, None, None, None);
    let mut usage_at = BAD;
    let mut cost = -1.0f64;
    let mut n = Counts::default();
    while let Some(k) = o.next(d) {
        let v = o.i;
        let end;
        if is_word(d, k, b"message") { end = read_message(d, v, &mut m) }
        else {
            if is_word(d, k, b"type") { if let Some(s) = string_at(d, v) { if !is_word(d, s, b"assistant") { return } } }
            else if is_word(d, k, b"timestamp") { ts = time_at(d, v) }
            else if is_word(d, k, b"created_at") { made = time_at(d, v) }
            else if is_word(d, k, b"createdAt") { made2 = time_at(d, v) }
            else if is_word(d, k, b"messageId") { msg_id = string_at(d, v) }
            else if is_word(d, k, b"requestId") { req = string_at(d, v) }
            else if is_word(d, k, b"request_id") { req2 = string_at(d, v) }
            else if is_word(d, k, b"model") { model = string_at(d, v) }
            else if is_word(d, k, b"payload") { payload = string_in(d, v, b"model") }
            else if is_word(d, k, b"usage") { if d.get(v) == Some(&b'{') { usage_at = v } }
            else if is_word(d, k, b"costUSD") {
                let e = skip_value(d, v);
                if e != BAD && d[v] != b'n' {
                    cost = std::str::from_utf8(&d[v..e]).ok().and_then(|s| s.parse().ok()).unwrap_or(-1.0);
                }
            }
            else { n.read(d, k, v) }
            end = skip_value(d, v);
        }
        o.done(end);
    }
    if o.bad || skip_space(d, o.i) != d.len() { return }

    let Some(when) = ts.or(made).or(made2).or(m.ts).or(m.made) else { return };
    let at = if m.usage != BAD { m.usage } else { usage_at };
    let mut u = Usage::default();
    if at != BAD {
        let Some(got) = read_usage(d, at) else { return };
        u = got;
    }
    let named = m.model.or(u.model).or(model).or(payload).or(m.meta);
    let Some(name) = model_name(d, named) else { return };
    let c = u.n;
    let mut ev = Ev {
        ts: when, hash: 0, cost: 0.0,
        inp: small(c.inp.or(c.inp2).or(n.inp).or(n.inp2)),
        cw: small(c.cw.or(c.cw2).or(n.cw).or(n.cw2)),
        cr: small(c.cr.or(c.cr2).or(c.cd).or(c.cd2).or(n.cr).or(n.cr2).or(n.cd).or(n.cd2)),
        out: small(c.out.or(c.out2).or(n.out).or(n.out2)),
        rs: small(c.rs.or(c.rs2).or(c.rs3)),
        h1: small(Some(u.h1)), model: 0, flags: 0,
    };
    if ev.total() == 0 { return }
    if u.fast { ev.flags |= FAST }

    let id = m.id.or(msg_id);
    let rq = req.or(req2);
    let mut base = 0xcbf29ce484222325u64;
    if id.is_some() || rq.is_some() {
        if let Some(s) = id { base = fnv(base, &d[s.a..s.b]) }
        base = fnv(base, b":");
        if let Some(s) = rq { base = fnv(base, &d[s.a..s.b]) }
        ev.hash = base;
        ev.flags |= HAS_HASH;
    }
    ev.model = names.id(&d[name.a..name.b]);
    let shared = ev.flags;
    if cost >= 0.0 { ev.cost = cost; ev.flags |= HAS_COST }
    out.push(ev);
    if u.steps != BAD && d[u.steps] == b'[' { read_advisors(d, u.steps, when, base, shared, names, out) }
}

fn read_advisors(d: &[u8], at: usize, when: i64, base: u64, flags: u8, names: &mut Names, out: &mut Vec<Ev>) {
    let mut i = skip_space(d, at + 1);
    let mut idx = 0u64;
    while i < d.len() && d[i] != b']' {
        if string_in(d, i, b"type").is_some_and(|s| is_word(d, s, b"advisor_message")) {
            if let Some(u) = read_usage(d, i) {
                if let Some(name) = model_name(d, u.model) {
                    let mut ev = Ev {
                        ts: when, hash: 0, cost: 0.0, inp: small(u.n.inp), cw: small(u.n.cw), cr: small(u.n.cr),
                        out: small(u.n.out), rs: small(u.n.rs), h1: small(Some(u.h1)), model: 0, flags,
                    };
                    if ev.total() > 0 {
                        if flags & HAS_HASH != 0 { ev.hash = fnv(fnv(base, b":advisor:"), idx.to_string().as_bytes()) }
                        ev.model = names.id(&d[name.a..name.b]);
                        out.push(ev);
                    }
                }
            }
        }
        let e = skip_value(d, i);
        if e == BAD { return }
        i = skip_space(d, e);
        if i < d.len() && d[i] == b',' { i = skip_space(d, i + 1) }
        idx += 1;
    }
}

pub fn read_claude_text(d: &[u8], usage: &Finder, names: &mut Names, seen: &mut U64Map<u32>, out: &mut Vec<Ev>) {
    let mut i = 0;
    let mut fresh: Vec<Ev> = Vec::new();
    while i < d.len() {
        let Some(h) = usage.find(&d[i..]) else { break };
        let hit = i + h;
        let mut start = hit;
        while start > i && d[start - 1] != b'\n' { start -= 1 }
        let end = find_byte(d, hit, b'\n');
        fresh.clear();
        read_claude_line(&d[start..end], names, &mut fresh);
        for &ev in &fresh {
            if ev.flags & HAS_HASH != 0 {
                if let Some(&p) = seen.get(&ev.hash) { out[p as usize] = out[p as usize].merge(ev); continue }
                seen.insert(ev.hash, out.len() as u32);
            }
            out.push(ev);
        }
        i = end + 1;
    }
}
