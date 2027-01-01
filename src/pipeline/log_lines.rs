//! Reads a log line by line, passing over lines that can't matter in bulk.

use std::cell::Cell;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

use memchr::memmem::Finder;

const CHUNK: usize = 256 * 1024;
/// How many bytes before the place a log was read up to are kept as a fingerprint.
const TAIL: u64 = 256;

thread_local! {
    static BUFFER: Cell<Vec<u8>> = const { Cell::new(Vec::new()) };
}

/// A fingerprint of the bytes just before `offset`, to tell a log that was added to from one that
/// was rewritten. Leaves the file at `offset`.
pub(super) fn read_tail_mark(file: &mut File, offset: u64) -> Option<u64> {
    let len = offset.min(TAIL);
    let mut bytes = [0u8; TAIL as usize];
    let bytes = &mut bytes[..len as usize];
    file.seek(SeekFrom::Start(offset - len)).ok()?;
    file.read_exact(bytes).ok()?;
    Some(super::parsing::fnv1a_64(bytes))
}

pub(super) struct Line<'a> {
    /// Without its line ending.
    pub bytes: &'a [u8],
    /// False for a last line that has no newline yet: more of it may still be written.
    pub finished: bool,
}

pub(super) struct LogLines<'m> {
    file: File,
    buf: Vec<u8>,
    start: usize,
    /// The end of the last whole line in `buf`.
    whole: usize,
    end: usize,
    /// Bytes of the file that may still be read.
    left: u64,
    eof: bool,
    /// Lines without this text are passed over.
    marker: Option<&'m Finder<'m>>,
    /// Lines passed over so far.
    pub skipped: usize,
    /// Bytes handed out or passed over, counting whole lines only.
    pub consumed: u64,
}

impl<'m> LogLines<'m> {
    /// Reads at most `limit` bytes from where `file` is now.
    pub(super) fn new(file: File, limit: u64, marker: Option<&'m Finder<'m>>) -> Self {
        // One buffer serves all the logs a thread reads.
        let mut buf = BUFFER.take();
        let size = CHUNK.min(usize::try_from(limit).unwrap_or(CHUNK)).max(1);
        if buf.len() < size {
            buf.resize(size, 0);
        }
        Self {
            file,
            buf,
            start: 0,
            whole: 0,
            end: 0,
            left: limit,
            eof: false,
            marker,
            skipped: 0,
            consumed: 0,
        }
    }

    pub(super) fn into_file(self) -> File {
        if self.buf.len() <= 4 * CHUNK {
            BUFFER.set(self.buf);
        }
        self.file
    }

    pub(super) fn next(&mut self) -> std::io::Result<Option<Line<'_>>> {
        loop {
            self.pass_over();
            if self.start < self.whole {
                let from = self.start;
                let len =
                    memchr::memchr(b'\n', &self.buf[from..self.whole]).unwrap_or(self.whole - from);
                self.start = (from + len + 1).min(self.whole);
                self.consumed += (self.start - from) as u64;
                let mut bytes = &self.buf[from..from + len];
                bytes = bytes.strip_suffix(b"\r").unwrap_or(bytes);
                return Ok(Some(Line {
                    bytes,
                    finished: true,
                }));
            }
            if self.eof {
                if self.start == self.end {
                    return Ok(None);
                }
                let from = std::mem::replace(&mut self.start, self.end);
                self.whole = self.end;
                return Ok(Some(Line {
                    bytes: &self.buf[from..self.end],
                    finished: false,
                }));
            }
            self.fill()?;
        }
    }

    /// Moves to the next whole line that has the marker.
    fn pass_over(&mut self) {
        let Some(marker) = self.marker else { return };
        let region = &self.buf[self.start..self.whole];
        if region.is_empty() {
            return;
        }
        let skip = match marker.find(region) {
            Some(hit) => memchr::memrchr(b'\n', &region[..hit]).map_or(0, |at| at + 1),
            None => region.len(),
        };
        self.skipped += memchr::memchr_iter(b'\n', &region[..skip]).count();
        self.start += skip;
        self.consumed += skip as u64;
    }

    fn fill(&mut self) -> std::io::Result<()> {
        self.buf.copy_within(self.start..self.end, 0);
        self.end -= self.start;
        self.start = 0;
        self.whole = 0;
        if self.end == self.buf.len() {
            self.buf.resize(self.buf.len() * 2, 0);
        }
        let room = self.buf.len() - self.end;
        let want = usize::try_from(self.left).map_or(room, |left| left.min(room));
        let got = loop {
            match self.file.read(&mut self.buf[self.end..self.end + want]) {
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                other => break other?,
            }
        };
        // Only the new part can hold a newline: what was carried over had none.
        let fresh = self.end;
        self.end += got;
        self.left -= got as u64;
        self.eof = got == 0 || self.left == 0;
        if let Some(at) = memchr::memrchr(b'\n', &self.buf[fresh..self.end]) {
            self.whole = fresh + at + 1;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &[u8], marker: Option<&str>, name: &str) -> (Vec<(String, bool)>, usize, u64) {
        let path = std::env::temp_dir().join(format!("tu-lines-{name}-{}", std::process::id()));
        std::fs::write(&path, text).unwrap();
        let finder = marker.map(Finder::new);
        let mut reader = LogLines::new(File::open(&path).unwrap(), u64::MAX, finder.as_ref());
        // A tiny buffer puts line ends and markers on every possible border.
        reader.buf = vec![0; 3];
        let mut out = Vec::new();
        while let Some(line) = reader.next().unwrap() {
            out.push((
                String::from_utf8_lossy(line.bytes).into_owned(),
                line.finished,
            ));
        }
        let _ = std::fs::remove_file(&path);
        (out, reader.skipped, reader.consumed)
    }

    #[test]
    fn reads_every_line_and_knows_which_are_finished() {
        let (out, skipped, consumed) = lines(b"one\r\n\ntwo and more\nhalf", None, "all");
        let want = [
            ("one", true),
            ("", true),
            ("two and more", true),
            ("half", false),
        ];
        assert_eq!(out, want.map(|(a, b)| (a.to_string(), b)));
        assert_eq!((skipped, consumed), (0, 19));
    }

    #[test]
    fn passes_over_lines_without_the_marker() {
        let text = b"no\nno\nyes 1\nno\nyes 2\nno\nlast yes";
        let (out, skipped, consumed) = lines(text, Some("yes"), "marker");
        let want = [("yes 1", true), ("yes 2", true), ("last yes", false)];
        assert_eq!(out, want.map(|(a, b)| (a.to_string(), b)));
        assert_eq!((skipped, consumed), (4, 24));
    }
}
