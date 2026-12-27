//! Same as `blood/tu/json.blood`.
use memchr::{memchr, memchr2};

pub const BAD: usize = usize::MAX;

#[derive(Clone, Copy)]
pub struct Span { pub a: usize, pub b: usize }

#[inline(always)]
fn is_space(c: u8) -> bool { matches!(c, b' ' | b'\n' | b'\r' | b'\t') }

#[inline]
pub fn skip_space(d: &[u8], mut i: usize) -> usize {
    while i < d.len() && is_space(d[i]) { i += 1 }
    i
}

#[inline]
fn string_end(d: &[u8], mut i: usize) -> usize {
    while i < d.len() {
        let Some(h) = memchr2(b'"', b'\\', &d[i..]) else { return BAD };
        let hit = i + h;
        if d[hit] == b'"' { return hit }
        i = hit + 2;
    }
    BAD
}

pub fn skip_value(d: &[u8], at: usize) -> usize {
    if at >= d.len() { return BAD }
    let c = d[at];
    if c == b'"' {
        let e = string_end(d, at + 1);
        return if e == BAD { BAD } else { e + 1 };
    }
    if c == b'{' || c == b'[' {
        let mut depth = 1u64;
        let mut i = at + 1;
        while i < d.len() {
            let x = d[i];
            if x == b'"' {
                let e = string_end(d, i + 1);
                if e == BAD { return BAD }
                i = e + 1;
            } else {
                i += 1;
                if x == b'{' || x == b'[' { depth += 1 }
                else if x == b'}' || x == b']' {
                    depth -= 1;
                    if depth == 0 { return i }
                }
            }
        }
        return BAD;
    }
    let mut i = at;
    while i < d.len() {
        let x = d[i];
        if x == b',' || x == b'}' || x == b']' || is_space(x) { break }
        i += 1;
    }
    if i == at { BAD } else { i }
}

pub struct Obj { pub i: usize, first: bool, pub bad: bool }

impl Obj {
    #[inline]
    pub fn open(d: &[u8], at: usize) -> Option<Obj> {
        if at < d.len() && d[at] == b'{' { Some(Obj { i: at + 1, first: true, bad: false }) } else { None }
    }

    pub fn next(&mut self, d: &[u8]) -> Option<Span> {
        let mut i = skip_space(d, self.i);
        if i < d.len() && d[i] == b'}' { self.i = i + 1; return None }
        if !self.first {
            if i >= d.len() || d[i] != b',' { self.bad = true; return None }
            i = skip_space(d, i + 1);
        }
        self.first = false;
        if i >= d.len() || d[i] != b'"' { self.bad = true; return None }
        let e = string_end(d, i + 1);
        if e == BAD { self.bad = true; return None }
        let v = skip_space(d, e + 1);
        if v >= d.len() || d[v] != b':' { self.bad = true; return None }
        self.i = skip_space(d, v + 1);
        Some(Span { a: i + 1, b: e })
    }

    #[inline]
    pub fn done(&mut self, end: usize) { if end == BAD { self.bad = true } else { self.i = end } }
}

#[inline]
pub fn string_at(d: &[u8], at: usize) -> Option<Span> {
    if at >= d.len() || d[at] != b'"' { return None }
    let e = string_end(d, at + 1);
    if e == BAD { None } else { Some(Span { a: at + 1, b: e }) }
}

#[inline]
pub fn is_word(d: &[u8], s: Span, word: &[u8]) -> bool { &d[s.a..s.b] == word }

pub fn count_at(d: &[u8], at: usize) -> Option<u64> {
    if at >= d.len() || d[at] == b'n' { return None }
    let mut i = if d[at] == b'"' { at + 1 } else { at };
    if i < d.len() && d[i] == b'-' { return Some(0) }
    let mut n = 0u64;
    let from = i;
    while i < d.len() && d[i].is_ascii_digit() {
        if i - from >= 18 { return Some(n) }
        n = n * 10 + (d[i] - b'0') as u64;
        i += 1;
    }
    if i == from { None } else { Some(n) }
}

#[inline]
pub fn find_byte(d: &[u8], from: usize, b: u8) -> usize { memchr(b, &d[from..]).map_or(d.len(), |p| from + p) }
