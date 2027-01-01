# tokenusage vs ccusage

**TL;DR:** tokenusage (`tu`) is a Rust-native alternative to ccusage that supports merged Codex + Claude + Antigravity tracking, remembers what it has read, and works entirely locally.

## Feature Comparison

| Feature | tokenusage (`tu`) | ccusage |
|---|:---:|:---:|
| Claude Code log parsing | Yes | Yes |
| Codex log parsing | Yes | Yes (via `@ccusage/codex`) |
| Antigravity support | Yes | No |
| Merged multi-source dashboard | Yes | No (separate commands) |
| CLI report | Yes | Yes |
| Live TUI monitor | Yes (`tu live`) | No |
| htop-style session viewer | Yes (`tu top`) | No |
| Desktop GUI | Yes (`tu gui`) | No |
| Shareable image cards | Yes (`tu img`) | No |
| JSON output | Yes (`--json`) | Yes |
| jq integration | Yes (`--jq`) | No |
| Incremental cache | Yes | Not checked in current versions |
| Offline mode | Yes (`--offline`) | No |
| Custom pricing file | Yes | No |
| Privacy (no log upload) | Yes | Yes |
| Language | Rust | See the ccusage repository |

## Speed

Earlier versions of this page said 214x and 138x. Those numbers compared `tu` 1.11.2 with ccusage 18.0.8, and ccusage has become much faster since. There is no fair comparison with a current version yet, so this page makes no claim. For `tu` on its own, see [the benchmarks in the README](../../README.md#-performance-benchmarks).

To compare them on your own logs:

```bash
hyperfine --warmup 3 'tu claude daily --json' 'ccusage daily --json'
```

## When to use which

**Choose tokenusage if you:**
- Use both Codex and Claude Code and want one unified view
- Have large log directories and need sub-second response
- Want a live TUI, GUI, or shareable image cards
- Prefer a single binary with no runtime dependencies

**Choose ccusage if you:**
- Only use Claude Code and prefer a Node.js ecosystem tool
- Are already integrated with ccusage in your workflow
- Need the specific ccusage output format for existing scripts
