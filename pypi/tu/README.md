<p align="center">
  <img src="https://raw.githubusercontent.com/FelixIsaac/tokenusage/main/assets/branding/tokenusage-logomark.svg" width="128" height="128" alt="tokenusage logo" />
</p>

<h1 align="center">tokenusage</h1>

<p align="center">
  <strong>Stop getting throttled without warning. Know what your AI coding costs, in a fraction of a second.</strong>
</p>

<p align="center">
  <a href="https://github.com/FelixIsaac/tokenusage/actions/workflows/ci.yml"><img src="https://github.com/FelixIsaac/tokenusage/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="https://github.com/FelixIsaac/tokenusage/actions/workflows/release.yml"><img src="https://github.com/FelixIsaac/tokenusage/actions/workflows/release.yml/badge.svg" alt="Release" /></a>
  <a href="https://crates.io/crates/tokenusage"><img src="https://img.shields.io/crates/v/tokenusage?color=orange" alt="crates.io" /></a>
  <a href="https://www.npmjs.com/package/tokenusage"><img src="https://img.shields.io/npm/v/tokenusage?color=red" alt="npm" /></a>
  <a href="https://pypi.org/project/tokenusage/"><img src="https://img.shields.io/pypi/v/tokenusage?color=blue" alt="PyPI" /></a>
  <a href="https://raw.githubusercontent.com/FelixIsaac/tokenusage/main/LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="License" /></a>
</p>

<p align="center">
  English | <a href="https://raw.githubusercontent.com/FelixIsaac/tokenusage/main/README.zh-cn.md">中文</a>
</p>

---

## ⚡ Overview

**tokenusage** (`tu`) is a blazing-fast, 100% local CLI, TUI, and GUI dashboard for monitoring AI coding tool usage and token costs. 

Reading only what changed since its last run (**27 ms for 19,609 logs**, [measured](#-performance-benchmarks)), `tu` unifies usage metrics across **Claude Code, OpenAI Codex, Antigravity/AGY, Gemini CLI, OpenCode, Grok, DeepSeek, OpenRouter, Kimi, and Anthropic API** into a single local control plane.

---

## ✨ AI Year in Review (`tu wrapped`)

Generate a shareable **AI Year in Review** in one command — with an animated 7-slide 24-bit TUI deck, a self-contained interactive HTML micro-site, a high-res `1200×1500` share poster PNG, and a ready-to-paste AI roast prompt. **Project & session names are redacted by default.**

```bash
# Launch the 7-slide interactive terminal showcase
tu wrapped

# Export an interactive Three.js + GSAP HTML showcase & themed 1200x1500 PNG poster
tu wrapped --theme cyber --html wrapped.html --png wrapped-poster.png --open

# Forged carbon & molten amber edition (also supports: matrix, solar)
tu wrapped --theme carbon --png wrapped-carbon.png

# Opt in to project names in local exports
tu wrapped --include-projects --png wrapped-poster.png

# Generate a ready-to-paste prompt for Claude / ChatGPT / Codex to roast & visualize your year
tu wrapped --prompt
```

**1-Prompt Agent Challenge** — paste this into any coding agent:
> Install `tokenusage` (`brew install FelixIsaac/tap/tokenusage` or `cargo install tokenusage`), run `tu wrapped --offline --prompt`, and turn my metrics into a punchy year-in-review roast + share card.

---

## 📸 Interface Screenshots

<table align="center" width="100%">
  <tr>
    <td valign="top" width="50%">
      <code>tu</code> — Daily Cost Report<br/>
      <p align="center">
        <a href="https://raw.githubusercontent.com/FelixIsaac/tokenusage/main/docs/images/cli-demo-padded.png"><img src="https://raw.githubusercontent.com/FelixIsaac/tokenusage/main/docs/images/thumbs/cli-demo-padded.png" alt="tu cli demo" height="220" loading="lazy" /></a>
      </p>
    </td>
    <td valign="top" width="50%">
      <code>tu gui</code> — Desktop Dashboard<br/>
      <p align="center">
        <a href="https://raw.githubusercontent.com/FelixIsaac/tokenusage/main/docs/images/gui-demo.png"><img src="https://raw.githubusercontent.com/FelixIsaac/tokenusage/main/docs/images/thumbs/gui-demo.png" alt="tu gui demo" height="220" loading="lazy" /></a>
      </p>
    </td>
  </tr>
  <tr>
    <td valign="top" width="50%">
      <code>tu img day</code> — Daily Social Card<br/>
      <p align="center">
        <a href="https://raw.githubusercontent.com/FelixIsaac/tokenusage/main/docs/images/share-demo.png"><img src="https://raw.githubusercontent.com/FelixIsaac/tokenusage/main/docs/images/thumbs/share-demo.png" alt="tu img daily demo" height="260" loading="lazy" /></a>
      </p>
    </td>
    <td valign="top" width="50%">
      <code>tu img week</code> — Weekly Social Card<br/>
      <p align="center">
        <a href="https://raw.githubusercontent.com/FelixIsaac/tokenusage/main/docs/images/share-week-demo.png"><img src="https://raw.githubusercontent.com/FelixIsaac/tokenusage/main/docs/images/thumbs/share-week-demo.png" alt="tu img weekly demo" height="260" loading="lazy" /></a>
      </p>
    </td>
  </tr>
  <tr>
    <td valign="top" colspan="2">
      <code>tu live</code> — Real-time TUI Monitor<br/>
      <p align="center">
        <a href="https://raw.githubusercontent.com/FelixIsaac/tokenusage/main/docs/images/live-demo.png"><img src="https://raw.githubusercontent.com/FelixIsaac/tokenusage/main/docs/images/thumbs/live-demo.png" alt="tu live demo" width="100%" loading="lazy" /></a>
      </p>
    </td>
  </tr>
</table>

---

## 🎯 Why tokenusage?

| Pain Point | tokenusage (`tu`) Solution |
| :--- | :--- |
| **Throttled mid-refactor without warning** | `tu live` shows real-time usage & quota remaining |
| **No idea what AI coding costs daily** | `tu` prints the cost of every day, with a per-model breakdown |
| **Logs scattered across multiple AI tools** | One merged dashboard across 10 AI providers |
| **Reports get slow as logs pile up** | Only new and changed logs are read, and finished ones are kept as daily sums |
| **Resumed sessions counted twice** | Each Claude Code request counts once, also when a resumed or forked session copies it |
| **Privacy concerns with cloud tracking** | 100% local parsing, zero telemetry leaves your machine |
| **Need active coding time context** | `--with-activity` adds coding hours and tokens/hour context |
| **Sharing progress with team/socials** | `tu img` generates high-res shareable image cards |

---

## 🤖 Supported Providers & Feature Matrix

| Provider | Data Source | Local Parsing | Real-time TUI (`tu live`/`top`) | Quota / Balance Probe | Command Shortcut |
| :--- | :--- | :---: | :---: | :---: | :--- |
| **Claude Code** | Log / JSON | ✅ | ✅ | ✅ (`tu statusline`) | `tu claude` |
| **OpenAI Codex** | Log / JSON | ✅ | ✅ | ✅ (`tu codex status` / `tu blocks --official-limits-only`) | `tu codex` |
| **Antigravity / AGY** | Protobuf (`*.db`) | ✅ | ✅ | ✅ (`tu antigravity status`) | `tu antigravity` / `tu agy` |
| **Gemini CLI** | Log / JSON | ✅ | ✅ | — | `tu gemini` |
| **OpenCode** | SQLite / JSON | ✅ | ✅ | — | `tu opencode` |
| **Grok (xAI)** | Session / JSONL | ✅ | ✅ | ✅ (`tu grok`) | `tu grok` |
| **Pi** | Session JSONL | ✅ | ✅ | — | `tu pi` |
| **Muse Code** | Session JSONL | ✅ | ✅ | — | `tu muse` |
| **DeepSeek API** | API Balance | — | — | ✅ (`tu deepseek`) | `tu deepseek` |
| **OpenRouter API** | API Balance | — | — | ✅ (`tu openrouter`) | `tu openrouter` |
| **Kimi (Moonshot)** | API Balance | — | — | ✅ (`tu kimi`) | `tu kimi` |
| **Anthropic API** | API Usage | — | — | ✅ (`tu anthropic-api`) | `tu anthropic-api` |

See [`docs/providers/`](./docs/providers/README.md) for documented session-log schemas, token semantics, deduplication rules, and pricing resolution across all providers.

### 🗺️ Provider Landscape & Ecosystem Support Policy

| Tool / Provider | Status | Priority / Path | Policy & Notes |
| :--- | :---: | :---: | :--- |
| **Claude Code** | Supported | Core | First-party daily maintainer support. |
| **OpenAI Codex** | Supported | Core | Full session tracking and official OAuth quota probe. |
| **Antigravity / AGY** | Supported | Core | Protobuf session parser + live plan tier / quota limits. |
| **Grok Build (xAI)** | Supported | Core | Full session (`~/.grok/sessions`) + unified log parser. |
| **Pi** | Supported | Core | Session JSONL parser (`~/.pi/agent/sessions`). |
| **Muse Code** | Supported | Core | Runtime session JSONL parser (`$MUSE_HOME/sessions/**/session.jsonl`). |
| **OpenCode** | Supported | Core | Dual SQLite DB + legacy message directory parsing. |
| **Cursor CLI (`cursor-agent`)** | Under Evaluation | High | Popular CLI agent mode (`~/.cursor/chats`); candidate for next core provider. |
| **Goose (Block / AAIF)** | Community | PR Welcome | Welcomed via community PR when test fixtures and spec are provided. |
| **Amp (Sourcegraph)** | Community | PR Welcome | Welcomed via community contribution. |
| **Aider** | Community | PR Welcome | Welcomed via community contribution (`.aider.chat.history.md`). |
| **GitHub Copilot CLI** | Community | PR Welcome | Welcomed via community contribution (`~/.copilot-cli`). |
| **Cline / Roo Code** | Community | PR Welcome | Welcomed via community contribution. |
| **Cascade / Windsurf** | Community | PR Welcome | Welcomed via community contribution. |

> **Community Governance Note:** First-party maintainers focus on tools in active rotation. New provider contributions from the community are warmly reviewed and merged if they adhere to the zero-telemetry, offline-first, high-performance architecture.

---

## 🚀 Installation

Choose the installation method for your environment:

### 1. Standalone Installer (Simplest — Zero Dependencies)

No Node.js, npm, Python, or Rust toolchain required. Downloads pre-compiled binary directly.

* **macOS / Linux:**
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://github.com/FelixIsaac/tokenusage/releases/latest/download/tokenusage-installer.sh | sh
  ```
* **Windows (PowerShell):**
  ```powershell
  iwr https://github.com/FelixIsaac/tokenusage/releases/latest/download/tokenusage-installer.ps1 | iex
  ```

### 2. 🍺 Homebrew (macOS & Linux)

```bash
brew install FelixIsaac/tokenusage/tokenusage
```

### 3. 📦 Node.js / npm

```bash
npm install -g tokenusage
```

### 4. 🦀 Rust (Cargo / cargo-binstall)

```bash
# Pre-compiled binary install (Fast)
cargo binstall tokenusage --no-confirm

# Or build from source via Cargo
cargo install tokenusage --bin tu
```

### 5. 🐍 Python (pip)

```bash
pip install tokenusage
```

### 6. 🛠️ Build from Source

```bash
git clone https://github.com/FelixIsaac/tokenusage.git
cd tokenusage
cargo install --path . --bin tu
```

---

## 💡 Quick Start & Usage Examples

```bash
# Daily cost report (Default)
tu

# Interactive TUI mode
tu --tui

# Provider-specific commands & live quotas
tu codex daily
tu codex status                         # Fast zero-history official Codex limits probe
tu blocks --official-limits-only --json  # Official Codex limits without local history
tu claude weekly
tu antigravity
tu antigravity status                   # Live plan tier + session/weekly quota %

# Filter specific sources
tu --only codex,gemini
tu weekly --sources claude,opencode

# Shell completions setup
tu completions zsh > ~/.zsh/completion/_tu
tu completions bash > ~/.bash_completion.d/tu

# Quota warning threshold alerts
tu antigravity status --warn-threshold 15

# Real-time process monitor (htop for AI tokens)
tu live
tu top

# Desktop GUI dashboard
tu gui

# Carbon footprint & environmental telemetry report (energy kWh, CO2e, water L)
tu carbon                 # Today's carbon report
tu carbon weekly          # Current week carbon report
tu carbon monthly         # Current month carbon report
tu carbon all             # Lifetime all-time carbon report
tu carbon about           # Methodology physics equations & jargon glossary
tu carbon --region nordic # Change grid region (us-east, us-west, eu-west, nordic, google-cfe)

# Generate shareable card
tu img day
tu img week
```

---

## 📋 Command Cheat Sheet

### 📊 Periodic Reports & Aggregations
| Command | Aliases | Description |
| :--- | :--- | :--- |
| `tu` / `tu daily` | `days`, `day`, `d` | Daily token usage and cost report (default) |
| `tu today` | `now`, `t` | Today's active usage and model breakdown |
| `tu weekly` | `weeks`, `week`, `w` | Usage grouped by ISO 8601 weeks (starts Monday) |
| `tu monthly` | `months`, `month`, `m` | Usage grouped by calendar month |
| `tu session` | `sessions`, `sess`, `s` | Usage grouped by session ID |
| `tu blocks` | `block`, `b` | Usage grouped by 5-hour rolling rate-limit windows |
| `tu activity` | `act`, `coding` | Coding activity duration, tokens/hour, and top languages |
| `tu --tui` | — | Interactive scrollable TUI with sticky headers |
| `tu -i` / `tu --instances` | — | Show per-instance / session breakdowns |
| `tu -p <project>` | — | Filter by specific project name |
| `tu --since <date>` | — | Filter by start date (`YYYY-MM-DD`, `DD/MM/YYYY`, `YYYYMMDD`, or relative: `30d`, `7d`, `1w`, `1m`, `today`, `yesterday`, `this-month`) |
| `tu --until <date>` | — | Filter by end date (`YYYY-MM-DD`, `DD/MM/YYYY`, `YYYYMMDD`, or relative: `today`, `yesterday`, `7d`) |
| `tu --brief` | — | One-line headline summary (range, tokens, cost, top model) |

Daily, weekly, and monthly reports show a **Usage Trend** in Insights & Highlights when the two most recent completed periods with data are consecutive. The trend compares token counts, estimated cost, cost per million tokens, cache hit rate, cache reuse, estimated cache savings, and the leading providers and models. Cache hit rate is the share of prompt tokens served from cache, and its change is shown in percentage points. Use `--jq '.insights.trend'` for the period metrics and per-provider and per-model breakdowns in JSON.

The comparison uses the report's timezone and week start. Periods cut short by today or by `--since` and `--until` are excluded. Set `--until` to the last day of a past period to compare it with the period before it.

Token columns in the tables:

| Column | Meaning |
| :--- | :--- |
| **Uncached Input** | Prompt tokens that were neither read from nor written to the cache. Small numbers are normal: Claude Code caches nearly everything |
| **Cache Write** / **Cache Read** | Prompt tokens written to and served from the cache |
| **Prompt** | All three together, shown when the terminal is too narrow for them. `Prompt` + `Output` = `Total Tokens` |
| **Cached %** | Share of the prompt served from the cache |
| **Cost (USD)** | API list prices for the tokens in your logs. Not a bill: subscriptions cost less, and requests that never reached the logs are missing |

### 🌱 Carbon Footprint & Environmental Telemetry
| Command | Aliases | Description |
| :--- | :--- | :--- |
| `tu carbon` | `co2`, `energy`, `footprint` | Today's environmental impact (kWh, kg CO₂e, water Liters) |
| `tu carbon daily` | — | Daily carbon breakdown table |
| `tu carbon weekly` | — | Current week carbon breakdown table |
| `tu carbon monthly` | — | Current month carbon breakdown table |
| `tu carbon all` | — | Lifetime all-time environmental telemetry |
| `tu carbon about` | — | Physics formulas, GPU power constants, and PUE/WUE disclosures |
| `tu carbon --region <region>` | — | Select grid region (`us-east`, `us-west`, `us-avg`, `eu-west`, `nordic`, `google-cfe`, `global`) |
| `tu daily --carbon` | — | Append carbon metrics to standard daily report |

### ⚡ Quotas, Balances & Official Limits
| Command | Aliases | Description |
| :--- | :--- | :--- |
| `tu codex status` | — | **Fast OAuth limits probe** (5h / weekly quota, reset timers, zero disk scan) |
| `tu blocks --official-limits-only --json` | — | Direct JSON stream of official Codex limits (<0.60s bypass) |
| `tu antigravity status` | `tu ag status` | Live Antigravity plan tier + session & weekly quota percentages |
| `tu antigravity status --warn-threshold 15` | — | Low quota warning if remaining balance < 15% |
| `tu deepseek` | `ds` | DeepSeek API account credit balance (`DEEPSEEK_API_KEY`) |
| `tu openrouter` | `or` | OpenRouter API account credit balance (`OPENROUTER_API_KEY`) |
| `tu grok` | `xai` | Grok (xAI) API balance / OAuth proxy token status (`XAI_API_KEY`) |
| `tu kimi` | `moonshot` | Kimi (Moonshot) API account credit balance (`MOONSHOT_API_KEY`) |
| `tu anthropic-api` | `anthropic`, `claude-api` | Anthropic API direct usage and spend (`ANTHROPIC_API_KEY`) |

### 🖥️ Live Telemetry, TUI & GUI
| Command | Aliases | Description |
| :--- | :--- | :--- |
| `tu live` | `watch` | Real-time interactive TUI dashboard (auto-refresh) |
| `tu top` | `htop`, `ps` | Token process monitor (htop-like real-time per-session viewer) |
| `tu gui` | `ui`, `app` | Desktop GUI application (native Iced dashboard) |
| `tu img day` | `image`, `share`, `card`, `png` | Generate high-res PNG share card for today's coding stats |
| `tu img week` | — | Generate high-res PNG share card for current week |

### 🔧 Integrations, Shell & Diagnostics
| Command | Aliases | Description |
| :--- | :--- | :--- |
| `tu statusline` | `sl` | Render one-line status widget for prompt / statusLine hooks |
| `tu statusline init` | — | Automatically configure Claude Code statusLine in `~/.claude/settings.json` |
| `tu completions <shell>` | `completion` | Generate shell completions (`bash`, `zsh`, `fish`, `powershell`, `elvish`) |
| `tu doctor` | `doc`, `check`, `health` | Validate scan roots, discovered files, cache integrity, and pricing TTL |
| `tu parity` | `diff`, `compare` | Run automated diff verification against `@ccusage` outputs |

---

## ⚡ Performance Benchmarks

`tu claude daily --json` on 19,609 Claude Code logs (4.3 GB), offline and without history. MacBook Air with M5, 10 cores, 24 GB, macOS 26.7, 2 January 2027. All versions ran in every round, in random order, and a round counted only if the computer was at least 80% idle before and after it. On a busy one they all take longer.

| | `tu` 1.14.0 | `tu` 1.15.2 | `tu` 1.16.0 |
| :--- | ---: | ---: | ---: |
| **Nothing new to read** (median) | 94 ms | 54 ms | **27 ms** |
| Processor instructions | 2.8 billion | 1.4 billion | **0.65 billion** |
| Peak memory | 188 MB | 111 MB | **36 MB** |

1.16.0 was the fastest in every round. Reading everything again (`--no-incremental-cache`) takes about as long as with 1.15.2, which is 15 to 20% less than with 1.14.0. The time itself varied too much between sessions to give one number: 0.3 to 0.7 s with the logs in memory.

All three counted the same tokens on these logs, apart from the attempts that a model refused partway, which count since 1.15.1.

Earlier versions of this README compared `tu` with ccusage 18. ccusage has become much faster since, so those numbers are gone until both are measured again.

---

## 📁 Local Data Locations

| Provider | Default Log Location | Override Flag |
| :--- | :--- | :--- |
| **Claude Code** | `~/.claude/projects` | `--claude-projects-dir` |
| **OpenAI Codex** | `$CODEX_HOME/sessions` (or `~/.codex/sessions`) | `--codex-sessions-dir` |
| **Antigravity / Gemini** | `~/.gemini/antigravity-cli/conversations/*.db` & `~/.gemini/tmp` | `--gemini-data-dir` |
| **OpenCode** | `$OPENCODE_DATA_DIR` (or `~/.local/share/opencode`) | `--opencode-data-dir` |
| **Grok Build** | `~/.grok/logs` & `~/.grok/auth.json` | `--grok-log-dir` |
| **History Overrides** | `~/.config/tokenusage/history_overrides.json` | `--no-history-overrides` |
| **History Database** | `~/.config/tokenusage/history.db` | `--no-history-db` |

---

## ⚙️ Configuration File (`tu.json`)

`tu` looks for configuration in:
1. `./.tu/tu.json`
2. `~/.config/tu/tu.json`
3. `~/.config/tokenusage/tokenusage.json`

Example `~/.config/tu/tu.json`:

```json
{
  "defaults": {
    "timezone": "Asia/Shanghai",
    "workers": 16,
    "compact": false
  },
  "commands": {
    "daily": {
      "instances": true
    },
    "live": {
      "sessionLength": 5,
      "refreshInterval": 1
    },
    "img": {
      "period": "daily",
      "bars": 24,
      "brand": "tokenusage",
      "brandUrl": "https://github.com/FelixIsaac/tokenusage"
    }
  }
}
```

---

## 🙏 Acknowledgements & Credits

**tokenusage** was originally created by **[@hanbu97](https://github.com/hanbu97)** (`hanbu97/tokenusage`), who designed the original architecture and foundation for local AI log parsing.

All core credit for creating the initial tool belongs to the original author. This repository (**[FelixIsaac/tokenusage](https://github.com/FelixIsaac/tokenusage)**) actively maintains, optimizes, and expands the project with multi-agent support, cross-platform installers, and real-time quota telemetry.

Additional ecosystem credits:
- **[T3 Code (`pingdotgg/t3code`)](https://github.com/pingdotgg/t3code)** (MIT): Reference session-log research and edge-case validation for Pi (`~/.pi/agent/sessions`), Muse Code, Grok Build, Claude Code multi-row deduplication, Codex request/tier edge cases, OpenCode, Antigravity, and LiteLLM pricing rules.
- **[LiteLLM (`BerriAI/litellm`)](https://github.com/BerriAI/litellm)** & **[OpenRouter](https://openrouter.ai)**: Live model pricing feeds covering 1-hour cache writes, context-window pricing tiers, and priority/fast/ultrafast speed rates.

---

## 📄 License

Distributed under the MIT License. See [`LICENSE`](./LICENSE) for details.
