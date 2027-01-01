# Changelog

All notable changes to this project are documented in this file.

## [1.16.0] - 2027-01-02

Upgrading rebuilds the parse cache once.

### Performance
- **Daily, weekly and monthly reports in half the time of 1.15.2:** 54 to 27 ms on 19,609 Claude Code logs (4.3 GB), with a third of the memory (111 to 36 MB). The more finished logs there are, the more it saves: on 64,000 logs a monthly report went from 264 to 78 ms.
- Claude Code logs that haven't changed for a day are kept as one sum per day, model, session and project (`days-*.bin` beside the parse cache). Every log's size and time are still checked. When a finished log changes or disappears, a newer log repeats one of its requests, or prices, time zone or version change, everything is added up in full and the sums are made again. Reports with `--since`, `--until` or `--with-activity` work as before.

### Fixed
- **Fast mode priced as normal:** When the first log line of a request didn't name its speed and a later one said `fast`, the request was priced at the normal rate.
- **Cache lost between two looks:** If the parse cache could be listed but not opened right after, its logs were left out of that report. They are read now.

## [1.15.2] - 2027-01-02

### Fixed
- **Saved days that didn't add up:** For days in `history.db`, each column kept the highest number any run had seen, so a day could mix several runs and its columns didn't add up to its total. Now all columns come from the run that saw the most tokens. Days that are already uneven are replaced when a run sees at least as many tokens as were saved; where the old logs are gone, they stay as they are. Totals don't change, and reports limited to one tool (`tu claude`) were never affected.

## [1.15.1] - 2027-01-01

Upgrading rebuilds the parse cache once.

### Fixed
- **Refused attempts are counted:** When one Claude model refuses partway and another finishes the answer, both are billed, but only the second was counted. The first now appears under its own model. Attempts refused before any output stay out: only some of them are billed, and the logs rarely say which.

### Changed
- **Site and marketing texts** no longer claim to be 214x faster than ccusage. That compared versions from early 2026. They now give the times measured for 1.15.0.

## [1.15.0] - 2027-01-01

Upgrading rebuilds the parse cache once. With many logs the first run takes longer and shows how far it is. Recorded days in `history.db` are kept as they are, so a day that an older version counted too high stays too high there; `--no-history-db` shows what the logs say.

### Fixed
- **Prompts counted twice through a gateway:** Some gateways log one Claude Code request first as all new input and then with its cache split. The highest value of each field was kept, so the same prompt was counted as both. Now one snapshot per request is kept.
- **Half-written lines lost:** When `tu` read a log while its last line was still being written, that request was never counted afterwards. It is now read again once it is finished.
- **Rewritten logs misread:** A log that was replaced by something longer was read on from the old place. `tu` now notices and reads it from the start.
- **Changing rankings:** A request that a resumed or forked session had copied was credited to whichever log was read first, so `tu rank` and `tu session` could differ from run to run. The same log gets it every time now. Totals were not affected.
- **Repeated Codex lines and Pi session names** could differ between a cached and a fresh run.
- **Contradicting provider shares** in Insights: both now leave out history that has no known provider.
- **Session table:** The first column is called `Session`, and session IDs are no longer split over two lines.

### Performance
- **Faster repeat runs:** On 19,609 Claude Code logs (4.3 GB), a run with nothing new to read went from 91 to 52 ms, and reading everything again takes 15 to 20% less time. Peak memory with nothing new to read went from 188 to 112 MB. (Measured again on a quiet computer. The first release notes had times from a busy one, which made the second gain look bigger.) See the README for the setup.
- **Unchanged folders are not listed again.** `tu` remembers the names in each folder and checks the folder's change time (`ctime`), which programs can't set back. Every log's own size and time are still checked. Not on Windows, which has no such time.
- **Logs are read in large pieces**, passing over lines without usage in bulk, with big and small logs handled by separate threads.
- **Less work per request:** names are shared instead of copied, hashing is faster, and each local day is looked up once instead of once per log.

### Changed
- **Clearer token columns:** `Input` is now `Uncached Input`, because it only counts prompt tokens that were neither read from nor written to the cache. The medium-width table shows `Prompt` (uncached + cache write + cache read), `Output` and `Cached %`, so `Prompt` + `Output` adds up to `Total Tokens`. `Cache Create` is now `Cache Write` everywhere. JSON field names are unchanged.
- **Easier to read:** Numbers are right-aligned, amounts have thousands separators, and Insights says that costs are API list prices and not a subscription bill.
- **Progress for long reads:** Daily, weekly and monthly reports say how much has been read when there is more than 1 GB to go through.
- **Library:** In `UsageEvent`, `model`, `session` and `file_path` are now `Arc<str>` and `project` is `Option<Arc<str>>`. They still read like `&str`; use `.to_string()` for an owned `String`.
- **CI** now also builds and tests on Windows.

## [1.14.0] - 2026-11-27

### Added
- **AI Year in Review (`tu wrapped`):** Added `tu wrapped` (`wrap`, `year`, `recap`, `rewind`) featuring a 7-slide animated 24-bit TUI deck (`Cover`, `The Rhythm`, `The Arsenal`, `The Cache Engine`, `Scale & Planet`, `Hall of Fame`, `Share & Export`), privacy-first redaction of project and session names by default (`--include-projects` opts in), and `--prompt` to print an anonymized storytelling/roast prompt.
- **Pop-culture personas & benchmark tiers:** Added usage tier calibration grounded in coding-agent averages (`Est. Top 0.1%` .. `Precision Builder Tier`), pop-culture word-scale anchors (`Harry Potter`, `LOTR`, `Dune`, `The Hobbit`, `Bee Movie`), pop-culture archetypes/chronotypes/badges, and tightened prompt-cache badge/persona thresholds to reflect typical coding-agent hit rates (~91–96.6%).
- **Interactive Three.js + GSAP showcase & `--theme`:** Added `--theme <cyber|carbon|matrix|solar>` for standalone HTML (`--html`) and PNG (`--png`) exports, complete with a fixed Three.js WebGL background core, an interactive 3D voxel contribution cityscape (`#city-3d`), GSAP scroll choreography, holographic card tilt, and a live 60fps `.webm` highlight-loop recorder alongside high-craft 1200×1500 neon/forged-carbon PNG posters.

### Changed
- **Shared 24-bit TUI theme revamp:** Extracted `src/tui_theme.rs` with obsidian surface/border tokens, geometric hero block glyphs, upper half-block 53×7 heatmaps, eighth-block meters, 24h sparklines, and pill keybars, upgrading both `tu tui` (`src/dashboard_tui.rs`) and the bare-`tu` command menu (`src/output.rs`) while accelerating dashboard filtering with `LocalDayCache`.

## [1.13.0] - 2026-11-27

### Added
- **Pi & Muse Code providers:** Added local session log parsing for Pi (`~/.pi/agent/sessions`, `PI_CODING_AGENT_SESSION_DIR`, `PI_CODING_AGENT_DIR`) and Muse Code (`~/.local/share/muse`, `MUSE_HOME`, macOS Application Support), with `--no-pi`, `--no-muse`, `--pi-sessions-dir`, `--muse-sessions-dir`, and provider-first shortcuts (`tu pi`, `tu muse`).
- **Live LiteLLM pricing catalog & rich rate semantics:** Merged LiteLLM's model pricing catalog (24h cache TTL) alongside OpenRouter, adding support for 1-hour prompt cache writes (`ephemeral_1h_input_tokens`), context-window tier cliffs (`>200K` / `>272K`), fast/ultrafast speed tiers, and provider-reported cost overrides.
- **Provider session docs & credits:** Added sanitized session format documentation under `docs/providers/` and upstream credits in `README.md` (including T3 Code, LiteLLM, and OpenRouter).

### Performance
- **Compact binary parse & pricing caches:** Added compact binary parse caching (`TU05` in SQLite `files_v5`) with per-file timestamp bounds + date-window pushdown, plus compact binary pricing caches (`TUP1`, auto-upgrading legacy JSON caches on first read).
- **Concurrent loading & bulk SQLite scan:** Overlapped pricing load, file discovery, and SQLite metadata preload via Tokio/Rayon; replaced N SQLite point lookups with a single filtered sequential scan when loading `>512` cached files; added zero-clone owned event hydration, a 1-slot per-file rate lookup cache, O(1) eviction skips when all cached files remain present, and parallel unstable timestamp sorting.
- **DST-safe `LocalDayCache` & subcommand speedups:** Added a verified single-day bounds cache eliminating repeated `localtime_r`/IANA lookups in hot loops; pushed period bounds into `carbon`, `scale`, and `statusline`; eliminated `doctor`'s duplicate filesystem walk and pricing reload; and switched `rank`, `breakdown`, `session`, `blocks`, and `carbon` to unsorted loads and borrowed-key aggregations.

### Fixed
- **Provider accuracy & deduplication:** Added Claude Code `message.id` + `requestId` max-merge deduplication across streaming chunks and resumed/forked transcripts, 1-hour cache-write billing, and synthetic-model exclusion; added Codex `token_usage_record` request ledgers, fork deduplication, and `service_tier` pricing; fixed Grok Build multi-call `modelCalls` context-tier division and `costUsdTicks` overrides; and normalized Antigravity model variant aliases.
- **Carbon & range edge cases:** Stopped double-counting `reasoning_output_tokens` (already included in `output_tokens`), computed exact per-channel history deltas instead of heuristic splits, handled empty period/date intersections safely, and used NaN-safe sort ordering.

## [1.12.1] - 2026-11-18

### Added
- **Usage trends** compare two consecutive completed periods in daily, weekly, and monthly reports. The comparison covers token counts, estimated cost, cost per million tokens, cache hit rate and reuse, estimated cache savings, and provider and model changes. Use `--jq '.insights.trend'` for the period metrics and detailed breakdowns.

### Performance
- Calendar reports format dates once per period and collect detailed attribution only for reported outliers. Terminal reports reuse the table built during layout selection.
- Warm-cache runs skip idle parser workers and open Codex logs only when cached metadata needs a fallback. Uncached runs skip cache bookkeeping.
- Carbon history reconciliation reuses monthly totals, and builds omit Iced's unused canvas feature.

### Fixed
- Cache hit rate now measures the share of prompt tokens served from cache. Weekly history follows the selected week start, and project-scoped daily reports use project log data.
- The Apple Silicon release build uses a supported GitHub-hosted runner.

## [1.11.8] - 2026-08-29

### Added
- **Relative Date Filters:** Added full support for natural relative date syntax across `--since` and `--until` (`30d`, `7d`, `1w`, `2w`, `1m`, `3m`, `1y`, `today`, `yesterday`, `this-month`, `last-month`, `this-week`, `last-week`, `"last 30 days"`, `"past 2 weeks"`).
- **Interactive Command Picker Polish:** Fixed description column alignment (`{name:<17}`) preventing command names like `statusline init` from running into their descriptions, and added `completions` directly to the interactive selector.

### Refactored & Streamlined
- **Unified Date Parsing:** Deduplicated custom date parsers across `src/share.rs`, `src/heartbeat.rs`, `src/activity.rs`, and `src/pipeline/commands.rs` into the centralized pipeline parser.

## [1.11.7] - 2026-08-28

### Added
- **Subcommand Aliases:** Added comprehensive aliases across all subcommands:
  - `monthly`: `months`, `month`, `m`
  - `weekly`: `weeks`, `week`, `w`
  - `daily`: `days`, `day`, `d`
  - `today`: `now`, `t`
  - `blocks`: `block`, `b`
  - `session`: `sessions`, `sess`, `s`
  - `activity`: `act`, `coding`
  - `carbon`: `co2`, `energy`, `footprint`
  - `live`: `watch`
  - `top`: `htop`, `ps`
  - `gui`: `ui`, `app`
  - `statusline`: `sl`
  - `img`: `image`, `share`, `card`, `png`
  - `heartbeat`: `hb`
  - `doctor`: `doc`, `check`, `health`
  - `parity`: `diff`, `compare`
  - `antigravity`: `ag`
  - `deepseek`: `ds`
  - `openrouter`: `or`
  - `grok`: `xai`
  - `kimi`: `moonshot`
  - `anthropic-api`: `anthropic`, `claude-api`
  - `completions`: `completion`
- **Relative Date Filters:** Added full support for natural relative date syntax across `--since` and `--until` (e.g., `30d`, `7d`, `1w`, `1m`, `3m`, `1y`, `today`, `yesterday`, `this-month`, `last-month`, `this-week`, `last-week`, `"last 30 days"`, `"past 2 weeks"`).
- **Flexible Date Formats:** Expanded `--since` and `--until` date parsing to support `%Y-%m-%d`, `%Y%m%d`, `%Y/%m/%d`, `%d/%m/%Y` (e.g. `28/07/2026`), `%m/%d/%Y`, and `%d-%m-%Y`. Unified and streamlined date filtering across all subcommands (`daily`, `weekly`, `monthly`, `activity`, `carbon`, `img`, and `heartbeat`).
- **Multi-Year In-Repo Testing Engine:** Added synthetic multi-year (2024–2026) fixture generation (`tests/common/mod.rs`), multi-year aggregation and leap-year tests (`tests/multi_year_simulation.rs`), multi-provider data synthesis test (`tests/provider_data_synthesis.rs`), CLI interaction tests (`tests/cli_user_interactions.rs`), and adversarial edge-case test suites (`tests/edge_cases_and_adversarial.rs`).

### Fixed
- **Grok Subagent Deduplication & Tick Scaling:** Fixed Grok Build subagent sessions in `~/.grok/sessions/` being double-counted alongside coordinator turns by checking `summary.json` (`session_kind != "subagent"`), and corrected the `costUsdTicks` conversion divisor from `1e9` to `1e10` (1 USD = 10,000,000,000 ticks).
- **History DB & Override Date Filtering:** Fixed `merge_history_db` and `apply_monthly_overrides` to strictly filter SQLite `history.db` records and monthly overrides against the active `--since` and `--until` date bounds, preventing historical records from leaking into filtered reports.

## [1.11.6] - 2026-08-27

### Performance & Engine
- **Zero-Allocation Pricing Alias Lookups:** Converted `model_pricing_alias` to return `Cow<'a, str>`, eliminating heap allocations on unaliased models in the innermost cost estimation loop.
- **64-Shard Threadpool Deduplication:** Sharded `ClaudeGlobalDedupe` into 64 lock buckets using `u64` hashes, eliminating global mutex contention across concurrent Rayon worker threads.
- **SQLite History Engine Tuning:** Enabled memory-mapped I/O (`mmap_size = 64MB`) and `PRAGMA synchronous = NORMAL` for `history.db` writes.
- **MSRV Compatibility Fix:** Replaced `floor_char_boundary` with MSRV 1.87-compatible `is_char_boundary` loop.

## [1.11.5] - 2026-08-27

### Added
- **Canonical `tu codex status` Subcommand:** Wired up `tu codex status` to the zero-history official Codex limits probe, matching `tu antigravity status` and supporting downstream status bars like Yazelix Nova Bar.
- **PR #2 Merged (`--official-limits-only`):** Added `tu blocks --official-limits-only --json` fast bypass path, reducing memory usage by 95.1% (14.8 MiB vs 304 MiB) and execution time to ~0.60s without touching disk parse caches or pricing databases.
- **Built-in Offline Model Pricing:** Added default rates for `claude-3-7-sonnet`, `claude-3-5-sonnet`, `claude-3-5-haiku`, `gemini-3.1-pro`, `gemini-3.6-flash`, `gemini-2.5-flash`, and others.
- **Zero-Allocation Model Normalization:** Fast zero-copy `Cow<str>` model key normalization eliminating 150k+ runtime heap allocations during cache hydration.

### Fixed
- **Reasoning Token Double-Counting:** Fixed token accumulator so generated reasoning/thinking tokens (which are a subset of output tokens) are not double-counted in `total_tokens()` or un-split output pricing.
- **UTF-8 Char Boundary Safety:** Hardened string truncation and line prefix scanning against slicing mid-byte on multi-byte UTF-8 Unicode characters.
- **OpenCode SQLite LEFT JOIN:** Switched message query to `LEFT JOIN` on sessions and projects with `Option<String>` unwraps, preventing silent data drops when project worktree is null.
- **Claude Deduplication:** Fixed deduplication to operate on `message_id` even if `request_id` is missing in transcripts.
- **SQLite Cache PRAGMAs:** Configured memory-mapped I/O (`mmap_size`), in-memory temp tables, and direct byte slice deserialization in `load_incremental_cache_inner`.

## [1.11.4] - 2026-08-27

### Added
- **Environmental Telemetry & Carbon Footprint Report (`tu carbon`):** Calculates IT + datacenter electrical energy (kWh), grid operational carbon emissions (kg CO₂e), cooling water draw (Liters), and eco-efficiency ratings across LLM token workloads.
- **Physics Engine & Data Provenance Framework:** Implemented EcoLogits/ML.ENERGY GPU physics formulas separating prefill matrix multiplication from autoregressive output decoding and KV prompt cache reuse. Includes transparency disclosures (`tu carbon about`).
- **Dynamic Multi-Tier "Wow Factor" Equivalences:** Dynamic human-scale comparisons that automatically scale depending on workload volume (Smartphone charges, Kettle boiling, EV driving, US Home Powering days, Transatlantic economy flights NYC ✈️ London, Datacenter cooling bathtubs, and Tree-years of forest CO₂ absorption).
- **Carbon Period Subcommands & All-Time Reporting:** `tu carbon today`, `tu carbon daily`, `tu carbon weekly`, `tu carbon monthly`, and `tu carbon all` (or `tu carbon all-time`).
- **Regional Grid Intensity Selection (`--region`):** Support for `us-east` (Virginia), `us-west` (Oregon hydro), `us-avg`, `eu-west` (France nuclear), `nordic` (Iceland/Norway hydro), `google-cfe` (24/7 CFE matched), and `global` grid regions.
- **Interactive TUI Menu Integration:** Added `carbon` directly to the interactive Ratatui command menu (`tu` bare launcher) and support for `--tui` interactive sticky header scrolling.
- **Grok 4.6 Pricing Rate:** Added official pricing prefix and `-build` alias normalization for `grok-4.6-build` and `grok-4.5-build`.
- **Ecosystem Roadmap & Governance Matrix:** Added comprehensive provider status, Cursor CLI priority roadmap, and community PR contribution policy.

### Fixed
- **Grok Build Session Discovery & Parsing:** Switched Grok source discovery from transient debug logs (`~/.grok/logs/unified.jsonl`) to persistent session directories (`~/.grok/sessions/*/*/updates.jsonl`), accurately capturing full multi-month history, exact model attributions, cached read tokens, and official `costUsdTicks`.
- **Grok Project Decoding:** Added URL decoding for Grok's working directory folder names (e.g. `%2FUsers%2Ffelix%2FProjects` -> `Projects`).

## [1.11.3] - 2026-08-09

### Added
- **Historical Baseline Overrides:** Support for `~/.config/tokenusage/history_overrides.json` to restore historical monthly metrics and model breakdowns if raw session log transcripts are purged from disk.
- **SQLite History Auto-Persistence (`history.db`):** Automatically upserts daily and monthly aggregated token counts and costs into SQLite at `~/.config/tokenusage/history.db` using `rusqlite`, permanently preserving historical usage metrics across future disk cleanups.

## [1.11.2] - 2026-08-04

### Added
- **Google Antigravity First-Class Provider:** `SourceKind::Gemini`'s display name changed to "Antigravity", and its real token/cost accounting is now parsed from Antigravity's own local SQLite conversation databases (`~/.gemini/antigravity-cli/conversations/*.db`, protobuf-encoded `gen_metadata` blobs) alongside existing transcript logs.
- **Provider-First Antigravity Subcommands:** Added `tu antigravity` / `tu agy` provider-first subcommands (`tu antigravity monthly`, `tu agy daily`, etc.) and `--only antigravity` / `--only agy`.
- **`tu antigravity status` Quota Probe:** Direct access to the live plan-tier and session/weekly quota-% probe with `--warn-threshold <PCT>` alerts.
- **Gemini Model Pricing Aliasing:** Pricing for Gemini 2.5/3/3.1/3.6 Flash and Pro model variants with automatic reasoning-effort suffix stripping (`-low`/`-medium`/`-high`/`-xhigh`/`-none`).
- **Shell Auto-Completions:** `tu completions <shell>` subcommands for `bash`, `zsh`, `fish`, `powershell`, and `elvish` via `clap_complete`.
- **Native Windows Antigravity Support:** Cross-platform Windows process and port detection using PowerShell `Get-CimInstance Win32_Process` and `netstat -ano` listening port discovery.
- **Grok OAuth Proxy Token Fallback:** Auto-reads Grok CLI OAuth proxy tokens from `~/.grok/auth.json` with token auto-refresh when `XAI_API_KEY` is not set.
- **Standalone Binary Installers:** Pre-compiled cross-platform shell (`tokenusage-installer.sh`) and PowerShell (`tokenusage-installer.ps1`) installer scripts hosted directly on GitHub Releases.

### Fixed
- **`tu live` Tab Naming:** Renamed "Gemini" tab to "Antigravity" and separate live-quota tab to "Antigravity Quota".

## [1.11.1] - 2026-07-18

### Fixed
- `Cargo.toml`'s `repository` field still pointed at upstream
  (`hanbu97/tokenusage`), which cargo-dist bakes into every generated
  install script/Homebrew formula at release time — v1.11.0's install
  instructions 404'd because they pointed at upstream's releases,
  which don't have this fork's binaries. Now points at
  `FelixIsaac/tokenusage`. v1.11.0 release/tag were deleted;
  this supersedes it.

## [1.11.0] - 2026-07-18

### Added
- New log-based source: **Grok Build** (`SourceKind::Grok`), reading real
  per-turn token counts from `~/.grok/logs/unified.jsonl`
  (`--grok-log-dir` to override). Verified pricing for `grok-4.5`
  ($2/$0.5/$6 per M input/cached/output tokens, doubling above 200K).
  Grok's log has no per-turn model field, so events are labelled with
  a fixed fallback model rather than a per-event value; `tu parity`
  explicitly rejects Grok since no ccusage-family equivalent exists.
- cargo-dist release pipeline: prebuilt binaries for macOS (arm64/x64),
  Windows x64, and Linux x64/arm64, published to GitHub Releases and a
  Homebrew tap (`FelixIsaac/homebrew-tokenusage`).

## [1.10.1] - 2026-06-12

### Changed
- Bare-`tu` menu now has a dedicated **`statusline init`** entry (setup) separate
  from `statusline` (which just prints the rendered line) — picking it from the
  menu no longer dumps a raw status line. The menu dispatcher handles multi-token
  commands.

### Added
- Hidden `--settings-path <FILE>` on `tu statusline init` (testing seam) so the
  write/backup/merge path has real unit tests — on Windows `dirs::home_dir()`
  ignores `HOME`/`USERPROFILE`, so env redirection can't sandbox it.

## [1.10.0] - 2026-06-12

### Added
- **`tu statusline init`** — one command to wire tu into Claude Code's status
  line instead of hand-editing `~/.claude/settings.json`:
  - Safe by default: backs up the file, merges only the `statusLine` key
    (every other setting preserved), shows the change and asks to confirm.
  - **Never clobbers another tool's line.** If `statusLine` already belongs to
    ccstatusline / a custom script, it stops and points you at `--ccstatusline`
    (or `--yes` to force-replace).
  - `--print` — pure preview, writes nothing (predictable for AI agents to read
    and apply).
  - `--ccstatusline` — emits a copy-paste **prompt** to hand your AI assistant
    that integrates tu as a data source into your existing ccstatusline / custom
    line (using `--json`/`--field`), with the caching guidance baked in.
  - `--yes` skips the prompt (agent/non-interactive use); `--flags` overrides the
    baked-in `--cache --refresh-interval 30`.
  - A malformed `settings.json` is a hard stop — tu refuses to overwrite a file
    it couldn't parse.

## [1.9.1] - 2026-06-12

### Fixed
- `tu antigravity` on Windows now fails with a clear message (detection uses
  ps/lsof, macOS/Linux only) instead of a cryptic `/bin/ps` "path not found"
  error, and the interactive menu hides the `antigravity` entry on Windows.
  A real Windows port needs the `agy`-process + flagless-port discovery (see
  usage-tray-windows).

## [1.9.0] - 2026-06-12

### Added
- **Modular `tu statusline` output** for status-bar integrations (e.g. ccstatusline):
  - `--json` emits all values structured (model, session/today/block cost,
    block-remaining, burn rate/status, context %).
  - `--field <name>` emits a single formatted value (e.g. `today-cost` -> `$22.18`;
    names: model, session-cost, today-cost, block-cost, block-left, burn-hourly,
    burn-per-min, burn-status, ctx-pct, ctx-level).
  - `--format "<template>"` substitutes `{field}` placeholders into a custom line.
  - All three render from one shared per-session fields cache, so N widgets trigger
    at most one parse per `--refresh-interval`. The default full-line output is
    unchanged. See docs/statusline.md.

## [1.8.3] - 2026-06-12

### Changed
- The interactive menu's **Balances** section now lists only providers whose API
  key is actually configured (`DEEPSEEK_API_KEY`, `OPENROUTER_API_KEY`,
  `XAI_API_KEY`, `MOONSHOT_API_KEY`, `ANTHROPIC_API_KEY`/`ANTHROPIC_ADMIN_KEY` —
  each provider's documented convention), instead of always showing all six.
  Antigravity (a local probe, no key) is always shown.

## [1.8.2] - 2026-06-11

### Fixed
- Bare `tu` now actually opens the interactive menu. `normalize_cli_args` injects
  `daily` for a bare invocation, so the menu's `cli.command.is_none()` check was
  always false; gate on raw args (`env::args().nth(1).is_none()`) instead.

## [1.8.1] - 2026-06-11

### Fixed
- Interactive menu (bare `tu`) now opens in Git Bash / MINGW64. It was gated on
  `stdin().is_terminal()`, which returns false under MSYS pipe ptys even when the
  TUI works; now gated on `stdout().is_terminal()` only, matching `tu top`/`live`
  (crossterm reads key input via the console API, not std stdin).

## [1.8.0] - 2026-06-11

### Added
- **Interactive command menu.** Running bare `tu` on an interactive terminal now
  opens a category-grouped picker (arrow keys to move, type to filter, Enter to
  run, Esc to quit) instead of dumping all 22 commands. Power users are
  unaffected: `tu today`, `tu monthly`, etc. still run directly, and `tu` with
  any args (e.g. `tu --json`) or in a pipe/non-TTY keeps the daily-report
  default so scripts don't break.

## [1.7.0] - 2026-06-11

### Added
- `--brief`: a one-line headline (range · tokens · cost · top model) instead of
  the full table, for quick muscle-memory checks. Works across `today`, `daily`,
  `weekly`, `monthly`, `blocks`, `session`.

### Fixed
- The `unknown-pricing` stat (`--debug` / `doctor --pricing-debug`) is now
  recomputed against the *current* pricing table when serving cache hits
  (pre-filter, matching the parser) instead of replaying the cached count, so it
  no longer lags after a model becomes known/unknown.

## [1.6.2] - 2026-06-11

### Fixed
- Re-price-on-hydrate now mirrors the parser exactly for **unknown models**:
  an unknown model re-prices to $0 (matching the parser's `None => 0.0`) instead
  of keeping the stale cached cost, so cached and freshly-parsed events can't
  drift. Pinned by a test.

## [1.6.1] - 2026-06-11

### Fixed
- **Parse cache thrash.** The cache was nearly useless: entry count oscillated
  (e.g. 19k→1.9k) and warm runs hit periodic full-reparse storms. Two causes:
  (1) the cache-invalidation key embedded the entire pricing table, so every 6h
  OpenRouter refresh (or online/offline flip) wiped the cache — fixed by making
  the key pricing-independent and **re-pricing cached events at hydration** from
  their stored token counts (costs stay correct without tying cache validity to
  volatile pricing); (2) the eviction pass was global, so a scoped run (e.g.
  `tu codex daily`, or `doctor`'s opencode-only probe) evicted every other
  source's entries — fixed by **scoping eviction to roots actually scanned**.
  Result: cache stabilizes at ~all files, `doctor` no longer wipes it, warm
  `tu today` is a consistent ~1s. One-time rebuild on first run after upgrade.
- `doctor` cache entry-count now reads WAL-resident rows correctly.

## [1.6.0] - 2026-06-11

Performance and UX release. The headline is a SQLite-backed parse cache that
replaces the monolithic JSON cache (rewritten wholesale on every run), plus a
parallelized file scan and a categorized help menu.

### Added
- **Cost-centric insights**: `cache saved ~$X` (counterfactual net savings from
  prompt caching vs. paying full input price for cached reads, using canonical
  per-model rates, suppressed below 60% priced-token coverage), cache reuse-ratio
  warning on churn (<1×), and cost-concentration callout when a source's cost
  share outruns its token share by ≥15pp. All surfaced conditionally to keep the
  `Insights:` line signal-dense.
- **`tu doctor` cache health**: parse-cache path, size, and entry count, plus a
  `warnings:` section that flags only real problems (oversized cache, stale
  pricing cache, a source that discovered files but retained zero events).
- Every subcommand now has a one-line description; `--help` groups commands by
  category (Reporting / Live / Integration / Diagnostics / Balances).

### Changed
- **Parse cache is now SQLite** (`parse-cache-v3.db`) instead of
  `parse-cache-v2.json`. Saves are incremental — only changed rows are upserted
  and evicted rows deleted — so the per-run write cost drops from ~60 MB to a few
  KB while actively coding. WAL mode lets a `statusline` run alongside an
  interactive run without blocking. Existing users are migrated automatically:
  the first run imports `parse-cache-v2.json` into SQLite, then deletes it.
- The per-file fingerprint + cache-hydration scan over all discovered files is
  now parallelized with rayon (warm `tu today` ~2.5 s → ~1.65 s on a 19.6k-file
  install).
- Tables size columns to content instead of stretching to fill the terminal, and
  pick the richest layout that actually fits — cache columns now appear at ≥130
  cols instead of >160.

### Fixed
- `tu gui` no longer panics when the window is **closed**: iced now runs on the
  main thread outside the tokio runtime, so iced's internal runtime is no longer
  dropped inside an outer async context (upstream issue #2).

### Notes
- Deliberately did not add directory-mtime subtree skipping to discovery: a
  directory's mtime does not change when an existing append-only `.jsonl` grows,
  so it would silently miss new tokens. Per-file stat is required for correctness.

### Earlier (pre-1.6.0, previously unreleased)

#### Added
- Report insights pipeline for daily/weekly/monthly outputs, including cache/output share, efficiency metrics, peak periods, streaks, spikes, anomalies, and provider mix.
- GUI report caching for faster switching between `daily`, `weekly`, and `monthly` views.
- GUI insights summary cards for top source, top model, peak period, and anomaly.
- `today` supports explicit `--since` / `--until` ranges.

#### Changed
- CLI `Insights:` summary now includes spike/anomaly attribution with top source/model.
- Spike/anomaly attribution now includes top project/session per period when event context is available.
- TOTAL-row model summary now reports provider-aware model counts.

#### Fixed
- OpenCode ingestion improved for DB + legacy merge behavior and session id stability.
- `tu gui` startup panic on Windows async runtime teardown.
