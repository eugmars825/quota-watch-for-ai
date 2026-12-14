//! Non-blocking live quota sync for Claude (Anthropic OAuth usage API) and Antigravity (`agy usage --json`).
//! Uses independent in-flight guards and hard subprocess timeouts so a slow or dropped network
//! call can never freeze the UI or stall future background syncs.

use std::io::Read;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::{LimitKind, ProviderId, ProviderState};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveWindowReading {
    pub used_percent: f64,
    pub reset_at_unix: Option<i64>,
    pub window_duration_secs: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveProviderReading {
    pub five_hour: Option<LiveWindowReading>,
    pub seven_day: Option<LiveWindowReading>,
    pub fetched_at_unix: i64,
    pub source_label: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveQuotaStore {
    pub claude: Option<LiveProviderReading>,
    pub antigravity: Option<LiveProviderReading>,
}

static CLAUDE_IN_FLIGHT: AtomicBool = AtomicBool::new(false);
static AGY_IN_FLIGHT: AtomicBool = AtomicBool::new(false);
static CLAUDE_STARTED_UNIX: AtomicI64 = AtomicI64::new(0);
static AGY_STARTED_UNIX: AtomicI64 = AtomicI64::new(0);
static POLLER_STARTED: AtomicBool = AtomicBool::new(false);
static LAST_POLL_UNIX: AtomicI64 = AtomicI64::new(0);

fn cache_file_path() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)?;
    Some(base.join("QuotaWatch").join("live_quota_cache_v1.json"))
}

pub fn load_cached_live_quotas() -> LiveQuotaStore {
    let Some(path) = cache_file_path() else {
        return LiveQuotaStore::default();
    };
    let Ok(txt) = std::fs::read_to_string(path) else {
        return LiveQuotaStore::default();
    };
    serde_json::from_str(&txt).unwrap_or_default()
}

fn save_cached_live_quotas(store: &LiveQuotaStore) {
    if let Some(path) = cache_file_path() {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(store) {
            let _ = std::fs::write(path, json);
        }
    }
}

/// Spawns non-blocking background workers for Claude (~1s) and Antigravity (~8-12s) independently.
/// Includes automatic stale-lock recovery (45s) and hard subprocess timeouts (25s).
pub fn spawn_live_sync(
    shared_store: Arc<Mutex<LiveQuotaStore>>,
    dirty_flag: Arc<AtomicBool>,
    ctx_opt: Option<egui::Context>,
) {
    let now = Utc::now().timestamp();

    // Stale-lock safety reset in case an OS sleep interrupted a worker
    if CLAUDE_IN_FLIGHT.load(Ordering::Relaxed)
        && now.saturating_sub(CLAUDE_STARTED_UNIX.load(Ordering::Relaxed)) > 45
    {
        CLAUDE_IN_FLIGHT.store(false, Ordering::SeqCst);
    }
    if AGY_IN_FLIGHT.load(Ordering::Relaxed)
        && now.saturating_sub(AGY_STARTED_UNIX.load(Ordering::Relaxed)) > 45
    {
        AGY_IN_FLIGHT.store(false, Ordering::SeqCst);
    }

    if !CLAUDE_IN_FLIGHT.swap(true, Ordering::SeqCst) {
        CLAUDE_STARTED_UNIX.store(now, Ordering::Relaxed);
        let store_c = Arc::clone(&shared_store);
        let dirty_c = Arc::clone(&dirty_flag);
        let ctx_c = ctx_opt.clone();
        std::thread::spawn(move || {
            if let Some(reading) = fetch_claude_live_quota() {
                if let Ok(mut guard) = store_c.lock() {
                    guard.claude = Some(reading);
                    save_cached_live_quotas(&guard);
                }
                dirty_c.store(true, Ordering::SeqCst);
                if let Some(ctx) = ctx_c {
                    ctx.request_repaint();
                }
            }
            CLAUDE_IN_FLIGHT.store(false, Ordering::SeqCst);
        });
    }

    if !AGY_IN_FLIGHT.swap(true, Ordering::SeqCst) {
        AGY_STARTED_UNIX.store(now, Ordering::Relaxed);
        let store_a = Arc::clone(&shared_store);
        let dirty_a = Arc::clone(&dirty_flag);
        let ctx_a = ctx_opt;
        std::thread::spawn(move || {
            if let Some(reading) = fetch_antigravity_live_quota() {
                if let Ok(mut guard) = store_a.lock() {
                    guard.antigravity = Some(reading);
                    save_cached_live_quotas(&guard);
                }
                dirty_a.store(true, Ordering::SeqCst);
                if let Some(ctx) = ctx_a {
                    ctx.request_repaint();
                }
            }
            AGY_IN_FLIGHT.store(false, Ordering::SeqCst);
        });
    }
}

pub fn is_sync_in_flight() -> bool {
    CLAUDE_IN_FLIGHT.load(Ordering::Relaxed) || AGY_IN_FLIGHT.load(Ordering::Relaxed)
}

/// Starts an independent wall-clock background poller so live quotas keep syncing every 60s
/// even when the main window is closed/hidden on the taskbar or right after laptop sleep/wake.
pub fn ensure_background_poller(
    shared_store: Arc<Mutex<LiveQuotaStore>>,
    dirty_flag: Arc<AtomicBool>,
    ctx: egui::Context,
) {
    if POLLER_STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    LAST_POLL_UNIX.store(Utc::now().timestamp(), Ordering::Relaxed);
    let bar_vp_id = egui::ViewportId::from_hash_of("quota_watch_taskbar_bar");
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(10));
        let now = Utc::now().timestamp();
        let last = LAST_POLL_UNIX.load(Ordering::Relaxed);
        if now.saturating_sub(last) >= 60 {
            LAST_POLL_UNIX.store(now, Ordering::Relaxed);
            spawn_live_sync(
                Arc::clone(&shared_store),
                Arc::clone(&dirty_flag),
                Some(ctx.clone()),
            );
            ctx.request_repaint_of(egui::ViewportId::ROOT);
            ctx.request_repaint_of(bar_vp_id);
        }
    });
}

/// Applies live server readings (if fresh within 45 min) onto `ProviderState` windows,
/// keeping the reset countdowns ticking smoothly every second.
/// If a reading is stale or unavailable, marks the provider honestly as a local estimate.
pub fn apply_live_quotas_to_providers(providers: &mut [ProviderState], store: &LiveQuotaStore) {
    let now_unix = Utc::now().timestamp();
    let stale_limit = 45 * 60; // 45 minutes

    for p in providers.iter_mut() {
        let reading = match p.id {
            ProviderId::Claude => store.claude.as_ref(),
            ProviderId::Antigravity => store.antigravity.as_ref(),
            _ => None,
        };
        let Some(r) = reading else {
            if p.plan_label.starts_with("Live") {
                p.plan_label = "Local logs".to_string();
            }
            continue;
        };
        if now_unix.saturating_sub(r.fetched_at_unix) > stale_limit {
            if p.plan_label.starts_with("Live") {
                p.plan_label = "Syncing...".to_string();
            }
            continue;
        }

        if let Some(w5) = &r.five_hour {
            if let Some(win) = p.windows.iter_mut().find(|w| w.kind == LimitKind::Session) {
                win.used_percent = w5.used_percent.clamp(0.0, 100.0);
                win.window_seconds = w5.window_duration_secs;
                if let Some(reset_ts) = w5.reset_at_unix {
                    win.remaining_seconds = (reset_ts - now_unix).max(0);
                }
            }
        }
        if let Some(w7) = &r.seven_day {
            if let Some(win) = p.windows.iter_mut().find(|w| w.kind == LimitKind::Weekly) {
                win.used_percent = w7.used_percent.clamp(0.0, 100.0);
                win.window_seconds = w7.window_duration_secs;
                if let Some(reset_ts) = w7.reset_at_unix {
                    win.remaining_seconds = (reset_ts - now_unix).max(0);
                }
            }
        }

        p.plan_label = r.source_label.clone();
        if let Some(dt) = DateTime::from_timestamp(r.fetched_at_unix, 0) {
            p.last_updated = dt.with_timezone(&chrono::Local);
        }
    }
}

fn parse_iso_timestamp(s: &str) -> Option<i64> {
    if s.trim().is_empty() {
        return None;
    }
    DateTime::parse_from_rfc3339(s.trim())
        .ok()
        .map(|dt| dt.timestamp())
}

fn run_command_with_timeout(exe: &PathBuf, args: &[&str], timeout: Duration) -> Option<String> {
    let mut cmd = Command::new(exe);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd.spawn().ok()?;
    let mut stdout_pipe = child.stdout.take()?;

    // Read stdout on a helper thread so a full pipe buffer can never deadlock `try_wait`
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stdout_pipe.read_to_end(&mut buf);
        buf
    });

    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let bytes = reader.join().unwrap_or_default();
                if status.success() {
                    return String::from_utf8(bytes).ok();
                }
                return None;
            }
            Ok(None) => {
                if start.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = reader.join();
                    return None;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}

/// Fetches live Antigravity quota via the official `agy usage --json` CLI command.
pub fn fetch_antigravity_live_quota() -> Option<LiveProviderReading> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let l = PathBuf::from(local);
        candidates.push(l.join("agy").join("bin").join("agy.exe"));
        candidates.push(l.join("Antigravity").join("bin").join("agy.exe"));
    }
    if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
        let h = PathBuf::from(home);
        candidates.push(h.join(".gemini").join("antigravity-cli").join("bin").join("agy.exe"));
        candidates.push(h.join(".gemini").join("antigravity").join("bin").join("agy.exe"));
    }
    candidates.push(PathBuf::from("agy"));

    let mut output_str = None;
    for exe in candidates {
        // Skip explicit paths that don't exist on disk so we don't waste spawn attempts
        if exe.components().count() > 1 && !exe.exists() {
            continue;
        }
        if let Some(s) = run_command_with_timeout(&exe, &["usage", "--json"], Duration::from_secs(25))
        {
            if s.contains("remaining_fraction") || s.contains("\"groups\"") {
                output_str = Some(s);
                break;
            }
        }
    }

    let raw = output_str?;
    let json_start = raw.find('{')?;
    let val: Value = serde_json::from_str(&raw[json_start..]).ok()?;
    let groups = val
        .get("command")
        .and_then(|c| c.get("data"))
        .and_then(|d| d.get("groups"))
        .and_then(|g| g.as_array())?;

    let mut best_5h: Option<LiveWindowReading> = None;
    let mut best_7d: Option<LiveWindowReading> = None;

    for group in groups {
        let gname = group.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let is_gemini = gname.to_ascii_lowercase().contains("gemini");
        let Some(buckets) = group.get("buckets").and_then(|b| b.as_array()) else {
            continue;
        };
        for b in buckets {
            let window = b.get("window").and_then(|v| v.as_str()).unwrap_or("");
            let Some(rem_frac) = b.get("remaining_fraction").and_then(|v| v.as_f64()) else {
                continue;
            };
            let used_pct = ((1.0 - rem_frac) * 100.0).clamp(0.0, 100.0);
            let reset_ts = b
                .get("reset_time")
                .and_then(|v| v.as_str())
                .and_then(parse_iso_timestamp);

            if window == "5h" {
                let cand = LiveWindowReading {
                    used_percent: used_pct,
                    reset_at_unix: reset_ts,
                    window_duration_secs: 5 * 3600,
                };
                if best_5h.is_none()
                    || is_gemini
                    || cand.used_percent > best_5h.as_ref().map(|x| x.used_percent).unwrap_or(-1.0)
                {
                    best_5h = Some(cand);
                }
            } else if window == "weekly" {
                let cand = LiveWindowReading {
                    used_percent: used_pct,
                    reset_at_unix: reset_ts,
                    window_duration_secs: 7 * 86400,
                };
                if best_7d.is_none()
                    || is_gemini
                    || cand.used_percent > best_7d.as_ref().map(|x| x.used_percent).unwrap_or(-1.0)
                {
                    best_7d = Some(cand);
                }
            }
        }
    }

    if best_5h.is_none() && best_7d.is_none() {
        return None;
    }

    Some(LiveProviderReading {
        five_hour: best_5h,
        seven_day: best_7d,
        fetched_at_unix: Utc::now().timestamp(),
        source_label: "Live · Antigravity".to_string(),
    })
}

/// Fetches live Claude quota from `https://api.anthropic.com/api/oauth/usage` using
/// the user's existing local `%USERPROFILE%\.claude\.credentials.json` OAuth token.
pub fn fetch_claude_live_quota() -> Option<LiveProviderReading> {
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)?;
    let creds_path = home.join(".claude").join(".credentials.json");
    let creds_txt = std::fs::read_to_string(creds_path).ok()?;
    let creds_json: Value = serde_json::from_str(&creds_txt).ok()?;
    let access_token = creds_json
        .get("claudeAiOauth")
        .and_then(|o| o.get("accessToken"))
        .and_then(|v| v.as_str())?
        .trim()
        .to_string();
    if access_token.is_empty() {
        return None;
    }

    let body = https_get_json(
        "api.anthropic.com",
        "/api/oauth/usage",
        &[
            ("Authorization", &format!("Bearer {}", access_token)),
            ("anthropic-beta", "oauth-2025-04-20"),
            ("Accept", "application/json"),
        ],
    )?;

    let val: Value = serde_json::from_str(&body).ok()?;
    let five_hour = val.get("five_hour").and_then(|obj| {
        let util = obj
            .get("utilization")
            .and_then(|v| v.as_f64())
            .or_else(|| obj.get("utilization_precise").and_then(|v| v.as_f64()))?;
        let reset_ts = obj
            .get("resets_at")
            .and_then(|v| v.as_str())
            .and_then(parse_iso_timestamp);
        Some(LiveWindowReading {
            used_percent: util.clamp(0.0, 100.0),
            reset_at_unix: reset_ts,
            window_duration_secs: 5 * 3600,
        })
    });

    let seven_day = val.get("seven_day").and_then(|obj| {
        let util = obj
            .get("utilization")
            .and_then(|v| v.as_f64())
            .or_else(|| obj.get("utilization_precise").and_then(|v| v.as_f64()))?;
        let reset_ts = obj
            .get("resets_at")
            .and_then(|v| v.as_str())
            .and_then(parse_iso_timestamp);
        Some(LiveWindowReading {
            used_percent: util.clamp(0.0, 100.0),
            reset_at_unix: reset_ts,
            window_duration_secs: 7 * 86400,
        })
    });

    if five_hour.is_none() && seven_day.is_none() {
        return None;
    }

    Some(LiveProviderReading {
        five_hour,
        seven_day,
        fetched_at_unix: Utc::now().timestamp(),
        source_label: "Live · Claude Pro".to_string(),
    })
}

#[cfg(target_os = "windows")]
fn https_get_json(host: &str, path: &str, headers: &[(&str, &str)]) -> Option<String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    type HINTERNET = *mut core::ffi::c_void;
    type DWORD = u32;
    type BOOL = i32;

    const WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY: DWORD = 4;
    const WINHTTP_FLAG_SECURE: DWORD = 0x0080_0000;
    const WINHTTP_ADDREQ_FLAG_ADD: DWORD = 0x2000_0000;
    const WINHTTP_ADDREQ_FLAG_REPLACE: DWORD = 0x8000_0000;
    const WINHTTP_QUERY_STATUS_CODE: DWORD = 19;
    const WINHTTP_QUERY_FLAG_NUMBER: DWORD = 0x2000_0000;
    const INTERNET_DEFAULT_HTTPS_PORT: u16 = 443;

    #[link(name = "winhttp")]
    extern "system" {
        fn WinHttpOpen(
            agent: *const u16,
            access_type: DWORD,
            proxy: *const u16,
            proxy_bypass: *const u16,
            flags: DWORD,
        ) -> HINTERNET;
        fn WinHttpSetTimeouts(
            handle: HINTERNET,
            resolve: i32,
            connect: i32,
            send: i32,
            receive: i32,
        ) -> BOOL;
        fn WinHttpConnect(
            session: HINTERNET,
            server_name: *const u16,
            port: u16,
            reserved: DWORD,
        ) -> HINTERNET;
        fn WinHttpOpenRequest(
            connect: HINTERNET,
            verb: *const u16,
            object_name: *const u16,
            version: *const u16,
            referrer: *const u16,
            accept_types: *const *const u16,
            flags: DWORD,
        ) -> HINTERNET;
        fn WinHttpAddRequestHeaders(
            request: HINTERNET,
            headers: *const u16,
            headers_len: DWORD,
            modifiers: DWORD,
        ) -> BOOL;
        fn WinHttpSendRequest(
            request: HINTERNET,
            headers: *const u16,
            headers_len: DWORD,
            optional: *const core::ffi::c_void,
            optional_len: DWORD,
            total_len: DWORD,
            context: usize,
        ) -> BOOL;
        fn WinHttpReceiveResponse(request: HINTERNET, reserved: *mut core::ffi::c_void) -> BOOL;
        fn WinHttpQueryHeaders(
            request: HINTERNET,
            info_level: DWORD,
            name: *const u16,
            buffer: *mut core::ffi::c_void,
            buffer_len: *mut DWORD,
            index: *mut DWORD,
        ) -> BOOL;
        fn WinHttpQueryDataAvailable(request: HINTERNET, bytes_avail: *mut DWORD) -> BOOL;
        fn WinHttpReadData(
            request: HINTERNET,
            buffer: *mut u8,
            bytes_to_read: DWORD,
            bytes_read: *mut DWORD,
        ) -> BOOL;
        fn WinHttpCloseHandle(handle: HINTERNET) -> BOOL;
    }

    fn wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    unsafe {
        let agent = wide("QuotaWatch/1.0");
        let session = WinHttpOpen(
            agent.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            std::ptr::null(),
            std::ptr::null(),
            0,
        );
        if session.is_null() {
            return None;
        }
        WinHttpSetTimeouts(session, 5000, 6000, 6000, 10000);

        let host_w = wide(host);
        let connect = WinHttpConnect(session, host_w.as_ptr(), INTERNET_DEFAULT_HTTPS_PORT, 0);
        if connect.is_null() {
            WinHttpCloseHandle(session);
            return None;
        }

        let verb_w = wide("GET");
        let path_w = wide(path);
        let request = WinHttpOpenRequest(
            connect,
            verb_w.as_ptr(),
            path_w.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if request.is_null() {
            WinHttpCloseHandle(connect);
            WinHttpCloseHandle(session);
            return None;
        }

        let mut hdr_block = String::new();
        for (k, v) in headers {
            hdr_block.push_str(k);
            hdr_block.push_str(": ");
            hdr_block.push_str(v);
            hdr_block.push_str("\r\n");
        }
        if !hdr_block.is_empty() {
            let hdr_w = wide(&hdr_block);
            WinHttpAddRequestHeaders(
                request,
                hdr_w.as_ptr(),
                (hdr_w.len() - 1) as DWORD,
                WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE,
            );
        }

        let ok = WinHttpSendRequest(request, std::ptr::null(), 0, std::ptr::null(), 0, 0, 0) != 0
            && WinHttpReceiveResponse(request, std::ptr::null_mut()) != 0;

        let mut result = None;
        if ok {
            let mut status_code: DWORD = 0;
            let mut status_size: DWORD = std::mem::size_of::<DWORD>() as DWORD;
            let status_ok = WinHttpQueryHeaders(
                request,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                std::ptr::null(),
                &mut status_code as *mut DWORD as *mut core::ffi::c_void,
                &mut status_size,
                std::ptr::null_mut(),
            ) != 0;

            if status_ok && (200..300).contains(&status_code) {
                let mut out_bytes = Vec::new();
                loop {
                    let mut avail: DWORD = 0;
                    if WinHttpQueryDataAvailable(request, &mut avail) == 0 || avail == 0 {
                        break;
                    }
                    let mut chunk = vec![0u8; (avail as usize).min(65536)];
                    let mut read: DWORD = 0;
                    if WinHttpReadData(
                        request,
                        chunk.as_mut_ptr(),
                        chunk.len() as DWORD,
                        &mut read,
                    ) == 0
                        || read == 0
                    {
                        break;
                    }
                    out_bytes.extend_from_slice(&chunk[..read as usize]);
                    if out_bytes.len() > 262_144 {
                        break;
                    }
                }
                result = String::from_utf8(out_bytes).ok();
            }
        }

        WinHttpCloseHandle(request);
        WinHttpCloseHandle(connect);
        WinHttpCloseHandle(session);
        result
    }
}

#[cfg(not(target_os = "windows"))]
fn https_get_json(_host: &str, _path: &str, _headers: &[(&str, &str)]) -> Option<String> {
    None
}
