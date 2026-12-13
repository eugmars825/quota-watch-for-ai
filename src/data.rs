use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use chrono::{DateTime, Datelike, Local, Timelike, Utc};

use crate::models::{
    format_rel_time, AppSettings, LimitKind, ModelUsageRow, ProviderId, ProviderState, QuotaWindow,
    SessionEntry, TokenUsageSummary, WeeklyComparisonData, ALL_PROVIDERS,
};

const ACTIVE_LIVE_SECS: i64 = 15 * 60; // 15 min -> "Active"
const ACTIVE_DAY_SECS: i64 = 24 * 3600; // 24h -> active in a day

#[derive(Debug, Clone)]
struct RawEvent {
    ts_unix: i64,
    model: String,
    input_tokens: u64,
    cache_read_tokens: u64,
    cache_write_tokens: u64,
    output_tokens: u64,
    session_id: String,
    project: String,
}

impl RawEvent {
    fn effective_tokens(&self) -> u64 {
        let cr = ((self.cache_read_tokens as f64) * 0.10).round() as u64;
        let cw = ((self.cache_write_tokens as f64) * 1.25).round() as u64;
        self.input_tokens
            .saturating_add(cr)
            .saturating_add(cw)
            .saturating_add(self.output_tokens)
    }

    fn total_tokens(&self) -> u64 {
        self.input_tokens
            .saturating_add(self.cache_read_tokens)
            .saturating_add(self.cache_write_tokens)
            .saturating_add(self.output_tokens)
    }

    /// Reference API-equivalent pricing rates (USD per 1M tokens).
    fn cost_usd(&self) -> f64 {
        let m = self.model.to_lowercase();
        let (in_p, cr_p, cw_p, out_p) = if m.contains("claude-opus-4-5") {
            (5.00, 0.50, 6.25, 25.00)
        } else if m.contains("opus") {
            (15.00, 1.50, 18.75, 75.00)
        } else if m.contains("sonnet") {
            (3.00, 0.30, 3.75, 15.00)
        } else if m.contains("haiku-4") {
            (1.00, 0.10, 1.25, 5.00)
        } else if m.contains("haiku") {
            (0.80, 0.08, 1.00, 4.00)
        } else if m.contains("hydrogen") {
            (2.50, 0.25, 0.0, 15.00)
        } else if m.contains("argon") || m.contains("flash") {
            (0.30, 0.03, 0.0, 2.50)
        } else if m.contains("neon") || m.contains("carbon") || m.contains("gemini") {
            (1.25, 0.125, 0.0, 10.00)
        } else if m.contains("gpt-5-mini") {
            (0.25, 0.025, 0.0, 2.00)
        } else if m.contains("o4-mini") {
            (1.10, 0.275, 0.0, 4.40)
        } else if m.contains("codex") || m.contains("gpt-5") {
            (1.25, 0.125, 0.0, 10.00)
        } else {
            (1.25, 0.125, 0.0, 10.00)
        };
        ((self.input_tokens as f64) * in_p
            + (self.cache_read_tokens as f64) * cr_p
            + (self.cache_write_tokens as f64) * cw_p
            + (self.output_tokens as f64) * out_p)
            / 1_000_000.0
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Default)]
pub struct LocalScanSummary {
    pub scanned: bool,
    pub active_day_count: usize,
    pub total_events: usize,
    pub status_text: String,
}

fn empty_weekly(now_local: DateTime<Local>) -> WeeklyComparisonData {
    let dow = now_local.weekday().num_days_from_monday() as usize;
    let hod = now_local.hour() as usize;
    let now_hour = (dow * 24 + hod).clamp(1, 168);
    WeeklyComparisonData {
        usual_curve: vec![0.0; 169],
        this_week_curve: vec![0.0; now_hour + 1],
        now_hour,
        usual_24h: vec![0.0; 25],
        today_24h: vec![0.0; hod + 1],
        now_hour_of_day: hod.clamp(1, 23),
        pace_points: vec![0.0; 24],
        past_weeks: vec![
            ("W-4".into(), 0.0),
            ("W-3".into(), 0.0),
            ("W-2".into(), 0.0),
            ("Last wk".into(), 0.0),
        ],
        busiest_day_name: "—".into(),
        busiest_day_ratio: 1.0,
    }
}

pub fn build_initial_providers() -> Vec<ProviderState> {
    let now = Local::now();
    let mut list = Vec::with_capacity(ALL_PROVIDERS.len());

    for meta in ALL_PROVIDERS.iter() {
        let watched = match meta.id {
            ProviderId::Antigravity => "~/.gemini/antigravity/brain".into(),
            ProviderId::Claude => "~/.claude/projects".into(),
            ProviderId::Codex => "~/.codex/sessions".into(),
            ProviderId::Gemini => "~/.gemini/tmp".into(),
            ProviderId::OpenCode => "~/.local/share/opencode".into(),
            ProviderId::Cursor => "%APPDATA%/Cursor/User/globalStorage".into(),
            ProviderId::Copilot => "~/.config/github-copilot".into(),
            _ => format!("~/.{}", meta.key),
        };
        list.push(ProviderState {
            id: meta.id,
            plan_label: meta.plan_hint.into(),
            connected: false,
            is_active: false,
            active_in_day: false,
            has_real_logs: false,
            last_activity_unix: 0,
            active_agents: 0,
            windows: vec![
                QuotaWindow {
                    id: "session".into(),
                    label: "5h Limit".into(),
                    kind: LimitKind::Session,
                    used_percent: 0.0,
                    window_seconds: 5 * 3600,
                    remaining_seconds: 5 * 3600,
                    resets_verb: "Resets",
                    note: None,
                },
                QuotaWindow {
                    id: "weekly".into(),
                    label: "7d Weekly".into(),
                    kind: LimitKind::Weekly,
                    used_percent: 0.0,
                    window_seconds: 7 * 86400,
                    remaining_seconds: 7 * 86400,
                    resets_verb: "Resets",
                    note: None,
                },
            ],
            daily_history: vec![0.0; 182],
            daily_tokens: vec![0; 182],
            weekly_comparison: empty_weekly(now),
            tokens: TokenUsageSummary {
                window_5h_tokens: 0,
                window_5h_cost: 0.0,
                today_tokens: 0,
                today_cost: 0.0,
                week_tokens: 0,
                week_cost: 0.0,
                month_tokens: 0,
                month_cost: 0.0,
                all_time_tokens: 0,
                all_time_cost: 0.0,
                cache_hit_pct: 0.0,
                estimated: false,
                models: Vec::new(),
                top_sessions: Vec::new(),
                automated_share_pct: 0.0,
                automated_sessions: 0,
                interactive_sessions: 0,
            },
            last_updated: now,
            watched_path: watched,
            error: None,
        });
    }
    list
}

fn user_home_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
}

fn file_mtime_unix(path: &Path) -> i64 {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn parse_iso_unix(s: &str) -> i64 {
    if s.is_empty() {
        return 0;
    }
    DateTime::parse_from_rfc3339(s)
        .map(|dt| dt.timestamp())
        .unwrap_or(0)
}

fn short_proj(s: &str) -> String {
    let trimmed = s.trim_end_matches(['/', '\\']);
    trimmed
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(trimmed)
        .to_string()
}

fn parse_antigravity_transcripts(home: &Path) -> (Vec<RawEvent>, usize) {
    let mut files: Vec<(i64, PathBuf)> = Vec::new();
    for root in [
        home.join(".gemini").join("antigravity").join("brain"),
        home.join(".gemini").join("antigravity-cli").join("brain"),
    ] {
        if let Ok(entries) = fs::read_dir(&root) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    let cand = p
                        .join(".system_generated")
                        .join("logs")
                        .join("transcript.jsonl");
                    if cand.is_file() {
                        files.push((file_mtime_unix(&cand), cand));
                    }
                }
            }
        }
    }
    files.sort_by(|a, b| b.0.cmp(&a.0));
    let total_files = files.len();

    let mut events = Vec::new();
    for (_, path) in files.into_iter().take(500) {
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let conv_id = path
            .parent()
            .and_then(|p| p.parent())
            .and_then(|p| p.parent())
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("session")
            .to_string();

        let mut dedup: HashMap<String, RawEvent> = HashMap::new();
        for (idx, line) in text.lines().enumerate() {
            if !line.contains("\"PLANNER_RESPONSE\"") && !line.contains("\"input_tokens\"") {
                continue;
            }
            let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else {
                continue;
            };
            if v.get("type").and_then(|x| x.as_str()) != Some("PLANNER_RESPONSE") {
                continue;
            }
            if v.get("status")
                .and_then(|x| x.as_str())
                .map(|s| s.eq_ignore_ascii_case("ERROR"))
                .unwrap_or(false)
            {
                continue;
            }
            let inp = v.get("input_tokens").and_then(|x| x.as_u64()).unwrap_or(0);
            let out = v.get("output_tokens").and_then(|x| x.as_u64()).unwrap_or(0);
            let cr = v.get("cache_read_tokens").and_then(|x| x.as_u64()).unwrap_or(0);
            if inp + out + cr == 0 {
                continue;
            }
            let created = v.get("created_at").and_then(|x| x.as_str()).unwrap_or("");
            let ts = parse_iso_unix(created);
            if ts <= 0 {
                continue;
            }
            let step = v
                .get("step_index")
                .map(|x| x.to_string())
                .unwrap_or_else(|| idx.to_string());
            let key = format!("{}|{}", created, step);
            let model = v
                .get("model")
                .and_then(|x| x.as_str())
                .unwrap_or("gemini-4-neon")
                .to_string();
            dedup.insert(
                key,
                RawEvent {
                    ts_unix: ts,
                    model,
                    input_tokens: inp,
                    cache_read_tokens: cr,
                    cache_write_tokens: 0,
                    output_tokens: out,
                    session_id: conv_id.clone(),
                    project: "Antigravity".into(),
                },
            );
        }
        events.extend(dedup.into_values());
    }
    (events, total_files)
}

fn parse_claude_logs(home: &Path) -> (Vec<RawEvent>, usize) {
    let root = home.join(".claude").join("projects");
    let mut files: Vec<(i64, PathBuf)> = Vec::new();
    fn walk(dir: &Path, out: &mut Vec<(i64, PathBuf)>) {
        if let Ok(entries) = fs::read_dir(dir) {
            for e in entries.flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p.extension().and_then(|s| s.to_str()) == Some("jsonl") {
                    out.push((file_mtime_unix(&p), p));
                }
            }
        }
    }
    if root.is_dir() {
        walk(&root, &mut files);
    }
    files.sort_by(|a, b| b.0.cmp(&a.0));
    let total_files = files.len();

    let mut events = Vec::new();
    for (_, path) in files.into_iter().take(500) {
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let fallback_proj = path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            .map(|n| n.rsplit('-').next().unwrap_or(n).to_string())
            .unwrap_or_else(|| "claude".into());
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("session")
            .to_string();

        let mut dedup: HashMap<String, RawEvent> = HashMap::new();
        for (idx, line) in text.lines().enumerate() {
            if !line.contains("\"usage\"") {
                continue;
            }
            let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else {
                continue;
            };
            if v.get("type").and_then(|x| x.as_str()) != Some("assistant") {
                continue;
            }
            let Some(msg) = v.get("message") else {
                continue;
            };
            let Some(usage) = msg.get("usage") else {
                continue;
            };
            let ts = parse_iso_unix(v.get("timestamp").and_then(|x| x.as_str()).unwrap_or(""));
            if ts <= 0 {
                continue;
            }
            let req_key = v
                .get("requestId")
                .and_then(|x| x.as_str())
                .or_else(|| msg.get("id").and_then(|x| x.as_str()))
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("line:{}", idx));
            let model = msg
                .get("model")
                .and_then(|x| x.as_str())
                .unwrap_or("claude-sonnet-4")
                .to_string();
            let session_id = v
                .get("sessionId")
                .and_then(|x| x.as_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| stem.clone());
            let proj = v
                .get("cwd")
                .and_then(|x| x.as_str())
                .map(short_proj)
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| fallback_proj.clone());

            let inp = usage.get("input_tokens").and_then(|x| x.as_u64()).unwrap_or(0);
            let cr = usage
                .get("cache_read_input_tokens")
                .and_then(|x| x.as_u64())
                .unwrap_or(0);
            let cw = usage
                .get("cache_creation_input_tokens")
                .and_then(|x| x.as_u64())
                .unwrap_or(0);
            let out = usage.get("output_tokens").and_then(|x| x.as_u64()).unwrap_or(0);
            if inp + cr + cw + out == 0 {
                continue;
            }

            dedup.insert(
                req_key,
                RawEvent {
                    ts_unix: ts,
                    model,
                    input_tokens: inp,
                    cache_read_tokens: cr,
                    cache_write_tokens: cw,
                    output_tokens: out,
                    session_id,
                    project: proj,
                },
            );
        }
        events.extend(dedup.into_values());
    }
    (events, total_files)
}

fn parse_codex_logs(home: &Path) -> (Vec<RawEvent>, usize) {
    let mut files: Vec<(i64, PathBuf)> = Vec::new();
    fn walk(dir: &Path, out: &mut Vec<(i64, PathBuf)>) {
        if let Ok(entries) = fs::read_dir(dir) {
            for e in entries.flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p.extension().and_then(|s| s.to_str()) == Some("jsonl") {
                    out.push((file_mtime_unix(&p), p));
                }
            }
        }
    }
    for root in [
        home.join(".codex").join("sessions"),
        home.join(".codex").join("archived_sessions"),
    ] {
        if root.is_dir() {
            walk(&root, &mut files);
        }
    }
    files.sort_by(|a, b| b.0.cmp(&a.0));
    let total_files = files.len();

    let mut events = Vec::new();
    for (_, path) in files.into_iter().take(80) {
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let mut model = "gpt-5-codex".to_string();
        let mut proj = "Codex".to_string();
        let sid = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("codex")
            .to_string();
        let (mut prev_in, mut prev_cr, mut prev_out) = (0u64, 0u64, 0u64);
        for line in text.lines() {
            if !line.contains("\"token_count\"") && !line.contains("\"turn_context\"") {
                continue;
            }
            let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else {
                continue;
            };
            let Some(payload) = v.get("payload") else {
                continue;
            };
            if v.get("type").and_then(|x| x.as_str()) == Some("turn_context") {
                if let Some(m) = payload.get("model").and_then(|x| x.as_str()) {
                    model = m.to_string();
                }
                if let Some(c) = payload.get("cwd").and_then(|x| x.as_str()) {
                    proj = short_proj(c);
                }
                continue;
            }
            if payload.get("type").and_then(|x| x.as_str()) != Some("token_count") {
                continue;
            }
            let ts = parse_iso_unix(v.get("timestamp").and_then(|x| x.as_str()).unwrap_or(""));
            if ts <= 0 {
                continue;
            }
            let Some(info) = payload.get("info") else {
                continue;
            };
            if let Some(tu) = info.get("total_token_usage") {
                let ci = tu.get("input_tokens").and_then(|x| x.as_u64()).unwrap_or(0);
                let cc = tu.get("cached_input_tokens").and_then(|x| x.as_u64()).unwrap_or(0);
                let co = tu.get("output_tokens").and_then(|x| x.as_u64()).unwrap_or(0);
                if ci <= prev_in && co <= prev_out {
                    continue;
                }
                let di = ci.saturating_sub(prev_in);
                let dc = cc.saturating_sub(prev_cr);
                let do_ = co.saturating_sub(prev_out);
                prev_in = prev_in.max(ci);
                prev_cr = prev_cr.max(cc);
                prev_out = prev_out.max(co);
                let uncached = di.saturating_sub(dc);
                if uncached + dc + do_ > 0 {
                    events.push(RawEvent {
                        ts_unix: ts,
                        model: model.clone(),
                        input_tokens: uncached,
                        cache_read_tokens: dc,
                        cache_write_tokens: 0,
                        output_tokens: do_,
                        session_id: sid.clone(),
                        project: proj.clone(),
                    });
                }
            }
        }
    }
    (events, total_files)
}

fn parse_gemini_cli_logs(home: &Path) -> (Vec<RawEvent>, usize) {
    let root = home.join(".gemini").join("tmp");
    let mut files: Vec<(i64, PathBuf)> = Vec::new();
    fn walk(dir: &Path, out: &mut Vec<(i64, PathBuf)>) {
        if let Ok(entries) = fs::read_dir(dir) {
            for e in entries.flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p.extension().and_then(|s| s.to_str()) == Some("json")
                    && p.file_name()
                        .and_then(|s| s.to_str())
                        .map(|n| n.starts_with("session-"))
                        .unwrap_or(false)
                {
                    out.push((file_mtime_unix(&p), p));
                }
            }
        }
    }
    if root.is_dir() {
        walk(&root, &mut files);
    }
    files.sort_by(|a, b| b.0.cmp(&a.0));
    let total_files = files.len();

    let mut events = Vec::new();
    for (_, path) in files.into_iter().take(60) {
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else {
            continue;
        };
        let default_ts = parse_iso_unix(v.get("startTime").and_then(|x| x.as_str()).unwrap_or(""));
        let sid = v
            .get("sessionId")
            .and_then(|x| x.as_str())
            .unwrap_or("gemini")
            .to_string();
        if let Some(msgs) = v.get("messages").and_then(|x| x.as_array()) {
            for m in msgs {
                let Some(tok) = m.get("tokens") else {
                    continue;
                };
                let inp = tok.get("input").and_then(|x| x.as_u64()).unwrap_or(0);
                let cr = tok.get("cached").and_then(|x| x.as_u64()).unwrap_or(0);
                let out = tok.get("output").and_then(|x| x.as_u64()).unwrap_or(0)
                    + tok.get("thoughts").and_then(|x| x.as_u64()).unwrap_or(0);
                if inp + cr + out == 0 {
                    continue;
                }
                let ts = parse_iso_unix(m.get("timestamp").and_then(|x| x.as_str()).unwrap_or(""));
                let ts = if ts > 0 { ts } else { default_ts };
                if ts <= 0 {
                    continue;
                }
                events.push(RawEvent {
                    ts_unix: ts,
                    model: m
                        .get("model")
                        .and_then(|x| x.as_str())
                        .unwrap_or("gemini-2.5-pro")
                        .to_string(),
                    input_tokens: inp,
                    cache_read_tokens: cr,
                    cache_write_tokens: 0,
                    output_tokens: out,
                    session_id: sid.clone(),
                    project: "Gemini CLI".into(),
                });
            }
        }
    }
    (events, total_files)
}

fn aggregate_events_into_provider(
    p: &mut ProviderState,
    events: &[RawEvent],
    now_local: DateTime<Local>,
    budget_5h_tokens: u64,
    budget_7d_tokens: u64,
) {
    let now_unix = now_local.timestamp();
    let today_start = now_local
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .and_then(|ndt| ndt.and_local_timezone(Local).single())
        .map(|dt| dt.timestamp())
        .unwrap_or(now_unix - (now_local.num_seconds_from_midnight() as i64));

    // Calendar-day cutoffs aligned to local midnight
    // so `7d` total == exact sum of the 7 daily bars, and `30d` total == exact sum of 30 daily bars!
    let cutoff_5h = now_unix - 5 * 3600;
    let cutoff_today = today_start;
    let cutoff_7d = today_start - 6 * 86400;
    let cutoff_30d = today_start - 29 * 86400;

    let mut t_5h = 0u64;
    let mut eff_5h = 0u64;
    let mut c_5h = 0.0f64;
    let mut t_today = 0u64;
    let mut c_today = 0.0f64;
    let mut t_7d = 0u64;
    let mut eff_7d = 0u64;
    let mut c_7d = 0.0f64;
    let mut t_30d = 0u64;
    let mut eff_30d = 0u64;
    let mut c_30d = 0.0f64;
    let mut t_all = 0u64;
    let mut c_all = 0.0f64;
    let mut cache_all = 0u64;
    let mut latest_ts = 0i64;
    let mut earliest_5h_ts: Option<i64> = None;

    // Real daily buckets (0 = 181 days ago, 181 = today)
    let mut daily_tok = vec![0u64; 182];

    // Real week start (Monday 00:00 local)
    let dow = now_local.weekday().num_days_from_monday() as i64;
    let week_start = today_start - dow * 86400;
    let now_hour = ((now_unix - week_start) / 3600).clamp(1, 168) as usize;

    let mut this_week_hourly = vec![0u64; 169];
    let mut prior_weeks_hourly = vec![vec![0u64; 169]; 4];
    let mut today_hourly = vec![0u64; 25];
    let mut prior_days_hourly = vec![0u64; 25];
    let mut prior_days_seen = 0u64;

    let mut model_map: HashMap<String, (u64, u64, f64)> = HashMap::new();
    let mut sess_map: HashMap<String, (String, String, u64, f64, i64)> = HashMap::new();

    for ev in events {
        let tot = ev.total_tokens();
        let eff = ev.effective_tokens();
        let cost = ev.cost_usd();
        t_all = t_all.saturating_add(tot);
        c_all += cost;
        cache_all = cache_all.saturating_add(ev.cache_read_tokens);
        if ev.ts_unix > latest_ts {
            latest_ts = ev.ts_unix;
        }
        if ev.ts_unix >= cutoff_5h {
            t_5h = t_5h.saturating_add(tot);
            eff_5h = eff_5h.saturating_add(eff);
            c_5h += cost;
            earliest_5h_ts = Some(earliest_5h_ts.map(|e| e.min(ev.ts_unix)).unwrap_or(ev.ts_unix));
        }
        if ev.ts_unix >= cutoff_today {
            t_today = t_today.saturating_add(tot);
            c_today += cost;
        }
        if ev.ts_unix >= cutoff_7d {
            t_7d = t_7d.saturating_add(tot);
            eff_7d = eff_7d.saturating_add(eff);
            c_7d += cost;
            let entry = model_map.entry(ev.model.clone()).or_insert((0, 0, 0.0));
            entry.0 = entry.0.saturating_add(tot);
            entry.1 = entry.1.saturating_add(ev.cache_read_tokens);
            entry.2 += cost;
        }
        if ev.ts_unix >= cutoff_30d {
            t_30d = t_30d.saturating_add(tot);
            eff_30d = eff_30d.saturating_add(eff);
            c_30d += cost;
        }

        // Daily calendar bucket
        let days_ago = if ev.ts_unix >= today_start {
            0i64
        } else {
            ((today_start - ev.ts_unix) + 86399) / 86400
        };
        if (0..182).contains(&days_ago) {
            let idx = 181 - days_ago as usize;
            daily_tok[idx] = daily_tok[idx].saturating_add(tot);
        }

        // Hourly buckets for Week vs Usual (this week + prior 4 weeks, weighted by effective tokens)
        if ev.ts_unix >= week_start && ev.ts_unix <= now_unix {
            let h = (((ev.ts_unix - week_start) / 3600) as usize).min(168);
            this_week_hourly[h] = this_week_hourly[h].saturating_add(eff);
        } else if ev.ts_unix < week_start {
            let weeks_back = ((week_start - ev.ts_unix - 1) / (7 * 86400)) as usize;
            if weeks_back < 4 {
                let wstart = week_start - ((weeks_back as i64 + 1) * 7 * 86400);
                let h = (((ev.ts_unix - wstart) / 3600) as usize).min(168);
                prior_weeks_hourly[weeks_back][h] = prior_weeks_hourly[weeks_back][h].saturating_add(eff);
            }
        }

        // Hour-of-day buckets for 5hr vs Usual
        if let Some(dt) = DateTime::<Utc>::from_timestamp(ev.ts_unix, 0) {
            let hod = dt.with_timezone(&Local).hour() as usize;
            if ev.ts_unix >= today_start {
                today_hourly[hod.min(24)] = today_hourly[hod.min(24)].saturating_add(tot);
            } else if ev.ts_unix >= cutoff_7d {
                prior_days_hourly[hod.min(24)] = prior_days_hourly[hod.min(24)].saturating_add(tot);
                prior_days_seen = prior_days_seen.max(1);
            }
        }

        // Session rollup (7d)
        if ev.ts_unix >= cutoff_7d {
            let s = sess_map
                .entry(ev.session_id.clone())
                .or_insert_with(|| (ev.project.clone(), ev.model.clone(), 0, 0.0, 0));
            s.2 = s.2.saturating_add(tot);
            s.3 += cost;
            if ev.ts_unix > s.4 {
                s.4 = ev.ts_unix;
                s.1 = ev.model.clone();
            }
        }
    }

    // If no 7d model entries, fall back to all-time so models list isn't empty
    if model_map.is_empty() {
        for ev in events {
            let entry = model_map.entry(ev.model.clone()).or_insert((0, 0, 0.0));
            entry.0 = entry.0.saturating_add(ev.total_tokens());
            entry.1 = entry.1.saturating_add(ev.cache_read_tokens);
            entry.2 += ev.cost_usd();
        }
    }

    // Compute realistic quota utilization % from effective (cache-weighted) 5h, 7d, & 30d tokens
    let used_5h = ((eff_5h as f64 / budget_5h_tokens.max(1) as f64) * 100.0).clamp(0.0, 100.0);
    let used_7d = ((eff_7d as f64 / budget_7d_tokens.max(1) as f64) * 100.0).clamp(0.0, 100.0);
    let budget_30d_tokens = (budget_7d_tokens as f64 * (30.0 / 7.0)).round() as u64;
    let used_30d = ((eff_30d as f64 / budget_30d_tokens.max(1) as f64) * 100.0).clamp(0.0, 100.0);

    let rem_5h = if let Some(first) = earliest_5h_ts {
        ((first + 5 * 3600) - now_unix).clamp(60, 5 * 3600)
    } else {
        5 * 3600
    };
    let week_end = week_start + 7 * 86400;
    let rem_7d = (week_end - now_unix).clamp(60, 7 * 86400);
    let days_into_month = (now_local.day().saturating_sub(1)) as i64;
    let rem_30d = ((30 - days_into_month).max(1) * 86400).min(30 * 86400);

    // Daily history scaled to % of a daily slice (budget_7d / 7)
    let daily_ref = (budget_7d_tokens / 7).max(1) as f32;
    let daily_pct: Vec<f32> = daily_tok
        .iter()
        .map(|&t| ((t as f32 / daily_ref) * 100.0).clamp(0.0, 180.0))
        .collect();

    // Build real Week vs Usual cumulative curves
    let mut this_week_curve = Vec::with_capacity(now_hour + 1);
    let mut acc = 0u64;
    for h in 0..=now_hour {
        acc = acc.saturating_add(this_week_hourly[h]);
        this_week_curve.push(((acc as f64 / budget_7d_tokens.max(1) as f64) * 100.0).clamp(0.0, 100.0) as f32);
    }

    let mut active_prior_weeks = 0usize;
    let mut prior_totals = [0f32; 4];
    for wi in 0..4 {
        let sum: u64 = prior_weeks_hourly[wi].iter().sum();
        if sum > 0 {
            active_prior_weeks += 1;
        }
        prior_totals[wi] = ((sum as f64 / budget_7d_tokens.max(1) as f64) * 100.0).clamp(0.0, 100.0) as f32;
    }

    let mut usual_curve = Vec::with_capacity(169);
    let mut u_acc = 0f64;
    if active_prior_weeks > 0 {
        for h in 0..=168 {
            let avg_h: f64 = prior_weeks_hourly
                .iter()
                .map(|w| w[h] as f64)
                .sum::<f64>()
                / active_prior_weeks as f64;
            u_acc += avg_h;
            usual_curve.push(((u_acc / budget_7d_tokens.max(1) as f64) * 100.0).clamp(0.0, 100.0) as f32);
        }
    } else {
        // Linear even-pace reference when fewer than 1 prior week of logs exist
        for h in 0..=168 {
            usual_curve.push((h as f32 / 168.0) * 100.0);
        }
    }

    // Busiest day of the last 7 days from real daily_tok
    let day_names = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    let last7 = &daily_tok[175..182];
    let sum7: u64 = last7.iter().sum();
    let avg7 = (sum7 as f32 / 7.0).max(1.0);
    let (best_i, best_val) = last7
        .iter()
        .enumerate()
        .max_by_key(|(_, &v)| v)
        .map(|(i, &v)| (i, v))
        .unwrap_or((0, 0));
    let best_day_idx = ((dow as i64 - (6 - best_i as i64)).rem_euclid(7)) as usize;
    let busiest_day_name = day_names[best_day_idx].to_string();
    let busiest_day_ratio = (best_val as f32 / avg7).clamp(1.0, 7.0);

    // 24h curves
    let hod = now_local.hour() as usize;
    let ref_5h = budget_5h_tokens.max(1) as f32;
    let mut today_24h = Vec::with_capacity(hod + 1);
    for h in 0..=hod {
        let win_sum: u64 = today_hourly[h.saturating_sub(4)..=h].iter().sum();
        today_24h.push(((win_sum as f32 / ref_5h) * 100.0).clamp(0.0, 100.0));
    }
    let mut usual_24h = Vec::with_capacity(25);
    let div_days = prior_days_seen.max(1) as f32 * 6.0;
    for h in 0usize..=24 {
        let win_sum: u64 = prior_days_hourly[h.saturating_sub(4)..=h.min(24)].iter().sum();
        usual_24h.push((((win_sum as f32 / div_days) / ref_5h) * 100.0).clamp(0.0, 100.0));
    }

    // Pace delta points over last 24 hours
    let mut pace_points = Vec::with_capacity(24);
    for i in 0..24 {
        let h_idx = now_hour.saturating_sub(23 - i);
        let cur = this_week_curve.get(h_idx).copied().unwrap_or(0.0);
        let usu = usual_curve.get(h_idx).copied().unwrap_or(0.0);
        pace_points.push((cur - usu).clamp(-40.0, 40.0));
    }

    let mut past_weeks = Vec::with_capacity(4);
    for wi in (0..4).rev() {
        let end_ts = week_start - (wi as i64) * 7 * 86400;
        let lbl = DateTime::<Utc>::from_timestamp(end_ts, 0)
            .map(|d| d.with_timezone(&Local).format("%b %-d").to_string())
            .unwrap_or_else(|| format!("W-{}", wi + 1));
        past_weeks.push((lbl, prior_totals[wi]));
    }

    // Top models sorted by tokens
    let mut models: Vec<ModelUsageRow> = model_map
        .into_iter()
        .map(|(model, (toks, cr, cost))| {
            let share = if t_7d > 0 {
                (toks as f32 / t_7d as f32).clamp(0.0, 1.0)
            } else if t_all > 0 {
                (toks as f32 / t_all as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let cache_pct = if toks > 0 {
                ((cr as f32 / toks as f32) * 100.0).clamp(0.0, 99.0)
            } else {
                0.0
            };
            ModelUsageRow {
                model,
                tokens: toks,
                cost_usd: cost,
                share,
                cache_hit_pct: cache_pct,
            }
        })
        .collect();
    models.sort_by(|a, b| b.tokens.cmp(&a.tokens));
    models.truncate(5);

    // Top sessions sorted by tokens
    let mut sessions: Vec<SessionEntry> = sess_map
        .into_iter()
        .map(|(sid, (proj, model, toks, cost, ts))| {
            let short_id = if sid.len() > 8 { &sid[..8] } else { &sid };
            let resume = match p.id {
                ProviderId::Claude => Some(format!("claude --resume {}", sid)),
                ProviderId::Codex => Some(format!("codex resume {}", sid)),
                _ => None,
            };
            SessionEntry {
                title: format!("Session {}", short_id),
                project: proj,
                model,
                tokens: toks,
                cost_usd: cost,
                when_label: format_rel_time(ts, now_unix),
                resume_cmd: resume,
                automated: false,
            }
        })
        .collect();
    sessions.sort_by(|a, b| b.tokens.cmp(&a.tokens));
    sessions.truncate(5);

    let cache_pct = if t_all > 0 {
        ((cache_all as f32 / t_all as f32) * 100.0).clamp(0.0, 99.0)
    } else {
        0.0
    };

    let active_in_day = latest_ts > 0 && (now_unix - latest_ts) <= ACTIVE_DAY_SECS;
    let is_live = latest_ts > 0 && (now_unix - latest_ts) <= ACTIVE_LIVE_SECS;
    let active_sessions_24h = sessions.len();

    p.connected = !events.is_empty();
    p.has_real_logs = !events.is_empty();
    p.active_in_day = active_in_day;
    p.is_active = is_live;
    p.last_activity_unix = latest_ts;
    p.active_agents = if is_live { 1 } else { 0 };
    p.last_updated = now_local;
    p.daily_history = daily_pct;
    p.daily_tokens = daily_tok;
    p.weekly_comparison = WeeklyComparisonData {
        usual_curve,
        this_week_curve,
        now_hour,
        usual_24h,
        today_24h,
        now_hour_of_day: hod.clamp(1, 23),
        pace_points,
        past_weeks,
        busiest_day_name,
        busiest_day_ratio,
    };
    p.windows = vec![
        QuotaWindow {
            id: "session".into(),
            label: "5h Limit".into(),
            kind: LimitKind::Session,
            used_percent: used_5h,
            window_seconds: 5 * 3600,
            remaining_seconds: rem_5h,
            resets_verb: "Resets",
            note: Some(format!("Real 5h local tokens: {}", crate::models::format_tokens(t_5h))),
        },
        QuotaWindow {
            id: "weekly".into(),
            label: "7d Weekly".into(),
            kind: LimitKind::Weekly,
            used_percent: used_7d,
            window_seconds: 7 * 86400,
            remaining_seconds: rem_7d,
            resets_verb: "Resets",
            note: Some(format!("Real 7d local tokens: {}", crate::models::format_tokens(t_7d))),
        },
        QuotaWindow {
            id: "monthly".into(),
            label: "30d Pace".into(),
            kind: LimitKind::Other,
            used_percent: used_30d,
            window_seconds: 30 * 86400,
            remaining_seconds: rem_30d,
            resets_verb: "Cycle ends",
            note: Some(format!("30d budget pace (4.3x weekly): {}", crate::models::format_tokens(t_30d))),
        },
    ];
    p.tokens = TokenUsageSummary {
        window_5h_tokens: t_5h,
        window_5h_cost: c_5h,
        today_tokens: t_today,
        today_cost: c_today,
        week_tokens: t_7d,
        week_cost: c_7d,
        month_tokens: t_30d,
        month_cost: c_30d,
        all_time_tokens: t_all,
        all_time_cost: c_all,
        cache_hit_pct: cache_pct,
        estimated: false,
        models,
        top_sessions: sessions,
        automated_share_pct: 0.0,
        automated_sessions: 0,
        interactive_sessions: active_sessions_24h,
    };
}

/// Scans real local logs across Antigravity, Claude Code, Codex, and Gemini CLI,
/// populates real 5h / 24h / 7d / 30d / All metrics, and auto-enables ONLY tools active in the last 24h.
pub fn scan_local_logs_and_apply(
    providers: &mut [ProviderState],
    settings: &mut AppSettings,
) -> LocalScanSummary {
    let now_local = Local::now();
    let Some(home) = user_home_dir() else {
        return LocalScanSummary {
            scanned: true,
            status_text: "Could not locate user home folder.".into(),
            ..Default::default()
        };
    };

    let (agy_events, agy_files) = parse_antigravity_transcripts(&home);
    let (claude_events, claude_files) = parse_claude_logs(&home);
    let (codex_events, codex_files) = parse_codex_logs(&home);
    let (gemini_events, gemini_files) = parse_gemini_cli_logs(&home);

    let total_events = agy_events.len() + claude_events.len() + codex_events.len() + gemini_events.len();

    // Realistic plan token budgets (used to derive remaining % from real local logs)
    if let Some(p) = providers.iter_mut().find(|x| x.id == ProviderId::Antigravity) {
        aggregate_events_into_provider(p, &agy_events, now_local, 45_000_000, 300_000_000);
    }
    if let Some(p) = providers.iter_mut().find(|x| x.id == ProviderId::Claude) {
        aggregate_events_into_provider(p, &claude_events, now_local, 35_000_000, 220_000_000);
    }
    if let Some(p) = providers.iter_mut().find(|x| x.id == ProviderId::Codex) {
        aggregate_events_into_provider(p, &codex_events, now_local, 25_000_000, 160_000_000);
    }
    if let Some(p) = providers.iter_mut().find(|x| x.id == ProviderId::Gemini) {
        aggregate_events_into_provider(p, &gemini_events, now_local, 30_000_000, 180_000_000);
    }

    // Auto-disable any tool not active in the last 24 hours when `active_in_day_only` is on
    let active_today: Vec<ProviderId> = providers
        .iter()
        .filter(|p| p.active_in_day)
        .map(|p| p.id)
        .collect();

    if settings.active_in_day_only {
        if !active_today.is_empty() {
            settings.enabled_providers = active_today.clone();
            settings.pinned_providers = active_today.clone();
        } else {
            // Fallback: keep tools that have any 7d logs if nothing ran in the last 24h
            let with_logs: Vec<ProviderId> = providers
                .iter()
                .filter(|p| p.tokens.week_tokens > 0)
                .map(|p| p.id)
                .collect();
            if !with_logs.is_empty() {
                settings.enabled_providers = with_logs;
            }
        }
    }

    let status_text = format!(
        "Live scan: {} active today · {} Antigravity, {} Claude, {} Codex, {} Gemini files",
        active_today.len(),
        agy_files,
        claude_files,
        codex_files,
        gemini_files
    );

    LocalScanSummary {
        scanned: true,
        active_day_count: active_today.len(),
        total_events,
        status_text,
    }
}
