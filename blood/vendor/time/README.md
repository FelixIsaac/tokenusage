# time

Pure-Blood RFC 8536 / RFC 9636 TZif (v1–v4) reader, POSIX TZ footer evaluator, and named time-zone loader. Zero `unsafe`, zero FFI.

`TimeZone.parse`, `TimeZone.utc`, `TimeZone.fixed`, and all lookup methods are pure (`needs {}`) and operate on byte slices so they work identically on native, VM, and Wasm targets. `load_from_dir` and `load_system` are the only functions that require `std.sys.Fs`.

## Key exports

- `tzif.blood` — `TimeZone`, `ZoneInfo`, `LocalResolve`, `TzError`, `TzErrorKind`, `MAX_TZIF_BYTES`
  - `TimeZone.parse(bytes)` — strict TZif v1–v4 parser (overflow-checked bounds, `typecnt <= 256`, shared NUL-terminated designation table, strictly increasing transitions, `isut`/`isstd` consistency, and trailing POSIX TZ footers validated against the final explicit transition); leap-second (`right/*`) files with `leapcnt != 0` are rejected with `TzErrorKind.UnsupportedLeapSeconds`. For compatibility, v2 footers accept v3+ signed `-167..=167` transition hours (an RFC 8536/9636 section 3.3.2 relaxation).
  - `TimeZone.utc()`, `TimeZone.fixed(offset_secs, abbrev)` — fixed-offset constructors
  - `TimeZone.offset_at(unix_secs)`, `TimeZone.offset_at_timestamp(t)`, `TimeZone.date_time_at(t)` — `O(log N)` transition lookup (time type `0` before the first transition per RFC 8536/9636 §3.2) with exact proleptic-Gregorian POSIX footer evaluation across the full `i64` second range
  - `TimeZone.resolve_local(local_unix_secs)`, `TimeZone.resolve_civil(dt)` — maps a wall-clock time to `Unique`, `Ambiguous` (fall-back fold), or `Gap` (spring-forward skip)
  - `TimeZone.version()`, `TimeZone.transition_count()`, `TimeZone.footer()` — metadata accessors
- `load.blood` — `DEFAULT_ZONEINFO_DIR`, `is_valid_zone_name`, `load_from_dir`, `load_system`
  - Validates zone names against path traversal (non-empty, `<= 255` bytes, printable ASCII, no leading/trailing `/`, no empty/`./..` segment, no `\` or `:`)
  - Reads through `std.sys.Fs.read_regular_bounded_nofollow` capped at `MAX_TZIF_BYTES` (1 MiB); final-component symlinks (such as alias links in some system `zoneinfo` trees) are refused

## Tests

```sh
blood check pkg/time/
blood test pkg/time/tzif_tests.blood pkg/time/load_tests.blood
```
