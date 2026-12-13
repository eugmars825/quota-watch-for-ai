use chrono::{DateTime, Duration, Local};
use egui::Color32;
use serde::{Deserialize, Serialize};

use crate::theme::BarThemeStyle;

/// Supported AI tool and API providers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProviderId {
    Claude = 0,
    Codex = 1,
    Cursor = 2,
    Copilot = 3,
    Gemini = 4,
    Antigravity = 5,
    OpenCode = 6,
    Devin = 7,
    Grok = 8,
    GrokBot = 9,
    OpenRouter = 10,
    Zai = 11,
    Kimi = 12,
    Qwen = 13,
    DeepSeek = 14,
    Synthetic = 15,
    Fireworks = 16,
    TypeSafe = 17,
    CommandCode = 18,
    Mistral = 19,
    Hyper = 20,
    MuseCode = 21,
    Venice = 22,
    Nous = 23,
    AnthropicApi = 24,
    OpenAiApi = 25,
}

#[derive(Debug, Clone, Copy)]
pub struct ProviderMeta {
    pub id: ProviderId,
    pub key: &'static str,
    pub display_name: &'static str,
    pub prefix: &'static str,
    pub brand_rgb: u32,
    pub plan_hint: &'static str,
    pub category: &'static str,
}

#[allow(dead_code)]
impl ProviderMeta {
    pub fn brand_color(&self) -> Color32 {
        Color32::from_rgb(
            ((self.brand_rgb >> 16) & 0xFF) as u8,
            ((self.brand_rgb >> 8) & 0xFF) as u8,
            (self.brand_rgb & 0xFF) as u8,
        )
    }
}

pub const ALL_PROVIDERS: [ProviderMeta; 26] = [
    ProviderMeta { id: ProviderId::Antigravity, key: "antigravity", display_name: "Antigravity", prefix: "AGY", brand_rgb: 0x34A853, plan_hint: "Workspace", category: "IDE" },
    ProviderMeta { id: ProviderId::Claude, key: "claude", display_name: "Claude Code", prefix: "CLA", brand_rgb: 0xD97757, plan_hint: "Max 5x", category: "Agent" },
    ProviderMeta { id: ProviderId::Codex, key: "codex", display_name: "Codex", prefix: "CDX", brand_rgb: 0x10A37F, plan_hint: "Plus", category: "Agent" },
    ProviderMeta { id: ProviderId::Gemini, key: "gemini", display_name: "Gemini CLI", prefix: "GEM", brand_rgb: 0x4285F4, plan_hint: "AI Pro", category: "Agent" },
    ProviderMeta { id: ProviderId::Cursor, key: "cursor", display_name: "Cursor", prefix: "CUR", brand_rgb: 0x00B2FF, plan_hint: "Pro", category: "IDE" },
    ProviderMeta { id: ProviderId::Copilot, key: "copilot", display_name: "Copilot", prefix: "COP", brand_rgb: 0x6E40C9, plan_hint: "Pro+", category: "IDE" },
    ProviderMeta { id: ProviderId::OpenCode, key: "opencode", display_name: "OpenCode", prefix: "OPC", brand_rgb: 0xFF8A4C, plan_hint: "Go", category: "Agent" },
    ProviderMeta { id: ProviderId::Devin, key: "devin", display_name: "Devin", prefix: "DEV", brand_rgb: 0x4C6EF5, plan_hint: "Core", category: "Agent" },
    ProviderMeta { id: ProviderId::Grok, key: "grok", display_name: "Grok", prefix: "GRK", brand_rgb: 0x6E7681, plan_hint: "SuperGrok", category: "Cloud API" },
    ProviderMeta { id: ProviderId::GrokBot, key: "grokbot", display_name: "Grok Bot", prefix: "GBT", brand_rgb: 0x00C2B4, plan_hint: "Bot", category: "Agent" },
    ProviderMeta { id: ProviderId::OpenRouter, key: "openrouter", display_name: "OpenRouter", prefix: "OPR", brand_rgb: 0x6467F2, plan_hint: "Credits", category: "Cloud API" },
    ProviderMeta { id: ProviderId::Zai, key: "zai", display_name: "Z.ai", prefix: "ZAI", brand_rgb: 0x2F6BFF, plan_hint: "Coding Plan", category: "Cloud API" },
    ProviderMeta { id: ProviderId::Kimi, key: "kimi", display_name: "Kimi", prefix: "KMI", brand_rgb: 0x6C5CE7, plan_hint: "Plus", category: "Cloud API" },
    ProviderMeta { id: ProviderId::Qwen, key: "qwen", display_name: "Qwen", prefix: "QWN", brand_rgb: 0x615CED, plan_hint: "Code", category: "Agent" },
    ProviderMeta { id: ProviderId::DeepSeek, key: "deepseek", display_name: "DeepSeek", prefix: "DSK", brand_rgb: 0x4D6BFE, plan_hint: "API Credits", category: "Cloud API" },
    ProviderMeta { id: ProviderId::Synthetic, key: "synthetic", display_name: "Synthetic", prefix: "SYN", brand_rgb: 0x5B3FE0, plan_hint: "Plan", category: "Cloud API" },
    ProviderMeta { id: ProviderId::Fireworks, key: "fireworks", display_name: "Fireworks", prefix: "FWK", brand_rgb: 0x5019C5, plan_hint: "API", category: "Cloud API" },
    ProviderMeta { id: ProviderId::TypeSafe, key: "typesafe", display_name: "TypeSafe AI", prefix: "JEV", brand_rgb: 0x5877E8, plan_hint: "Standard", category: "Cloud API" },
    ProviderMeta { id: ProviderId::CommandCode, key: "commandcode", display_name: "Command Code", prefix: "CMD", brand_rgb: 0xEC4899, plan_hint: "Pro", category: "Agent" },
    ProviderMeta { id: ProviderId::Mistral, key: "mistral", display_name: "Mistral", prefix: "MIS", brand_rgb: 0xFA520F, plan_hint: "Le Chat Pro", category: "Cloud API" },
    ProviderMeta { id: ProviderId::Hyper, key: "hyper", display_name: "Charm Hyper", prefix: "HYP", brand_rgb: 0xFF60FF, plan_hint: "Team", category: "Agent" },
    ProviderMeta { id: ProviderId::MuseCode, key: "musecode", display_name: "Muse Code", prefix: "MUS", brand_rgb: 0x0467DF, plan_hint: "Pro", category: "Agent" },
    ProviderMeta { id: ProviderId::Venice, key: "venice", display_name: "Venice", prefix: "VEN", brand_rgb: 0xE05A2D, plan_hint: "Pro", category: "Cloud API" },
    ProviderMeta { id: ProviderId::Nous, key: "nous", display_name: "Nous Research", prefix: "NOU", brand_rgb: 0xC99A2E, plan_hint: "API", category: "Cloud API" },
    ProviderMeta { id: ProviderId::AnthropicApi, key: "anthropicapi", display_name: "Anthropic API", prefix: "ANT", brand_rgb: 0xD4A27F, plan_hint: "Tier 4", category: "Cloud API" },
    ProviderMeta { id: ProviderId::OpenAiApi, key: "openaiapi", display_name: "OpenAI API", prefix: "OAI", brand_rgb: 0xAB68FF, plan_hint: "Tier 4", category: "Cloud API" },
];

pub fn provider_meta(id: ProviderId) -> &'static ProviderMeta {
    ALL_PROVIDERS
        .iter()
        .find(|p| p.id == id)
        .unwrap_or(&ALL_PROVIDERS[0])
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DangerLevel {
    Idle,
    Normal,
    Caution,
    Alert,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaceVerdict {
    TooEarly,
    Exhausted,
    WillExceed,
    OnTrack,
    Under,
    WellUnder,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LimitKind {
    Session,
    Weekly,
    Other,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct QuotaWindow {
    pub id: String,
    pub label: String,
    pub kind: LimitKind,
    pub used_percent: f64,
    pub window_seconds: i64,
    pub remaining_seconds: i64,
    pub resets_verb: &'static str,
    pub note: Option<String>,
}

impl QuotaWindow {
    pub fn left_percent(&self) -> f64 {
        (100.0 - self.used_percent).clamp(0.0, 100.0)
    }

    pub fn elapsed_percent(&self) -> f64 {
        if self.window_seconds <= 0 {
            return 0.0;
        }
        let elapsed = (self.window_seconds - self.remaining_seconds).clamp(0, self.window_seconds);
        ((elapsed as f64 / self.window_seconds as f64) * 100.0).clamp(0.0, 100.0)
    }

    pub fn pace(&self) -> UsagePace {
        UsagePace::compute(self.used_percent, self.window_seconds, self.remaining_seconds)
    }

    pub fn resets_at(&self, now: DateTime<Local>) -> DateTime<Local> {
        now + Duration::seconds(self.remaining_seconds.max(0))
    }
}

/// Burn-rate pace, projection band, and headroom calculation for a quota window.
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct UsagePace {
    pub used_percent: f64,
    pub elapsed_percent: f64,
    pub delta: f64,
    pub projected: Option<f64>,
    pub projected_low: Option<f64>,
    pub projected_high: Option<f64>,
    pub headroom_multiplier: Option<f64>,
    pub required_reduction_pct: Option<f64>,
    pub time_until_limit_secs: Option<i64>,
    pub verdict: PaceVerdict,
    pub danger: DangerLevel,
}

impl UsagePace {
    pub const MINIMUM_ELAPSED_TO_PROJECT: f64 = 10.0;
    pub const BAND_AT_START: f64 = 0.20;

    pub fn compute(used_pct: f64, window_secs: i64, remaining_secs: i64) -> Self {
        let used = used_pct.clamp(0.0, 100.0);
        let w = window_secs.max(1) as f64;
        let rem = remaining_secs.clamp(0, window_secs) as f64;
        let elapsed = (w - rem).max(0.0);
        let elapsed_pct = ((elapsed / w) * 100.0).clamp(0.0, 100.0);
        let delta = used - elapsed_pct;

        if used >= 100.0 {
            return Self {
                used_percent: used,
                elapsed_percent: elapsed_pct,
                delta,
                projected: Some(100.0),
                projected_low: Some(100.0),
                projected_high: Some(100.0),
                headroom_multiplier: Some(0.0),
                required_reduction_pct: Some(100.0),
                time_until_limit_secs: Some(0),
                verdict: PaceVerdict::Exhausted,
                danger: DangerLevel::Alert,
            };
        }

        if elapsed_pct < Self::MINIMUM_ELAPSED_TO_PROJECT {
            let danger = if used >= 90.0 {
                DangerLevel::Alert
            } else if used >= 75.0 {
                DangerLevel::Caution
            } else {
                DangerLevel::Normal
            };
            return Self {
                used_percent: used,
                elapsed_percent: elapsed_pct,
                delta,
                projected: None,
                projected_low: None,
                projected_high: None,
                headroom_multiplier: None,
                required_reduction_pct: None,
                time_until_limit_secs: None,
                verdict: PaceVerdict::TooEarly,
                danger,
            };
        }

        let projected = (used / elapsed_pct) * 100.0;
        let band = Self::BAND_AT_START * (1.0 - elapsed_pct / 100.0);
        let projected_low = (projected * (1.0 - band)).max(0.0);
        let projected_high = projected * (1.0 + band);
        let will_exceed = projected > 100.0;
        let time_until_limit_secs = if will_exceed && used > 0.0 {
            Some((elapsed * ((100.0 - used) / used)).round() as i64)
        } else {
            None
        };
        let proj_rem = (projected - used).max(0.0);
        let rem_allow = (100.0 - used).max(0.0);
        let required_reduction_pct = if will_exceed && proj_rem > 0.0 {
            Some(((1.0 - rem_allow / proj_rem) * 100.0).clamp(1.0, 99.0))
        } else {
            None
        };
        let headroom_multiplier = if !will_exceed && proj_rem > 0.0 {
            Some((rem_allow / proj_rem).min(99.0))
        } else {
            None
        };
        let verdict = if will_exceed {
            PaceVerdict::WillExceed
        } else if projected >= 85.0 {
            PaceVerdict::OnTrack
        } else if projected >= 60.0 {
            PaceVerdict::Under
        } else {
            PaceVerdict::WellUnder
        };
        let danger = if used >= 90.0 || matches!(time_until_limit_secs, Some(t) if t <= 1800) {
            DangerLevel::Alert
        } else if used >= 75.0 || will_exceed {
            DangerLevel::Caution
        } else {
            DangerLevel::Normal
        };

        Self {
            used_percent: used,
            elapsed_percent: elapsed_pct,
            delta,
            projected: Some(projected),
            projected_low: Some(projected_low),
            projected_high: Some(projected_high),
            headroom_multiplier,
            required_reduction_pct,
            time_until_limit_secs,
            verdict,
            danger,
        }
    }

    pub fn signed_delta_chip(&self) -> String {
        let d = self.delta.round() as i64;
        if d > 0 {
            format!("+{}% ahead", d)
        } else if d < 0 {
            format!("{}% under", d)
        } else {
            "On pace".into()
        }
    }

    pub fn burn_rate_line(&self) -> String {
        match self.verdict {
            PaceVerdict::Exhausted => "Limit reached".into(),
            PaceVerdict::TooEarly | PaceVerdict::OnTrack => "On track".into(),
            PaceVerdict::WillExceed => {
                if let Some(secs) = self.time_until_limit_secs {
                    format!("~{} until limit", format_compact_duration(secs))
                } else {
                    "Above pace".into()
                }
            }
            PaceVerdict::Under | PaceVerdict::WellUnder => "Safe at current pace".into(),
        }
    }

    pub fn forecast_line(&self) -> Option<String> {
        let proj = self.projected?;
        match self.verdict {
            PaceVerdict::TooEarly => None,
            PaceVerdict::Exhausted => Some("Quota exhausted for this window".into()),
            PaceVerdict::WillExceed => {
                let eta = self
                    .time_until_limit_secs
                    .map(format_compact_duration)
                    .unwrap_or_else(|| "<1m".into());
                if let Some(red) = self.required_reduction_pct {
                    Some(format!("Projected to hit limit in {} · ease off ~{:.0}%", eta, red))
                } else {
                    Some(format!("Projected to hit limit in {}", eta))
                }
            }
            PaceVerdict::OnTrack | PaceVerdict::Under | PaceVerdict::WellUnder => {
                let lo = self.projected_low.unwrap_or(proj).round() as i64;
                let hi = self.projected_high.unwrap_or(proj).round().min(100.0) as i64;
                let base = if (hi - lo).abs() >= 4 {
                    format!("Projected {}-{}% by reset", lo, hi)
                } else {
                    format!("Projected {:.0}% by reset", proj)
                };
                if let Some(mult) = self.headroom_multiplier {
                    if mult >= 1.3 {
                        return Some(format!("{} · room for ~{:.1}x more", base, mult));
                    }
                }
                Some(base)
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct WeeklyComparisonData {
    pub usual_curve: Vec<f32>,
    pub this_week_curve: Vec<f32>,
    pub now_hour: usize,
    pub usual_24h: Vec<f32>,
    pub today_24h: Vec<f32>,
    pub now_hour_of_day: usize,
    pub pace_points: Vec<f32>,
    pub past_weeks: Vec<(String, f32)>,
    pub busiest_day_name: String,
    pub busiest_day_ratio: f32,
}

impl WeeklyComparisonData {
    pub const EVEN_BAND: f32 = 1.0;
    pub const FAR_AHEAD_BAND: f32 = 10.0;

    pub fn current_percent(&self) -> f32 {
        self.this_week_curve.last().copied().unwrap_or(0.0)
    }

    pub fn usual_now(&self) -> f32 {
        let idx = self.now_hour.min(self.usual_curve.len().saturating_sub(1));
        self.usual_curve.get(idx).copied().unwrap_or(0.0)
    }

    pub fn delta(&self) -> f32 {
        self.current_percent() - self.usual_now()
    }

    pub fn projected_end(&self) -> f32 {
        let usual_end = self.usual_curve.last().copied().unwrap_or(80.0);
        let rem_usual = (usual_end - self.usual_now()).max(0.0);
        (self.current_percent() + rem_usual).clamp(0.0, 150.0)
    }

    pub fn past_weeks_avg(&self) -> f32 {
        if self.past_weeks.is_empty() {
            return 0.0;
        }
        let sum: f32 = self.past_weeks.iter().map(|(_, v)| *v).sum();
        sum / self.past_weeks.len() as f32
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct ModelUsageRow {
    pub model: String,
    pub tokens: u64,
    pub cost_usd: f64,
    pub share: f32,
    pub cache_hit_pct: f32,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct SessionEntry {
    pub title: String,
    pub project: String,
    pub model: String,
    pub tokens: u64,
    pub cost_usd: f64,
    pub when_label: String,
    pub resume_cmd: Option<String>,
    pub automated: bool,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct TokenUsageSummary {
    pub window_5h_tokens: u64,
    pub window_5h_cost: f64,
    pub today_tokens: u64,
    pub today_cost: f64,
    pub week_tokens: u64,
    pub week_cost: f64,
    pub month_tokens: u64,
    pub month_cost: f64,
    pub all_time_tokens: u64,
    pub all_time_cost: f64,
    pub cache_hit_pct: f32,
    pub estimated: bool,
    pub models: Vec<ModelUsageRow>,
    pub top_sessions: Vec<SessionEntry>,
    pub automated_share_pct: f32,
    pub automated_sessions: usize,
    pub interactive_sessions: usize,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct ProviderState {
    pub id: ProviderId,
    pub plan_label: String,
    pub connected: bool,
    pub is_active: bool,
    /// True when real local activity was detected within the last 24 hours.
    pub active_in_day: bool,
    pub has_real_logs: bool,
    pub last_activity_unix: i64,
    pub active_agents: usize,
    pub windows: Vec<QuotaWindow>,
    /// Daily usage percentages (last 182 days, oldest -> today)
    pub daily_history: Vec<f32>,
    /// Real daily token counts (last 182 days, oldest -> today)
    pub daily_tokens: Vec<u64>,
    pub weekly_comparison: WeeklyComparisonData,
    pub tokens: TokenUsageSummary,
    pub last_updated: DateTime<Local>,
    pub watched_path: String,
    pub error: Option<String>,
}

impl ProviderState {
    pub fn meta(&self) -> &'static ProviderMeta {
        provider_meta(self.id)
    }

    pub fn window_5h(&self) -> Option<&QuotaWindow> {
        self.windows
            .iter()
            .find(|w| w.kind == LimitKind::Session)
            .or_else(|| self.windows.first())
    }

    pub fn window_weekly(&self) -> Option<&QuotaWindow> {
        self.windows
            .iter()
            .find(|w| w.kind == LimitKind::Weekly)
            .or_else(|| self.windows.last())
    }

    pub fn window_monthly(&self) -> Option<&QuotaWindow> {
        self.windows
            .iter()
            .find(|w| w.kind == LimitKind::Other)
            .or_else(|| self.window_weekly())
    }

    /// Selects the quota window that matches the active `TimeRange`:
    /// - `5h` -> 5h Limit
    /// - `7d` -> 7d Weekly
    /// - `30d` -> 30d Monthly Pace (4.3x weekly budget)
    /// - `All` -> 7d Weekly fallback (UI renders All-Time Share ring with no fake cap!)
    pub fn window_for_range(&self, range: TimeRange) -> Option<&QuotaWindow> {
        match range {
            TimeRange::FiveHours => self.window_5h(),
            TimeRange::SevenDays | TimeRange::All => self.window_weekly(),
            TimeRange::ThirtyDays => self.window_monthly(),
        }
    }

    pub fn range_metrics(&self, range: TimeRange) -> (u64, u64, f32, &'static str, f64) {
        let (tok, lbl, cost) = match range {
            TimeRange::FiveHours => (self.tokens.window_5h_tokens, "5h", self.tokens.window_5h_cost),
            TimeRange::SevenDays => (self.tokens.week_tokens, "7d", self.tokens.week_cost),
            TimeRange::ThirtyDays => (self.tokens.month_tokens, "30d", self.tokens.month_cost),
            TimeRange::All => (self.tokens.all_time_tokens, "All", self.tokens.all_time_cost),
        };
        let cache = self.tokens.cache_hit_pct.clamp(0.0, 99.0);
        let uncached = ((tok as f64) * (1.0 - cache as f64 / 100.0)).round() as u64;
        (tok, uncached, cache, lbl, cost)
    }

    pub fn remaining_headroom(&self, range: TimeRange) -> f64 {
        self.window_for_range(range)
            .map(|w| w.left_percent())
            .unwrap_or(100.0)
    }
}

/// 2-stack top bar: Stack 1 = `Limit` | `Usage`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MainTab {
    Limit,
    Usage,
}

/// 2-stack top bar: Stack 2 = `5h` | `7d` | `30d` | `All`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimeRange {
    FiveHours,
    SevenDays,
    ThirtyDays,
    All,
}

impl TimeRange {
    pub fn label(self) -> &'static str {
        match self {
            Self::FiveHours => "5h",
            Self::SevenDays => "7d",
            Self::ThirtyDays => "30d",
            Self::All => "All",
        }
    }

    pub fn daily_chart_days(self) -> usize {
        match self {
            Self::FiveHours | Self::SevenDays => 7,
            Self::ThirtyDays => 30,
            Self::All => 182,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SettingsSubTab {
    General,
    Theme,
    Providers,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DailyChartMode {
    Trend,
    Grid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UsualCardTab {
    Week,
    FiveHour,
    Pace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InsightsTab {
    Analytics,
    Tokens,
    Alerts,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StatusDisplayStyle {
    Percent,
    Ring,
    Bar,
    Dots,
    PercentPace,
    PercentReset,
}

impl Default for StatusDisplayStyle {
    fn default() -> Self {
        Self::Percent
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskbarWindowScope {
    ActiveTab,
    Both5h7d,
    BothWithPool,
}

impl Default for TaskbarWindowScope {
    fn default() -> Self {
        Self::ActiveTab
    }
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub active_tab: MainTab,
    pub time_range: TimeRange,
    pub bar_theme: BarThemeStyle,
    pub bar_color: String,
    pub bar_opacity: f32,
    pub refresh_interval_sec: u64,
    #[serde(default)]
    pub status_display_style: StatusDisplayStyle,
    #[serde(default)]
    pub window_scope: TaskbarWindowScope,
    #[serde(default = "default_true")]
    pub show_remaining_percent: bool,
    pub show_taskbar_preview: bool,
    pub active_in_day_only: bool,
    pub pinned_window: bool,
    pub compact_flyout_only: bool,
    pub notifications_enabled: bool,
    pub threshold_70: bool,
    pub threshold_90: bool,
    pub notify_on_under_use: bool,
    pub week_starts_on_monday: bool,
    pub daily_chart_mode: DailyChartMode,
    pub usual_tab: UsualCardTab,
    pub enabled_providers: Vec<ProviderId>,
    pub pinned_providers: Vec<ProviderId>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            active_tab: MainTab::Limit,
            time_range: TimeRange::SevenDays,
            bar_theme: BarThemeStyle::Glass,
            bar_color: "#1C1C1E".into(),
            bar_opacity: 0.90,
            refresh_interval_sec: 15,
            status_display_style: StatusDisplayStyle::Percent,
            window_scope: TaskbarWindowScope::ActiveTab,
            show_remaining_percent: true,
            show_taskbar_preview: true,
            active_in_day_only: true,
            pinned_window: false,
            compact_flyout_only: false,
            notifications_enabled: true,
            threshold_70: true,
            threshold_90: true,
            notify_on_under_use: true,
            week_starts_on_monday: true,
            daily_chart_mode: DailyChartMode::Trend,
            usual_tab: UsualCardTab::Week,
            enabled_providers: vec![ProviderId::Antigravity, ProviderId::Claude],
            pinned_providers: vec![ProviderId::Antigravity, ProviderId::Claude],
        }
    }
}

impl AppSettings {
    pub fn is_enabled(&self, id: ProviderId) -> bool {
        self.enabled_providers.contains(&id)
    }

    pub fn is_pinned(&self, id: ProviderId) -> bool {
        self.pinned_providers.contains(&id)
    }

    pub fn toggle_enabled(&mut self, id: ProviderId) {
        if let Some(pos) = self.enabled_providers.iter().position(|&p| p == id) {
            if self.enabled_providers.len() > 1 {
                self.enabled_providers.remove(pos);
            }
        } else {
            self.enabled_providers.push(id);
        }
    }

    pub fn toggle_pinned(&mut self, id: ProviderId) {
        if let Some(pos) = self.pinned_providers.iter().position(|&p| p == id) {
            self.pinned_providers.remove(pos);
        } else {
            self.pinned_providers.push(id);
        }
    }
}

#[derive(Debug, Clone)]
pub struct ActiveAlert {
    pub provider: ProviderId,
    pub severity: DangerLevel,
    pub title: String,
    pub body: String,
}

/// Evaluates threshold and under-use alert rules for active/enabled providers.
pub fn evaluate_alerts(providers: &[ProviderState], settings: &AppSettings) -> Vec<ActiveAlert> {
    if !settings.notifications_enabled {
        return Vec::new();
    }
    let mut alerts = Vec::new();
    for p in providers {
        if !settings.is_enabled(p.id) || !p.connected {
            continue;
        }
        let name = p.meta().display_name;
        for w in &p.windows {
            let pct = w.used_percent;
            if pct >= 100.0 {
                alerts.push(ActiveAlert {
                    provider: p.id,
                    severity: DangerLevel::Alert,
                    title: format!("{} {} exhausted", name, w.label),
                    body: format!("Resets in {}. Switch to another tool with headroom.", format_compact_duration(w.remaining_seconds)),
                });
            } else if settings.threshold_90 && pct >= 90.0 {
                alerts.push(ActiveAlert {
                    provider: p.id,
                    severity: DangerLevel::Alert,
                    title: format!("{} at {:.0}% ({})", name, pct, w.label),
                    body: "Crossed 90% alert threshold (5% hysteresis, 3h cooldown).".into(),
                });
            } else if settings.threshold_70 && pct >= 70.0 {
                alerts.push(ActiveAlert {
                    provider: p.id,
                    severity: DangerLevel::Caution,
                    title: format!("{} at {:.0}% ({})", name, pct, w.label),
                    body: format!("Crossed 70% threshold · {}.", w.pace().burn_rate_line()),
                });
            }

            if settings.notify_on_under_use && w.kind == LimitKind::Weekly {
                let elapsed_ratio = w.elapsed_percent() / 100.0;
                if (0.66..=0.95).contains(&elapsed_ratio) {
                    if let Some(proj) = w.pace().projected {
                        if proj <= 60.0 {
                            alerts.push(ActiveAlert {
                                provider: p.id,
                                severity: DangerLevel::Normal,
                                title: format!("{} weekly quota under-used", name),
                                body: format!(
                                    "Projected {:.0}% by reset ({} left) — spare capacity available.",
                                    proj,
                                    format_compact_duration(w.remaining_seconds)
                                ),
                            });
                        }
                    }
                }
            }
        }
    }
    alerts
}

/// Formats token counts with compact SI suffixes (`k`, `M`, `B`, `T`).
pub fn format_tokens(n: u64) -> String {
    let f = n as f64;
    if f >= 1e12 {
        format!("{:.1}T", f / 1e12)
    } else if f >= 1e9 {
        format!("{:.1}B", f / 1e9)
    } else if f >= 1e6 {
        format!("{:.1}M", f / 1e6)
    } else if f >= 1e3 {
        format!("{:.1}k", f / 1e3)
    } else {
        format!("{}", n)
    }
}

/// Formats USD API-equivalent cost estimates.
pub fn format_cost(usd: f64) -> String {
    if usd <= 0.0 {
        "$0.00".into()
    } else if usd < 0.01 {
        "<$0.01".into()
    } else if usd >= 1e6 {
        format!("${:.1}M", usd / 1e6)
    } else if usd >= 1e3 {
        format!("${:.1}k", usd / 1e3)
    } else {
        format!("${:.2}", usd)
    }
}

pub fn format_compact_duration(seconds: i64) -> String {
    if seconds <= 60 {
        return "<1m".into();
    }
    let mins = (seconds + 30) / 60;
    if mins >= 1440 {
        let days = mins / 1440;
        let hrs = (mins % 1440) / 60;
        if hrs > 0 {
            format!("{}d {}h", days, hrs)
        } else {
            format!("{}d", days)
        }
    } else if mins >= 60 {
        let hrs = mins / 60;
        let rem_m = mins % 60;
        if rem_m > 0 {
            format!("{}h {}m", hrs, rem_m)
        } else {
            format!("{}h", hrs)
        }
    } else {
        format!("{}m", mins.max(1))
    }
}

pub fn format_reset_full(win: &QuotaWindow, now: DateTime<Local>) -> String {
    let compact = format_compact_duration(win.remaining_seconds);
    let target = win.resets_at(now);
    let point = if win.remaining_seconds < 24 * 3600 {
        format!("at {}", target.format("%-I:%M %p"))
    } else {
        format!("on {}", target.format("%a %-I:%M %p"))
    };
    format!("{} in {} · {}", win.resets_verb, compact, point)
}

pub fn format_rel_time(ts_unix: i64, now_unix: i64) -> String {
    let diff = (now_unix - ts_unix).max(0);
    if diff < 60 {
        "just now".into()
    } else if diff < 3600 {
        format!("{}m ago", diff / 60)
    } else if diff < 86400 {
        format!("{}h ago", diff / 3600)
    } else {
        format!("{}d ago", diff / 86400)
    }
}
