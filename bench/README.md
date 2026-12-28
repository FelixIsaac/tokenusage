# Making a cached run four times faster

`blood/` is the Claude Code part of `tu`, written in [Blood](https://github.com/anomalyco/blood): it finds the logs, reads them, keeps a cache and
prints daily, weekly or monthly totals as JSON. The rest of `tu` is not ported. AI agents wrote the code.

## Results

28 December 2026. Apple M5, 10 cores, 24 GB, 19,609 logs (4.32 GB). Medians of 30 rounds in milliseconds, with the middle half of the rounds in
brackets. In every round all programs run once in random order, and at least 70% of the processor was idle just before and just after it.

| | Cached run, nothing new to read | Everything from scratch, files in memory |
|---|---:|---:|
| Rust, `tu` 1.14.0 (Homebrew) | 106 (101-113) | 455 (426-642) |
| Blood, first design | 78 (76-87) | 420 (375-597) |
| Rust, the same design (`rust-twin/`) | 78 (75-82) | 469 (369-594) |
| **Blood, final design** | **25 (23-33)** | **305 (244-367)** |

- **Blood and Rust tie** when the design is the same: Blood was faster in 12 of 30 rounds, Rust in 18. The final design was not tried in Rust, but
  nothing in it needs Blood.
- **On a busy computer** (at most 35% idle, 30 rounds, build 577d417) a cached run took 406 ms with `tu` and 77 with the final design.
- **From disk**, with nothing in memory: 1.26 s with `tu`, 1.05 s with the final design (3 runs).
- `tu` 1.14.0 does far more than this port. Its other sources, its history and its quota checks were switched off.
- Every program gives the same token counts: 391 days and models, 129 weekly and 49 monthly rows, and daily totals in five time zones.

## Where the time went

In the first design a cached run took 78 ms: 49 to find what had changed and 21 to add up. In the final design they take 17 and 2.

- **An unchanged folder isn't listed again.** Listing a folder is work for one thread, and one folder held 13,031 logs. A folder's change time moves when
  something in it is added, removed or renamed. If it hasn't moved, the logs known from last time are checked one by one on all cores.
- **Time zones are looked up once per day of logs.** `localtime_r` answers one thread at a time.
- **Opening files is nearly serial in macOS.** This matters from scratch: 19,609 opens take 0.2 to 0.25 s with 4 threads or with 10, and 10 threads use
  up to twice the processor time. So a few workers take the small files while the others scan the big ones.
- **Nested values are skipped 64 bytes at a time,** with simdjson's arithmetic for quotes and backslashes.

## Can the folder shortcut miss a log?

It uses the change time (`ctime`), which programs can't set, so `rsync -a` or `touch` can't hide a new log. A folder that changed within the last second,
or that couldn't be read, is listed again next time. `torture.py` makes random changes (adding, editing, cutting, moving, deleting, putting folder times
back, locking folders, cutting saves short) and compares every cached run with a fresh one: 2,250 batches, no differences.

What it can't notice: an edit in the middle of a log that also grew before the next run. Claude Code only adds to its logs. `--no-cache` always reads everything.

## Run it yourself

macOS on Apple silicon, Blood 0.0.22, Rust, Python 3 and `tu` 1.14.0 from Homebrew.

```sh
export TU_BENCH=~/tu-bench && mkdir -p $TU_BENCH/home/.claude $TU_BENCH/home/Library/Caches
cp -cR ~/.claude/projects $TU_BENCH/home/.claude/projects                       # a frozen copy; it takes no extra space on APFS
cp -R ~/Library/Caches/tokenusage $TU_BENCH/home/Library/Caches/                # the price lists; run tu once first

(cd blood && blood build tu --release --lto thin -o $TU_BENCH/tu-final)         # the final design
(cd bench/rust-twin && cargo build --release && cp target/release/tu-twin $TU_BENCH/)
git worktree add ../first-design bd0eeb7                                        # the design the twin copies
(cd ../first-design/blood && blood build tu --release --lto thin -o $TU_BENCH/tu-blood)

python3 bench/rounds.py collect    # stops at 30 quiet and 30 busy rounds, or after 5 hours
python3 bench/rounds.py show
```

| Script | What it answers |
|---|---|
| `rounds.py` | how long does each program take, on a quiet and on a busy computer? |
| `cold.py 3` | and when the files have to come from disk? |
| `work.py 7` | how many instructions does each need? Hardly moves when the computer is busy |
| `compare.py a.json b.json` | do two reports agree on every day, model and token count? |
| `torture.py 150 SEED`, `rewrite.py` | does the cache notice every kind of change to the logs? |
