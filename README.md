<p align="center">
  <img src="assets/quota_watch_logo.png" alt="Quota Watch for AI Logo" width="96" />
</p>

<h1 align="center">Quota Watch for AI</h1>

<p align="center">
  Lightweight native Rust (<code>eframe</code> / <code>egui</code>) desktop app supporting <strong>26 AI providers</strong> (IDEs, coding agents, and cloud APIs), live Antigravity &amp; Claude quota sync, local token analytics, and a docked Windows 11 taskbar status bar.
</p>

<p align="center">
  <a href="https://github.com/eugmars825/quota-watch-for-ai/releases/tag/v1.0.1">Download Windows Release (v1.0.1)</a>
</p>

---

## Screenshots

<p align="center">
  <img src="assets/screenshot-dashboard.png" alt="Quota Watch for AI Desktop Dashboard" width="880" />
  <br />
  <em>Main desktop view — 5h &amp; 7d Quota &amp; Pace Forecast, Week vs Usual curve, 7-day Daily Usage bars, top-tab Limit cards, and live Windows 11 Taskbar Bar preview (<code>5h + 7d</code>).</em>
</p>

<p align="center">
  <img src="assets/screenshot-providers.png" alt="Quota Watch for AI Supported Providers" width="320" />
  <br />
  <em>Settings &rarr; Providers — Search, toggle, and pin all 26 built-in AI providers (IDEs, coding agents, and cloud APIs) with 24-hour active-tool detection.</em>
</p>

---

## Download (`v1.0.1`)

> [!WARNING]
> **Known Issue (`v1.0.1`):** Displayed quota percentages and usage figures may still contain inaccurate or erroneous data in this release. Treat quota readouts as approximate while sync and estimation accuracy are being resolved.

| Package | Description | Download |
|---|---|---|
| **Windows Installer** *(Recommended)* | Per-user installer (no admin required) with Start Menu shortcut, optional Desktop shortcut, optional Windows startup launch, and clean uninstaller | [`Quota-Watch-for-AI-v1.0.1-win-x64-Setup.exe`](https://github.com/eugmars825/quota-watch-for-ai/releases/download/v1.0.1/Quota-Watch-for-AI-v1.0.1-win-x64-Setup.exe) |
| **Portable ZIP** | Extract anywhere and run `Quota Watch for AI.exe` directly | [`Quota-Watch-for-AI-v1.0.1-win-x64-portable.zip`](https://github.com/eugmars825/quota-watch-for-ai/releases/download/v1.0.1/Quota-Watch-for-AI-v1.0.1-win-x64-portable.zip) |
| **Standalone EXE** | Single-file executable (~6 MB), zero installation | [`Quota.Watch.for.AI.exe`](https://github.com/eugmars825/quota-watch-for-ai/releases/download/v1.0.1/Quota.Watch.for.AI.exe) |
| **Checksums** | SHA-256 verification file for all release artifacts | [`SHA256SUMS.txt`](https://github.com/eugmars825/quota-watch-for-ai/releases/download/v1.0.1/SHA256SUMS.txt) |

---

## Key Features

- **26 Built-In AI Providers**: Search, filter, enable/disable, and pin any of the 26 supported AI IDEs, coding agents, and cloud APIs in **Settings → Providers**, each with custom monochrome icons and brand colors, plus optional 24h active-tool auto-detection.
- **Live Server-Side Quota Sync**: Non-blocking parallel background sync with an independent 60-second wall-clock poller (continues syncing while hidden on the taskbar or after laptop sleep/wake), per-provider in-flight guards with 45-second stale-lock recovery, a 25-second `agy` subprocess timeout, and direct `%LOCALAPPDATA%\agy\bin\agy.exe` path detection for **Antigravity** (`agy usage --json`) and **Claude Code** (`https://api.anthropic.com/api/oauth/usage` using existing local `~/.claude/.credentials.json` over native WinHTTP).
- **Local Log Scanning & Token Analytics**: Scans local logs for **Antigravity** (`~/.gemini/antigravity/brain`, `~/.gemini/antigravity-cli/brain`), **Claude Code** (`~/.claude/projects`), **Codex** (`~/.codex/sessions`), and **Gemini CLI** (`~/.gemini/tmp`) to compute 5h / 24h / 7d / 30d / All-time token counts, cache hit rates, API-equivalent cost estimates, top models, and top sessions (with resume commands).
- **Native Windows 11 Taskbar Bar**: Borderless rounded pill overlay (`Quota Watch Bar`) anchored above `Shell_TrayWnd` with Win32 owner detachment, z-order watchdog, automatic hiding during fullscreen foreground apps, and click-to-toggle main window.
- **Customizable Taskbar Readouts & Dual Windows**: 6 **Taskbar Bar Style** options (`Percent`, `Ring`, `Bar`, `Dots`, `% + Pace`, `% + Reset`), 3 **Taskbar Windows** scopes (`Active Tab`, simultaneous `5h + 7d`, and `5h + 7d + Pool`) scoped strictly to the Windows 11 Taskbar Bar (while inside Limit cards always follow the active top tab: `5h`, `7d`, `30d`, `All`), and `% left` / `% used` display mode.
- **Pace Forecasting, Charts & Alerts**: Burn-rate projections with confidence bands, `Week vs Usual` / `5hr vs Usual` / `Pace` charts, `7d` / `30d` / `182d` daily usage trend and heatmap grid, weighted **Best now** headroom recommendation, and 70% / 90% threshold & weekly under-use alerts.
- **Adaptive WCAG AA Themes & Compact Mode**: `Transparent`, `Flashy Glass`, and `Color` styles, 6 theme swatches (`Obsidian`, `Warm Sand`, `Midnight`, `Light Frost`, `Emerald`, `Crimson`), adjustable opacity, compact flyout (`360×560`) or full desktop view (`980×720`), and custom embedded Windows `.ico` + runtime window icon.

---

## Supported Providers (26)

Quota Watch for AI ships with **26 built-in provider profiles** across IDEs, coding agents, and cloud APIs. In **Settings → Providers**, you can search all 26 providers, toggle them on/off, and pin favorites (or leave **Active in 24h only** enabled to focus on tools active in the past 24 hours).

### Live Quota Sync + Local Log Scanning

| Provider | Category | Live Quota Source | Local Log Path |
|---|---|---|---|
| **Antigravity** | IDE | `agy usage --json` | `~/.gemini/antigravity/brain`, `~/.gemini/antigravity-cli/brain` |
| **Claude Code** | Agent | Anthropic OAuth usage API (`~/.claude/.credentials.json`) | `~/.claude/projects` |

### Local Log Scanning

| Provider | Category | Local Log Path |
|---|---|---|
| **Codex** | Agent | `~/.codex/sessions` |
| **Gemini CLI** | Agent | `~/.gemini/tmp` |

### Additional Built-In Provider Profiles (22)

Searchable, toggleable, and pinnable in **Settings → Providers**:

- **IDEs (2)**: `Cursor`, `Copilot`
- **Coding Agents (7)**: `OpenCode`, `Devin`, `Grok Bot`, `Qwen`, `Command Code`, `Charm Hyper`, `Muse Code`
- **Cloud APIs (13)**: `Grok`, `OpenRouter`, `Z.ai`, `Kimi`, `DeepSeek`, `Synthetic`, `Fireworks`, `TypeSafe AI`, `Mistral`, `Venice`, `Nous Research`, `Anthropic API`, `OpenAI API`

---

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
- [Inno Setup 6](https://jrsoftware.org/isinfo.php) *(optional, for building the Windows installer)*

### Build Executable

```powershell
cargo build --release
Copy-Item .\target\release\quota_watch.exe ".\Quota Watch for AI.exe"
```

`build.rs` embeds `assets/quota_watch_logo.ico` directly into the Windows `.exe` resource table with zero external resource-compiler dependencies.

### Packaging a Release

Run the packaging script to generate the Windows installer, portable ZIP, and `SHA256SUMS.txt` inside `dist/`:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\package-release.ps1
```

Pass `-SkipBuild` if `Quota Watch for AI.exe` is already built and you only want to regenerate the packages.

## Project Structure

| Path | Description |
|---|---|
| `src/main.rs` | Application entry point, window icon loader, viewport setup, and `--screenshot` automation |
| `src/ui.rs` | Main desktop & compact flyout views, settings panels, and taskbar bar lifecycle |
| `src/charts.rs` | Custom `egui` painters for provider glyphs, rings, dual-window taskbar pills, and usage charts |
| `src/data.rs` | Local log parsers (Antigravity, Claude Code, Codex, Gemini CLI) and time-window aggregation |
| `src/live_sync.rs` | Parallel live quota sync for Claude (WinHTTP OAuth) and Antigravity (`agy usage --json`) |
| `src/models.rs` | Metadata for all 26 providers, quota windows, pace/projection math, alert rules, and settings schema |
| `src/taskbar.rs` | Native Win32 taskbar positioning, rounded region clipping, and z-order watchdog |
| `src/theme.rs` | WCAG AA palette resolver, theme styles, and swatch tokens |
| `build.rs` | Zero-dependency Windows `.res` icon embedder |
| `installer/quota-watch-for-ai.iss` | Inno Setup 6 Windows installer definition |
| `scripts/package-release.ps1` | Release packager for Portable ZIP, Windows `Setup.exe`, and `SHA256SUMS.txt` |
| `assets/` | App logo (`quota_watch_logo.png`, `quota_watch_logo.ico`) and README screenshots (`screenshot-dashboard.png`, `screenshot-providers.png`) |

## License

[![License: MITNC-1.0](https://img.shields.io/badge/License-MITNC--1.0-red.svg)](https://github.com/the-shop/mitnc/blob/main/LICENSE)

Licensed under the [MIT + NO CLAUDE License (MITNC-1.0)](LICENSE): MIT-style terms for everyone except Anthropic, PBC and its affiliates, crawlers, and training/evaluation pipelines. MITNC-1.0 is source-available, not OSI Open Source.

Third-party dependencies, data sources, and assets remain under their own terms; this license covers the original work in this repository.
