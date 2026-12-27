# walk

The shared directory walk behind `bgrep`, `bfd`, `bdu`, and `blood-loc`, in pure Blood. For
streaming serial walks, a caller pulls one `Entry` at a time without a second walker; for parallel
trees, `par_walk.blood` provides a descriptor-relative work-stealing walker.

## What it does

- **One listing per directory.** `Fs.list` already carries each entry's kind from the kernel's
  `d_type`, so a file, directory or symlink costs no extra `lstat`. Only `-t e` asks for a size.
- **Darwin lists with one `getattrlistbulk(2)`.** `darwin_bulk.blood` asks the kernel for names,
  kinds, sizes, mtimes and modes in the same syscall that lists a directory, so on macOS a size or
  modification-time filter (`bfd -S`, `--changed-*`), `-t e`/`-t x` and the `-t s|p|b|c` bits read
  the listing instead of one `fstatat` per entry. `RawListConfig.want_meta` turns it on, each
  `RawDirItem` then carries a `BulkMeta`, and a volume that cannot answer bulk (some FUSE and
  network mounts) falls back to the `getdirentries64` cursor transparently.
- **Ignore files come out of that same listing.** `.gitignore`, `.ignore`, and `.rgignore` are found
  by name in the entries already read, so a directory without them costs no probe. Walks also discover
  upward ancestor `.git` directories (including worktree/submodule `.git` pointer files), ancestor
  `.gitignore`/`.ignore`/`.rgignore`, `.git/info/exclude`, and optional global gitignore files
  (`resolve_global_ignore`). Ignore files strip leading UTF-8 BOMs and stack in precedence tiers
  (`add_tiered` / `add_bytes_tiered`). `GitIgnorePolicy { RepoOnly, Always, ForceRepo, Never }` decides
  whether `.gitignore` waits for a repository (`RepoOnly` is `rg --require-git`, the default;
  `Always` is `--no-require-git`); callers also choose whether `.git` is entered and whether hidden
  entries are shown.
- **Every ignore source has its own switch.** `IgnoreOptions` carries `no_ignore_dot`
  (`--no-ignore-dot`: no `.ignore`/`.rgignore`/`.fdignore`), `no_ignore_global`
  (`--no-ignore-global`), `no_ignore_exclude` (`--no-ignore-exclude`), `no_ignore_files`
  (`--no-ignore-files`, which drops every `--ignore-file` rule) and
  `ignore_file_case_insensitive` (`--ignore-file-case-insensitive`: rule patterns keep their
  exact bytes and only the `exact`/`ext` bucket keys and Bloom masks are indexed folded, so the
  matchers fold literals and class ranges while matching and `[[:upper:]]` or `[A-_]` keep their
  meaning; queried paths are never rewritten). `RawOptions.one_file_system`
  (`--one-file-system`) records each root's `st_dev` and never descends into a child directory on a
  different one. `Options.ignore` / `RawOptions.ignore` default to today's sources, so a caller that names
  none of them walks exactly as before.
- **`.fdignore` is opt-in and outranks every shared source.** `RawOptions.tool = ToolIgnore.FdIgnore` (bfd) loads
  `.fdignore` from the walked root, every ancestor and every entered directory at `Tier.FdIgnore`,
  above `.rgignore`/ignore/global rules, so its `!` rules re-include (and prune) exactly like the
  shared tiers while a broken `.fdignore` reports through `bad`/`errors` like any ignore file.
- **A whitelist beats the hidden filter, exactly like `rg`.** A dotfile/dotdir is kept when hidden
  entries are requested or an ignore rule re-includes it with `!` (`!.env.example`, `!.gitignore`,
  `!.dir/`); `.git` stays skipped unless `enter_git` is set or a `!` rule names it. `hidden_allowed`
  is the single policy behind `Walk`, `RawWalk`, and bgrep's raw walkers.
- **A forward-only glob matcher.** `*` stays inside one path segment, `**` spans zero or more whole
  segments (`**/x` matches `x` at the root, `a/**/b` matches `a/b`), and a single star is retried
  one byte further on a mismatch, so `*a*a*a*a*b` is linear and never backtracks exponentially.
- **No recursion.** An explicit frame stack, capped at `MAX_DEPTH = 4096`, ends any pathological tree.
- **Nothing ends the walk.** A directory that cannot be listed, and an ignore file that cannot be
  read (or is not valid UTF-8 when `IgnoreOptions.report_non_utf8` or `ToolIgnore.FdIgnore` is active),
  are recorded in `Walk.all_errors` / `RawWalk.all_errors` while the walk continues.
- **Parallel work stealing (`par_walk.blood`).** Bounded descriptor-relative traversal up to
  `MAX_WORKERS = 32`, with per-worker FD pin budgeting (`FdPlan`, `compute_fd_plan`,
  `compute_fd_plan_for`), `DirJob` / `ActiveDirJob`, `StealConfig`, `StealShared`, `StealWorker`, and
  `detach_job_pin`. Callers start the workers with `std.tasks.run_workers`.

## API

- `EntryKind { File, Dir }` and `CaseMode { Sensitive, Insensitive }` — explicit enums for
  directory-only matching and ASCII case-folding parameters across glob and ignore queries.
- `Ignore` — `empty`, `set_fold` (taking `CaseMode`), `is_fold`, `add`, `add_tiered`,
  `add_bytes_tiered`, `verdict`, `ignored` (taking `EntryKind`), `mark`, `rewind`, `enter_repo`,
  `peek_repo`, `restore_repo`; a tiered stack of rules, the last match winning.
- `Glob` — `parse`, `matches` (taking `EntryKind`); plus `excluded`, `excluded_bytes`,
  `exclude_verdict_entry`, `allowed`, and `allowed_entry` for `-E` and `--glob` lists.
- `glob_at`, `glob_at_bytes` (taking `CaseMode`), `glob_at_bytes_with` / `GlobOptions` — the
  matcher itself, with optional ASCII case folding and (on `glob_at_bytes_with`) `cross_separator`
  so `*`, `?`, and `[...]` may match `/` (with `**` collapsing to `*`).
- `Walk` / `Options` / `Entry` — `GitIgnorePolicy`, `IgnoreOptions`, `Options.new` (`sorted = true`,
  `global_ignore`), `resolve_global_ignore`, `root_stat`, `Walk.new`, `Walk.next`, `Walk.all_errors`.
- `RootIgnore` / `DirIgnore` — `is_ignored_entry` and `entry_verdict` (taking `EntryKind`; `Some(true)` ignored,
  `Some(false)` re-included, `None` unmatched) so a `!` whitelist can also un-hide a dot-entry.
- `par_walk.blood` — `MAX_WORKERS = 32`, `FdPlan`, `compute_fd_plan`, `compute_fd_plan_for`,
  `DirJob`, `ActiveDirJob`, `StealConfig`, `StealShared`, `StealWorker`, `detach_job_pin`; callers
  start the workers with `std.tasks.run_workers<T>(workers, run_one)`.
- `DigBank` — `DigBank.new`, `DigBank.publish`, `DigBank.take`, `DigBank.release`,
  `DigBank.snapshot`, `DigBank.live_slots`, `publish_dig`, `resolve_dig`, `release_dig`,
  `publish_and_release_dig`, `retain_dig`; the one refcounted per-directory `DirIgnore` snapshot bank
  that `bgrep` and `bfd` both queue jobs through (bgrep's three walkers share `walk.DigBank`).
  Each handle packs a generation beside its slot, so a stale handle from a finished job can never
  free, read or bump the snapshot that later recycled its slot.
- `RawWalk` / `RawOptions` — the raw `DirFd` backend: `RawWalk.new`, `RawWalk.next`,
  `RawWalk.all_errors`, `RawOptions.ignore`, `RawOptions.one_file_system`, `dir_dev`. An explicit
  non-regular root (`/dev/null`, a FIFO) is yielded like `rg --files /dev/null` answers it.

Pure Blood: `package.blood` declares `caps: [.Env, .Fs]` and `test_caps: [.Env, .Fs, .Process, .Scheduler]` (authority follows each function's `needs {}`: `std.sys.Fs`, `std.sys.Env`, `std.os.Libc`, and `DarwinBulkSys`), no C sources, no `unsafe`, and one macOS-only FFI symbol (`getattrlistbulk(2)` via `DarwinBulkSys` in `darwin_bulk.blood`).
