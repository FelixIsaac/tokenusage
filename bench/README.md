# Rust, Blood, and Rust again

`blood/` is the Claude Code part of `tu` in Blood: it finds the logs, reads them, keeps a cache and
prints daily, weekly or monthly totals as JSON. `bench/rust-twin/` is that port translated back to
Rust, function by function. It is a control: what differs between the two is the language and its library.

To run it, put a frozen copy of some logs in `$TU_BENCH/home/.claude/projects`, the price lists from
`~/Library/Caches/tokenusage` in `$TU_BENCH/home/Library/Caches/tokenusage`, and the two programs in
`$TU_BENCH` as `tu-blood` and `tu-twin`. Every program runs with that folder as its home.

| Script | What it answers |
|---|---|
| `compare.py a.json b.json` | do two reports agree on every day, model and token count? |
| `grow.py` | are logs that were cut off and then grew still counted right? |
| `race.py 8 20` | how long does each take, when they take turns? |
| `rounds.py collect`, `rounds.py show` | the same, sorted into quiet and busy moments |
| `work.py 7` | how many instructions does each need? Hardly moves when the computer is busy |

Results on 28 December 2026: Apple M5, 10 cores, 19,609 logs, 4.32 GB, files already in memory, other
programs running (load about 42). Median milliseconds, best in brackets.

| | From scratch | Cached |
|---|---:|---:|
| Rust, `tu` 1.14.0 (Homebrew) | 2151 (1503) | 394 (150) |
| Blood 0.0.22 | 890 (654) | 146 (94) |
| Blood, asking for each file's size on its own | 928 (631) | 170 (102) |
| Rust twin | 961 (663) | 179 (103) |
| Rust twin without the thread priority Blood asks macOS for | 1338 (846) | 185 (106) |

Those runs used Blood's plain release build and a twin without overflow checks. Blood keeps the checks in release builds, so the
twin now has them too, and Blood is built with `--lto thin` like the twin. Neither changed much: the checks cost the twin about 4% more
instructions, and link-time optimisation saves Blood 3% (thin) to 5% (full).

A review of the Blood code later the same day led to three changes, tried one at a time and counted in billions of instructions
(from scratch, medians of 5):

| | Blood | Rust twin |
|---|---:|---:|
| Before | 20.7 | 22.0 |
| Find the start of a line with one SIMD search instead of byte by byte | 16.4 | |
| Move new entries instead of copying them, add up runs of one day and model | 15.7 | 15.3 |
| No overflow checks in the scanner: no gain, so they stay | 15.6 | |

The times in the first table are from before these changes.

**The first table is a busy computer.** With little else running (10 rounds, load 3 to 8, after the changes above) the gap is much
smaller, from scratch in milliseconds: `tu` 1.14.0 641, twin with plain threads 577, twin 493, Blood 506. `rounds.py` sorts rounds by how
idle the processor is and collects both cases; use its numbers, not the first table's, for any claim.

`tu` 1.14.0 can do far more than the port; its other sources, its history and its quota checks were switched off.
