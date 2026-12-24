import { useEffect, useMemo, useRef, useState } from "react";
import { AnimatePresence, motion } from "motion/react";
import { HeroCanvas } from "./components/HeroCanvas";
import {
  AlertIcon,
  CheckIcon,
  CloseIcon,
  CopyIcon,
  DownloadIcon,
  MenuIcon,
  MoonIcon,
  SunIcon,
} from "./components/Icons";

type Theme = "dark" | "light";
type BarStyle = "percent" | "ring" | "bar" | "dots" | "pace" | "reset";
type Scope = "active" | "dual" | "pool";
const spring = { type: "spring" as const, stiffness: 450, damping: 36, mass: 0.8 };

const BAR_STYLES: { id: BarStyle; label: string }[] = [
  { id: "percent", label: "Percent" },
  { id: "ring", label: "Ring" },
  { id: "bar", label: "Bar" },
  { id: "dots", label: "Dots" },
  { id: "pace", label: "% + Pace" },
  { id: "reset", label: "% + Reset" },
];

const SCOPES: { id: Scope; label: string }[] = [
  { id: "active", label: "Active Tab" },
  { id: "dual", label: "5h + 7d" },
  { id: "pool", label: "5h + 7d + Pool" },
];

const SAMPLE_WINDOWS = [
  { id: "5h", label: "5h", pct: 74, pace: "+12%", reset: "1h 40m" },
  { id: "7d", label: "7d", pct: 61, pace: "-4%", reset: "3d 08h" },
  { id: "pool", label: "Pool", pct: 48, pace: "on pace", reset: "14d" },
];

interface Provider { name: string; category: "IDE" | "Coding Agent" | "Cloud API"; mode: string; source: string; }

const PROVIDERS: Provider[] = [
  { name: "Antigravity", category: "IDE", mode: "Live Sync + Local", source: "agy usage --json | ~/.gemini/antigravity/brain" },
  { name: "Claude Code", category: "Coding Agent", mode: "Live Sync + Local", source: "Anthropic OAuth usage API | ~/.claude/projects" },
  { name: "Codex", category: "Coding Agent", mode: "Local Logs", source: "~/.codex/sessions" },
  { name: "Gemini CLI", category: "Coding Agent", mode: "Local Logs", source: "~/.gemini/tmp" },
  { name: "Cursor", category: "IDE", mode: "Built-In Profile", source: "Toggleable & pinnable in Settings" },
  { name: "Copilot", category: "IDE", mode: "Built-In Profile", source: "Toggleable & pinnable in Settings" },
  { name: "OpenCode", category: "Coding Agent", mode: "Built-In Profile", source: "Toggleable & pinnable in Settings" },
  { name: "Devin", category: "Coding Agent", mode: "Built-In Profile", source: "Toggleable & pinnable in Settings" },
  { name: "Grok Bot", category: "Coding Agent", mode: "Built-In Profile", source: "Toggleable & pinnable in Settings" },
  { name: "Qwen", category: "Coding Agent", mode: "Built-In Profile", source: "Toggleable & pinnable in Settings" },
  { name: "Command Code", category: "Coding Agent", mode: "Built-In Profile", source: "Toggleable & pinnable in Settings" },
  { name: "Charm Hyper", category: "Coding Agent", mode: "Built-In Profile", source: "Toggleable & pinnable in Settings" },
  { name: "Muse Code", category: "Coding Agent", mode: "Built-In Profile", source: "Toggleable & pinnable in Settings" },
  { name: "Grok", category: "Cloud API", mode: "Built-In Profile", source: "Toggleable & pinnable in Settings" },
  { name: "OpenRouter", category: "Cloud API", mode: "Built-In Profile", source: "Toggleable & pinnable in Settings" },
  { name: "Z.ai", category: "Cloud API", mode: "Built-In Profile", source: "Toggleable & pinnable in Settings" },
  { name: "Kimi", category: "Cloud API", mode: "Built-In Profile", source: "Toggleable & pinnable in Settings" },
  { name: "DeepSeek", category: "Cloud API", mode: "Built-In Profile", source: "Toggleable & pinnable in Settings" },
  { name: "Synthetic", category: "Cloud API", mode: "Built-In Profile", source: "Toggleable & pinnable in Settings" },
  { name: "Fireworks", category: "Cloud API", mode: "Built-In Profile", source: "Toggleable & pinnable in Settings" },
  { name: "TypeSafe AI", category: "Cloud API", mode: "Built-In Profile", source: "Toggleable & pinnable in Settings" },
  { name: "Mistral", category: "Cloud API", mode: "Built-In Profile", source: "Toggleable & pinnable in Settings" },
  { name: "Venice", category: "Cloud API", mode: "Built-In Profile", source: "Toggleable & pinnable in Settings" },
  { name: "Nous Research", category: "Cloud API", mode: "Built-In Profile", source: "Toggleable & pinnable in Settings" },
  { name: "Anthropic API", category: "Cloud API", mode: "Built-In Profile", source: "Toggleable & pinnable in Settings" },
  { name: "OpenAI API", category: "Cloud API", mode: "Built-In Profile", source: "Toggleable & pinnable in Settings" },
];

const CATEGORIES = ["All", "IDE", "Coding Agent", "Cloud API"] as const;

const DOWNLOADS = [
  { name: "Quota-Watch-for-AI-v1.0.1-win-x64-Setup.exe", meta: "4.0 MB | Per-user installer (no admin required)", url: "https://github.com/eugmars825/quota-watch-for-ai/releases/download/v1.0.1/Quota-Watch-for-AI-v1.0.1-win-x64-Setup.exe" },
  { name: "Quota-Watch-for-AI-v1.0.1-win-x64-portable.zip", meta: "2.6 MB | Extract anywhere and run", url: "https://github.com/eugmars825/quota-watch-for-ai/releases/download/v1.0.1/Quota-Watch-for-AI-v1.0.1-win-x64-portable.zip" },
  { name: "Quota.Watch.for.AI.exe", meta: "5.7 MB | Single-file standalone executable", url: "https://github.com/eugmars825/quota-watch-for-ai/releases/download/v1.0.1/Quota.Watch.for.AI.exe" },
  { name: "SHA256SUMS.txt", meta: "SHA-256 verification checksums for v1.0.1", url: "https://github.com/eugmars825/quota-watch-for-ai/releases/download/v1.0.1/SHA256SUMS.txt" },
];

const BUILD_CMD = `cargo build --release
Copy-Item .\\target\\release\\quota_watch.exe ".\\Quota Watch for AI.exe"`;

export function App() {
  const [theme, setTheme] = useState<Theme>(() =>
    typeof document !== "undefined" && document.documentElement.getAttribute("data-theme") === "light" ? "light" : "dark"
  );
  const [mobileOpen, setMobileOpen] = useState(false);
  const [barStyle, setBarStyle] = useState<BarStyle>("percent");
  const [scope, setScope] = useState<Scope>("dual");
  const [cat, setCat] = useState<(typeof CATEGORIES)[number]>("All");
  const [query, setQuery] = useState("");
  const [copied, setCopied] = useState(false);
  const menuRef = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", theme);
    try { localStorage.setItem("quotawatch-site-theme", theme); } catch {}
  }, [theme]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape" && mobileOpen) { setMobileOpen(false); menuRef.current?.focus(); }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [mobileOpen]);

  const visibleWindows = scope === "active" ? SAMPLE_WINDOWS.slice(0, 1) : scope === "dual" ? SAMPLE_WINDOWS.slice(0, 2) : SAMPLE_WINDOWS;

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return PROVIDERS.filter((p) => {
      if (cat !== "All" && p.category !== cat) return false;
      if (!q) return true;
      return p.name.toLowerCase().includes(q) || p.mode.toLowerCase().includes(q) || p.source.toLowerCase().includes(q);
    });
  }, [cat, query]);

  const copyBuild = async () => {
    try { await navigator.clipboard.writeText(BUILD_CMD); } catch {}
    setCopied(true);
    window.setTimeout(() => setCopied(false), 1800);
  };

  return (
    <>
      <a className="skip-link" href="#main-content">Skip to main content</a>
      <header className="site-header">
        <div className="f2-container header-inner">
          <a href="#top" className="brand-link">
            <img src="./media/quota_watch_logo.png" alt="Quota Watch for AI logo" width="32" height="32" className="brand-logo" />
            <span>Quota Watch for AI</span>
          </a>
          <nav className="desktop-nav" aria-label="Primary navigation">
            <a className="nav-link" href="#simulator">Taskbar Bar</a>
            <a className="nav-link" href="#providers">Providers (26)</a>
            <a className="nav-link" href="#downloads">Downloads</a>
          </nav>
          <div className="header-actions">
            <button type="button" className="ctrl-btn" data-theme-toggle aria-label={`Switch to ${theme === "dark" ? "light" : "dark"} mode`} onClick={() => setTheme((t) => (t === "dark" ? "light" : "dark"))}>
              {theme === "dark" ? <SunIcon size={18} /> : <MoonIcon size={18} />}
              <span className="theme-label">{theme === "dark" ? "Light" : "Dark"}</span>
            </button>
            <button ref={menuRef} type="button" className="ctrl-btn mobile-menu-btn" data-mobile-menu aria-label="Toggle navigation menu" aria-expanded={mobileOpen} onClick={() => setMobileOpen((o) => !o)}>
              {mobileOpen ? <CloseIcon size={20} /> : <MenuIcon size={20} />}
            </button>
          </div>
        </div>
        <AnimatePresence>
          {mobileOpen && (
            <motion.nav className="mobile-drawer" aria-label="Mobile navigation" initial={{ opacity: 0, y: -6 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, y: -6 }}>
              <a href="#simulator" onClick={() => setMobileOpen(false)}>Taskbar Bar</a>
              <a href="#providers" onClick={() => setMobileOpen(false)}>Providers (26)</a>
              <a href="#downloads" onClick={() => setMobileOpen(false)}>Downloads</a>
            </motion.nav>
          )}
        </AnimatePresence>
      </header>

      <div className="notice-bar" role="note">
        <div className="f2-container notice-inner">
          <AlertIcon size={18} />
          <span>
            <strong>Known Issue (v1.0.1):</strong> Displayed quota percentages and usage figures may still contain inaccurate or erroneous data in this release. Treat readouts as approximate while sync and estimation accuracy are being resolved.
          </span>
        </div>
      </div>

      <main id="main-content">
        <section id="top" className="hero-section">
          <div className="f2-container f2-grid-12">
            <div className="hero-copy-col">
              <h1 className="hero-title">Native Rust AI quota monitor for Windows 11</h1>
              <p className="hero-lede">
                Built with eframe/egui, Quota Watch tracks 26 built-in AI provider profiles, syncs Antigravity and Claude Code usage on a 60-second timer, scans local logs 100% offline, and anchors a compact pill bar above the Windows 11 taskbar.
              </p>
              <div className="hero-cta">
                <a className="btn-primary" href="https://github.com/eugmars825/quota-watch-for-ai/releases/tag/v1.0.1">
                  <DownloadIcon size={18} />
                  <span>Download v1.0.1 (Win x64)</span>
                </a>
                <a className="btn-secondary" href="https://github.com/eugmars825/quota-watch-for-ai">View Source</a>
              </div>
              <div className="hero-facts tabular-nums">
                <span>Rust 2021 / egui</span>
                <span>26 built-in providers</span>
                <span>MITNC-1.0</span>
              </div>
            </div>
            <div className="hero-stage-col">
              <HeroCanvas theme={theme} activeScope={scope} />
            </div>
          </div>
        </section>

        <section id="simulator" className="band band-alt">
          <div className="f2-container">
            <div className="section-head">
              <h2 className="section-title">Windows 11 Taskbar Bar Simulator</h2>
              <p className="section-desc">
                Switch between all 6 Taskbar Bar styles and 3 window scopes to see how the native overlay condenses active limits. Switching scopes also updates the 3D dial rings above.
              </p>
            </div>
            <div className="sim-card">
              <div className="sim-controls">
                <div>
                  <span className="group-lbl">BAR STYLE</span>
                  <div className="tab-track" role="tablist" aria-label="Taskbar bar styles">
                    {BAR_STYLES.map((s) => {
                      const sel = s.id === barStyle;
                      return (
                        <button key={s.id} type="button" role="tab" aria-selected={sel} className="tab-btn" onClick={() => setBarStyle(s.id)}>
                          {sel && <motion.span layoutId="qw-style-pill" className="tab-pill" transition={spring} />}
                          <span className="tab-label">{s.label}</span>
                        </button>
                      );
                    })}
                  </div>
                </div>
                <div>
                  <span className="group-lbl">WINDOW SCOPE</span>
                  <div className="tab-track" role="tablist" aria-label="Taskbar window scope">
                    {SCOPES.map((s) => {
                      const sel = s.id === scope;
                      return (
                        <button key={s.id} type="button" role="tab" aria-selected={sel} className="tab-btn" onClick={() => setScope(s.id)}>
                          {sel && <motion.span layoutId="qw-scope-pill" className="tab-pill" transition={spring} />}
                          <span className="tab-label">{s.label}</span>
                        </button>
                      );
                    })}
                  </div>
                </div>
              </div>

              <div className="taskbar-mock" aria-live="polite">
                <div className="pill-strip">
                  {visibleWindows.map((win) => (
                    <span key={win.id} className="pill-segment tabular-nums">
                      <span className="pill-scope-name">{win.label}</span>
                      {barStyle === "percent" && <strong>{win.pct}%</strong>}
                      {barStyle === "ring" && (
                        <>
                          <svg width="20" height="20" viewBox="0 0 24 24" aria-hidden="true">
                            <circle cx="12" cy="12" r="9" fill="none" stroke="var(--border-subtle)" strokeWidth="3" />
                            <circle cx="12" cy="12" r="9" fill="none" stroke="var(--action-primary)" strokeWidth="3" strokeDasharray={`${(win.pct / 100) * 56.5} 56.5`} transform="rotate(-90 12 12)" />
                          </svg>
                          <strong>{win.pct}%</strong>
                        </>
                      )}
                      {barStyle === "bar" && (
                        <>
                          <span className="mini-bar-track"><span className="mini-bar-fill" style={{ display: "block", width: `${win.pct}%` }} /></span>
                          <strong>{win.pct}%</strong>
                        </>
                      )}
                      {barStyle === "dots" && (
                        <span className="dots-row" aria-label={`${win.pct} percent`}>
                          {Array.from({ length: 8 }).map((_, i) => (
                            <span key={i} className={`dot-sq ${i < Math.round((win.pct / 100) * 8) ? "filled" : ""}`} />
                          ))}
                        </span>
                      )}
                      {barStyle === "pace" && <><strong>{win.pct}%</strong><span>{win.pace}</span></>}
                      {barStyle === "reset" && <><strong>{win.pct}%</strong><span>{win.reset}</span></>}
                    </span>
                  ))}
                </div>
                <p className="sample-note">Sample preview values for layout illustration only (not live user quota).</p>
              </div>
            </div>
          </div>
        </section>

        <section id="providers" className="band">
          <div className="f2-container">
            <div className="section-head">
              <h2 className="section-title">26 Built-In AI Provider Profiles</h2>
              <p className="section-desc">
                Search, filter, enable/disable, and pin profiles inside Settings. Local log scanning works completely offline; live sync runs only for Antigravity and Claude Code credentials already on disk.
              </p>
            </div>
            <div className="filter-bar">
              <div className="tab-track" role="tablist" aria-label="Provider category filter">
                {CATEGORIES.map((c) => {
                  const sel = c === cat;
                  return (
                    <button key={c} type="button" role="tab" aria-selected={sel} className="tab-btn" onClick={() => setCat(c)}>
                      {sel && <motion.span layoutId="qw-cat-pill" className="tab-pill" transition={spring} />}
                      <span className="tab-label">{c}</span>
                    </button>
                  );
                })}
              </div>
              <label htmlFor="provider-search" className="group-lbl" style={{ margin: 0 }}>
                <span style={{ position: "absolute", left: "-9999px" }}>Filter providers</span>
                <input
                  id="provider-search"
                  type="search"
                  className="search-input"
                  placeholder="Filter 26 providers..."
                  value={query}
                  onChange={(e) => setQuery(e.target.value)}
                />
              </label>
            </div>

            <div className="provider-table-wrap">
              {filtered.length === 0 ? (
                <div className="empty-box" data-empty-state>
                  <p>No providers match "{query}" in {cat}.</p>
                  <button type="button" className="ctrl-btn" onClick={() => { setQuery(""); setCat("All"); }}>Reset filters</button>
                </div>
              ) : (
                <table className="provider-table">
                  <thead>
                    <tr><th scope="col">Provider</th><th scope="col">Category</th><th scope="col">Integration Mode</th><th scope="col">Source / Path</th></tr>
                  </thead>
                  <tbody>
                    {filtered.map((p) => (
                      <tr key={p.name}>
                        <td><strong>{p.name}</strong></td>
                        <td>{p.category}</td>
                        <td>{p.mode}</td>
                        <td className="mono-cell">{p.source}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}
            </div>
          </div>
        </section>

        <section id="downloads" className="band band-alt">
          <div className="f2-container">
            <div className="section-head">
              <h2 className="section-title">Download v1.0.1 & Build From Source</h2>
              <p className="section-desc">Windows x64 binaries with embedded icon resources and zero external runtime requirements.</p>
            </div>
            <div className="f2-grid-12">
              <div className="dl-col">
                {DOWNLOADS.map((d) => (
                  <div key={d.name} className="dl-row">
                    <div>
                      <div className="dl-name">{d.name}</div>
                      <div className="dl-meta tabular-nums">{d.meta}</div>
                    </div>
                    <a className="btn-secondary" href={d.url}><DownloadIcon size={16} /><span>Download</span></a>
                  </div>
                ))}
              </div>
              <div className="src-col">
                <div className="code-panel">
                  <div className="code-head">
                    <span>Rust Build (Windows MSVC)</span>
                    <button type="button" className="ctrl-btn" data-copy-btn onClick={copyBuild}>
                      {copied ? <CheckIcon size={16} /> : <CopyIcon size={16} />}
                      <span>{copied ? "Copied" : "Copy"}</span>
                    </button>
                  </div>
                  <pre className="code-body"><code>{BUILD_CMD}</code></pre>
                </div>
                <div className="code-panel">
                  <div className="code-head"><span>Shortcuts & CLI</span></div>
                  <pre className="code-body"><code>{`Ctrl+Q   Quit app & close taskbar bar
Esc      Close Settings panel
--screenshot <file.png>  Headless PNG capture`}</code></pre>
                </div>
              </div>
            </div>
          </div>
        </section>
      </main>

      <footer className="site-footer">
        <div className="f2-container footer-inner">
          <div>
            <strong>Quota Watch for AI</strong> is licensed under{" "}
            <a className="inline-link" href="https://github.com/eugmars825/quota-watch-for-ai/blob/main/LICENSE">MITNC-1.0</a>{" "}
            (source-available, excluding Anthropic, PBC). Local log scanning runs offline.
          </div>
          <div className="footer-links">
            <a className="inline-link" href="https://eugmars825.github.io/">All Projects</a>
            <a className="inline-link" href="https://github.com/eugmars825/quota-watch-for-ai">GitHub Repo</a>
            <a className="inline-link" href="https://eugmars825.github.io/robots.txt">robots.txt</a>
          </div>
        </div>
      </footer>
    </>
  );
}
