<p align="center">
  <img src="assets/quota_watch_logo.png" alt="Quota Watch for AI Logo" width="96" />
</p>

<h1 align="center">Quota Watch for AI</h1>

<p align="center">
  Lightweight native Rust (<code>eframe</code> / <code>egui</code>) desktop app for tracking AI coding tool quotas, live server-side usage, token burn rates, and a docked Windows 11 taskbar status bar.
</p>

<p align="center">
  <a href="https://github.com/eugmars825/quota-watch-for-ai/releases/tag/v1.0.0">Download Standalone Windows Release (v1.0.0)</a>
</p>

---

## Download

Grab the standalone **`Quota Watch for AI.exe`** (~6 MB, no installer or external runtime required) from the [**v1.0.0 GitHub Release**](https://github.com/eugmars825/quota-watch-for-ai/releases/tag/v1.0.0) and run it directly on Windows 11 / Windows 10.

## Key Features

- **Live Server-Side Quota Sync**: Non-blocking parallel background sync for **Antigravity** (via local `agy usage --json`) and **Claude** (via `https://api.anthropic.com/api/oauth/usage` using existing local `~/.claude/.credentials.json` over native WinHTTP), refreshing real 5-hour and 7-day utilization percentages and reset countdowns.
- **Local Log Scanning & Token Analytics**: Scans local logs for **Antigravity** (`~/.gemini/antigravity/brain`, `~/.gemini/antigravity-cli/brain`), **Claude Code** (`~/.claude/projects`), **Codex** (`~/.codex/sessions`), and **Gemini CLI** (`~/.gemini/tmp`) to compute 5h / 24h / 7d / 30d / All-time token counts, cache hit rates, API-equivalent cost estimates, top models, and top sessions (with resume commands), with automatic 24h active-tool detection across 26 built-in provider profiles.
- **Native Windows 11 Taskbar Bar**: Borderless rounded pill overlay (`Quota Watch Bar`) anchored above `Shell_TrayWnd` with Win32 owner detachment, z-order watchdog, automatic hiding during fullscreen foreground apps, and click-to-toggle main window.
- **Customizable Readouts & Dual Windows**: 6 status display styles (`Percent`, `Ring`, `Bar`, `Dots`, `% + Pace`, `% + Reset`), 3 window scopes (`Active Tab`, simultaneous `5h + 7d`, and `5h + 7d + Pool`), and `% left` / `% used` display mode.
- **Pace Forecasting, Charts & Alerts**: Burn-rate projections with confidence bands, `Week vs Usual` / `5hr vs Usual` / `Pace` charts, `7d` / `30d` / `182d` daily usage trend and heatmap grid, weighted **Best now** headroom recommendation, and 70% / 90% threshold & weekly under-use alerts.
- **Adaptive WCAG AA Themes & Compact Mode**: `Transparent`, `Flashy Glass`, and `Color` styles, 6 theme swatches (`Obsidian`, `Warm Sand`, `Midnight`, `Light Frost`, `Emerald`, `Crimson`), adjustable opacity, compact flyout (`360×560`) or full desktop view (`980×720`), and custom embedded Windows `.ico` + runtime window icon.

## Shortcuts & CLI Options

| Shortcut / Flag | Action |
|---|---|
| `Ctrl+Q` | Quit Quota Watch for AI and close the taskbar bar |
| `Esc` | Close Settings panel |
| `--screenshot <file.png>` | Render in background without stealing focus, save a PNG screenshot, and exit |

## Data & Privacy

- Local log scanning is **100% offline**.
- Live quota sync only calls Anthropic's OAuth usage endpoint (when `~/.claude/.credentials.json` exists) and invokes the local `agy` CLI (when installed).
- Settings and live quota cache are stored locally in `%LOCALAPPDATA%\QuotaWatch\` (`settings_v4.json` and `live_quota_cache_v1.json`).

## Building from Source

### Prerequisites

- [Rust toolchain](https://rustup.rs/) (edition 2021)
- Windows MSVC build tools (for the Win32 taskbar overlay and WinHTTP live sync)

### Build

```powershell
cargo build --release
Copy-Item .\target\release\quota_watch.exe ".\Quota Watch for AI.exe"
```

`build.rs` embeds `assets/quota_watch_logo.ico` directly into the Windows `.exe` resource table with zero external resource-compiler dependencies.

## Project Structure

| Path | Description |
|---|---|
| `src/main.rs` | Application entry point, window icon loader, viewport setup, and `--screenshot` automation |
| `src/ui.rs` | Main desktop & compact flyout views, settings panels, and taskbar bar lifecycle |
| `src/charts.rs` | Custom `egui` painters for provider glyphs, rings, dual-window taskbar pills, and usage charts |
| `src/data.rs` | Local log parsers (Antigravity, Claude Code, Codex, Gemini CLI) and time-window aggregation |
| `src/live_sync.rs` | Parallel live quota sync for Claude (WinHTTP OAuth) and Antigravity (`agy usage --json`) |
| `src/models.rs` | Provider metadata, quota windows, pace/projection math, alert rules, and settings schema |
| `src/taskbar.rs` | Native Win32 taskbar positioning, rounded region clipping, and z-order watchdog |
| `src/theme.rs` | WCAG AA palette resolver, theme styles, and swatch tokens |
| `build.rs` | Zero-dependency Windows `.res` icon embedder |
| `assets/` | App logo (`quota_watch_logo.png` and multi-resolution `quota_watch_logo.ico`) |
