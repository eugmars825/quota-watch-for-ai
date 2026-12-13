use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use chrono::Local;
use egui::{Align, Color32, CornerRadius, Layout, Margin, RichText, ScrollArea, Sense, Stroke, Ui, Vec2};

use crate::charts::{
    collect_taskbar_pill_items, draw_circle_icon_button, draw_daily_usage_panel,
    draw_pill_progress_with_pace, draw_ring_badge, draw_segmented_control, draw_taskbar_pill_items,
    draw_taskbar_pill_strip, draw_toggle_switch, draw_week_vs_usual_panel,
    measure_taskbar_pill_size, paint_provider_glyph, TaskbarPillItem,
};
use crate::data::{build_initial_providers, scan_local_logs_and_apply, LocalScanSummary};
use crate::live_sync::{self, LiveQuotaStore};
use crate::models::{
    evaluate_alerts, format_compact_duration, format_cost, format_reset_full, format_tokens,
    provider_meta, ActiveAlert, AppSettings, DangerLevel, InsightsTab, MainTab, ProviderId,
    ProviderState, SettingsSubTab, StatusDisplayStyle, TaskbarWindowScope, TimeRange,
    ALL_PROVIDERS,
};
use crate::taskbar;
use crate::theme::{
    blend_srgb, parse_hex, BarThemeStyle, ThemePalette, RADIUS_CONTROL, RADIUS_PANEL,
    THEME_SWATCHES,
};

#[derive(Debug, Clone)]
struct PriorityItem {
    provider_id: ProviderId,
    display_name: String,
    window_label: String,
    left_percent: f64,
    reset_sec: i64,
    is_active: bool,
    metric_top: String,
    metric_sub: String,
    pace_hint: String,
}

#[derive(Clone)]
struct SharedTaskbarState {
    pal: ThemePalette,
    items: Vec<TaskbarPillItem>,
    style: StatusDisplayStyle,
    show_remaining: bool,
    size: Vec2,
}

pub struct QuotaWatchApp {
    pub settings: AppSettings,
    pub providers: Vec<ProviderState>,
    pub focused_provider: ProviderId,
    pub insights_tab: InsightsTab,
    pub settings_open: bool,
    pub settings_tab: SettingsSubTab,
    pub expanded_agents: HashSet<ProviderId>,
    pub show_inactive: bool,
    pub provider_search: String,
    pub local_scan: LocalScanSummary,
    pub seconds_since_sync: f64,
    pub seconds_since_live_sync: f64,
    pub is_loading: bool,
    pub toast: Option<(String, f64)>,
    pub elapsed_secs: f64,
    // Live online quota sync state (non-blocking)
    live_store: Arc<Mutex<LiveQuotaStore>>,
    live_dirty: Arc<AtomicBool>,
    live_started: bool,
    // Window & Windows taskbar bar state
    pub last_applied_min_size: Option<Vec2>,
    pub taskbar_bar_open: bool,
    pub last_taskbar_sync_secs: f64,
    pub main_window_hidden: bool,
    pub request_quit: bool,
    bar_shared: Arc<Mutex<SharedTaskbarState>>,
    bar_reopen_flag: Arc<AtomicBool>,
    bar_closed_flag: Arc<AtomicBool>,
    // Screenshot automation state
    pub screenshot_path: Option<String>,
    pub screenshot_frames: u32,
    pub screenshot_requested: bool,
    pub screenshot_saved: bool,
}

impl QuotaWatchApp {
    pub fn new(screenshot_path: Option<String>) -> Self {
        let mut settings = AppSettings::default();
        if let Some(loaded) = load_settings_from_disk() {
            settings = loaded;
        }
        let mut providers = build_initial_providers();
        // Automatically scan real local logs on startup & auto-disable tools inactive for 24h!
        let local_scan = scan_local_logs_and_apply(&mut providers, &mut settings);
        let cached_live = live_sync::load_cached_live_quotas();
        live_sync::apply_live_quotas_to_providers(&mut providers, &cached_live);
        let focused_provider = settings
            .enabled_providers
            .first()
            .copied()
            .unwrap_or(ProviderId::Antigravity);

        let init_pal = ThemePalette::resolve(settings.bar_theme, &settings.bar_color);
        let init_items = collect_taskbar_pill_items(&init_pal, &providers, &settings);
        let init_style = settings.status_display_style;
        let init_show_rem = settings.show_remaining_percent;

        Self {
            settings,
            providers,
            focused_provider,
            insights_tab: InsightsTab::Analytics,
            settings_open: false,
            settings_tab: SettingsSubTab::General,
            expanded_agents: HashSet::new(),
            show_inactive: false,
            provider_search: String::new(),
            local_scan,
            seconds_since_sync: 0.0,
            seconds_since_live_sync: 0.0,
            is_loading: false,
            toast: None,
            elapsed_secs: 0.0,
            live_store: Arc::new(Mutex::new(cached_live)),
            live_dirty: Arc::new(AtomicBool::new(false)),
            live_started: false,
            last_applied_min_size: None,
            taskbar_bar_open: false,
            last_taskbar_sync_secs: -10.0,
            main_window_hidden: false,
            request_quit: false,
            bar_shared: Arc::new(Mutex::new(SharedTaskbarState {
                pal: init_pal,
                items: init_items,
                style: init_style,
                show_remaining: init_show_rem,
                size: Vec2::new(130.0, 30.0),
            })),
            bar_reopen_flag: Arc::new(AtomicBool::new(false)),
            bar_closed_flag: Arc::new(AtomicBool::new(false)),
            screenshot_path,
            screenshot_frames: 0,
            screenshot_requested: false,
            screenshot_saved: false,
        }
    }

    fn save_settings(&self) {
        if self.screenshot_path.is_some() {
            return;
        }
        if let Some(path) = settings_file_path() {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Ok(json) = serde_json::to_string_pretty(&self.settings) {
                let _ = std::fs::write(path, json);
            }
        }
    }

    fn show_toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), self.elapsed_secs + 3.5));
    }

    fn apply_cached_live_quotas(&mut self) {
        if let Ok(guard) = self.live_store.lock() {
            live_sync::apply_live_quotas_to_providers(&mut self.providers, &guard);
        }
    }

    fn trigger_refresh(&mut self, ctx_opt: Option<egui::Context>) {
        let summary = scan_local_logs_and_apply(&mut self.providers, &mut self.settings);
        self.apply_cached_live_quotas();
        if !self.settings.is_enabled(self.focused_provider) {
            if let Some(&first) = self.settings.enabled_providers.first() {
                self.focused_provider = first;
            }
        }
        let msg = format!("{} · Syncing live quotas...", summary.status_text);
        self.local_scan = summary;
        self.seconds_since_sync = 0.0;
        self.seconds_since_live_sync = 0.0;
        live_sync::spawn_live_sync(
            Arc::clone(&self.live_store),
            Arc::clone(&self.live_dirty),
            ctx_opt,
        );
        self.show_toast(msg);
    }

    fn active_providers(&self) -> Vec<&ProviderState> {
        self.providers
            .iter()
            .filter(|p| {
                self.settings.is_enabled(p.id)
                    && (!self.settings.active_in_day_only || p.active_in_day)
            })
            .collect()
    }

    /// Weighted provider headroom ranking formula:
    /// `0.70 * remaining + 0.20 * clamp(50 - ahead_of_pace, 0, 100) + 0.10 * 100 * exp(-reset_secs / 86400)`
    fn best_tool_now(&self) -> Option<(ProviderId, f64)> {
        let mut best: Option<(ProviderId, f64, f64)> = None;
        for p in self.active_providers() {
            let headroom = p.remaining_headroom(self.settings.time_range);
            if headroom <= 0.0 {
                continue;
            }
            let (ahead_of_pace, reset_secs) = p
                .window_for_range(self.settings.time_range)
                .map(|w| (w.pace().delta, w.remaining_seconds.max(0) as f64))
                .unwrap_or((0.0, 86400.0));
            let pace_score = (50.0 - ahead_of_pace).clamp(0.0, 100.0);
            let urgency_score = 100.0 * (-reset_secs / 86400.0).exp();
            let score = 0.70 * headroom + 0.20 * pace_score + 0.10 * urgency_score;
            if best.map(|(_, _, bs)| score > bs).unwrap_or(true) {
                best = Some((p.id, headroom, score));
            }
        }
        best.map(|(id, h, _)| (id, h))
    }

    fn collect_limit_items(
        &self,
    ) -> (Vec<PriorityItem>, Vec<PriorityItem>, Vec<PriorityItem>, Vec<PriorityItem>) {
        let mut active_list = Vec::new();
        let mut pinned_list = Vec::new();
        let mut running_out = Vec::new();
        let mut used_up = Vec::new();

        let active_provs = self.active_providers();
        let total_all_time_tokens: u64 = active_provs
            .iter()
            .map(|p| p.tokens.all_time_tokens)
            .sum::<u64>()
            .max(1);

        for p in active_provs {
            let rng = self.settings.time_range;
            let (tok, _, _, lbl, cost) = p.range_metrics(rng);

            if rng == TimeRange::All {
                // No provider has an "All-time limit" cap -> show All-Time Share ring + real totals!
                let share_pct = ((p.tokens.all_time_tokens as f64 / total_all_time_tokens as f64) * 100.0).clamp(1.0, 100.0);
                let item = PriorityItem {
                    provider_id: p.id,
                    display_name: p.meta().display_name.to_string(),
                    window_label: "All-Time Share".into(),
                    left_percent: share_pct,
                    reset_sec: 0,
                    is_active: p.is_active,
                    metric_top: format_tokens(tok),
                    metric_sub: format!("{:.0}% share · {}", share_pct, format_cost(cost)),
                    pace_hint: "No all-time cap".into(),
                };
                if p.is_active {
                    active_list.push(item);
                } else {
                    pinned_list.push(item);
                }
                continue;
            }

            let dual_mode = self.settings.window_scope != TaskbarWindowScope::ActiveTab;
            let Some(w) = (if dual_mode {
                p.window_5h().or_else(|| p.window_for_range(rng))
            } else {
                p.window_for_range(rng)
            }) else {
                continue;
            };
            let w7_opt = if dual_mode { p.window_weekly() } else { None };
            let left = w.left_percent();
            let used = w.used_percent.clamp(0.0, 100.0);
            let pace = w.pace();
            let metric_top = if let Some(w7) = w7_opt {
                if self.settings.show_remaining_percent {
                    format!("5h {:.0}% · 7d {:.0}%", left, w7.left_percent())
                } else {
                    format!("5h {:.0}% · 7d {:.0}%", used, w7.used_percent.clamp(0.0, 100.0))
                }
            } else if self.settings.show_remaining_percent {
                format!("{:.0}% left", left)
            } else {
                format!("{:.0}% used", used)
            };
            let metric_sub = match self.settings.status_display_style {
                StatusDisplayStyle::PercentPace => {
                    let sign = if pace.delta >= 0.0 { "+" } else { "" };
                    format!("{}{:.0}% pace · {}", sign, pace.delta, lbl)
                }
                StatusDisplayStyle::PercentReset => {
                    format!("Resets in {}", format_compact_duration(w.remaining_seconds))
                }
                _ => {
                    if let Some(w7) = w7_opt {
                        format!(
                            "5h {} · 7d {}",
                            format_compact_duration(w.remaining_seconds),
                            format_compact_duration(w7.remaining_seconds)
                        )
                    } else {
                        format!("{} · {}", format_tokens(tok), lbl)
                    }
                }
            };
            let window_label = if w7_opt.is_some() {
                if self.settings.show_remaining_percent {
                    "5h & 7d Left".to_string()
                } else {
                    "5h & 7d Used".to_string()
                }
            } else {
                w.label.clone()
            };
            let item = PriorityItem {
                provider_id: p.id,
                display_name: p.meta().display_name.to_string(),
                window_label,
                left_percent: left,
                reset_sec: w.remaining_seconds,
                is_active: p.is_active,
                metric_top,
                metric_sub,
                pace_hint: pace.burn_rate_line(),
            };

            if left <= 0.0 {
                used_up.push(item);
            } else if left <= 30.0 {
                running_out.push(item);
            } else if p.is_active {
                active_list.push(item);
            } else {
                pinned_list.push(item);
            }
        }

        running_out.sort_by(|a, b| a.left_percent.total_cmp(&b.left_percent));
        (active_list, pinned_list, running_out, used_up)
    }

    pub fn render(&mut self, ctx: &egui::Context) {
        let dt = ctx.input(|i| i.unstable_dt).min(0.2) as f64;
        self.elapsed_secs += dt;
        self.seconds_since_sync += dt;
        self.seconds_since_live_sync += dt;

        // Kick off initial background live quota sync once on startup (skipped in headless screenshot mode)
        if !self.live_started && self.screenshot_path.is_none() {
            self.live_started = true;
            live_sync::spawn_live_sync(
                Arc::clone(&self.live_store),
                Arc::clone(&self.live_dirty),
                Some(ctx.clone()),
            );
        }

        if self.seconds_since_sync >= self.settings.refresh_interval_sec as f64 {
            self.seconds_since_sync = 0.0;
            let _ = scan_local_logs_and_apply(&mut self.providers, &mut self.settings);
            self.apply_cached_live_quotas();
        }
        if self.screenshot_path.is_none() && self.seconds_since_live_sync >= 60.0 {
            self.seconds_since_live_sync = 0.0;
            live_sync::spawn_live_sync(
                Arc::clone(&self.live_store),
                Arc::clone(&self.live_dirty),
                Some(ctx.clone()),
            );
        }
        if self.live_dirty.swap(false, Ordering::SeqCst) {
            self.apply_cached_live_quotas();
        } else {
            // Keep live reset countdowns ticking accurately every frame
            self.apply_cached_live_quotas();
        }
        self.is_loading = live_sync::is_sync_in_flight();
        if let Some((_, exp)) = &self.toast {
            if self.elapsed_secs > *exp {
                self.toast = None;
            }
        }

        let pal = ThemePalette::resolve(self.settings.bar_theme, &self.settings.bar_color);
        pal.apply_to_ctx(ctx);

        // Handle reopen click from the independent deferred taskbar bar viewport
        if self.bar_reopen_flag.swap(false, Ordering::SeqCst) {
            self.main_window_hidden = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            taskbar::focus_main_window();
        }
        if self.bar_closed_flag.swap(false, Ordering::SeqCst) {
            self.settings.show_taskbar_preview = false;
            self.taskbar_bar_open = false;
            taskbar::set_bar_active(false, 130.0, 30.0, RADIUS_PANEL as f32);
            taskbar::reset_region_cache();
            self.save_settings();
            if self.main_window_hidden {
                self.request_quit = true;
            }
        }

        // Allow Ctrl+Q to fully exit even when taskbar bar is active
        if self.screenshot_path.is_none()
            && ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Q))
        {
            self.request_quit = true;
        }

        // Intercept window X close: keep the live Windows taskbar bar running in the background!
        if self.screenshot_path.is_none() && ctx.input(|i| i.viewport().close_requested()) {
            if !self.request_quit && self.settings.show_taskbar_preview {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
                self.main_window_hidden = true;
                taskbar::hide_main_window();
            } else if self.taskbar_bar_open {
                let bar_vp_id = egui::ViewportId::from_hash_of("quota_watch_taskbar_bar");
                ctx.send_viewport_cmd_to(bar_vp_id, egui::ViewportCommand::Close);
                self.taskbar_bar_open = false;
            }
        }

        if self.request_quit {
            taskbar::set_bar_active(false, 130.0, 30.0, RADIUS_PANEL as f32);
            if self.taskbar_bar_open {
                let bar_vp_id = egui::ViewportId::from_hash_of("quota_watch_taskbar_bar");
                ctx.send_viewport_cmd_to(bar_vp_id, egui::ViewportCommand::Close);
                self.taskbar_bar_open = false;
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        if self.main_window_hidden && self.screenshot_path.is_none() {
            // Keep background taskbar bar alive and responsive while main window is hidden
            self.render_windows_taskbar_bar(ctx, &pal);
            ctx.request_repaint_after(std::time::Duration::from_secs(1));
            return;
        }

        if self.screenshot_path.is_none() {
            let level = if self.settings.pinned_window {
                egui::WindowLevel::AlwaysOnTop
            } else {
                egui::WindowLevel::Normal
            };
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));

            let desired_min = if self.settings.compact_flyout_only {
                Vec2::new(340.0, 500.0)
            } else {
                Vec2::new(920.0, 680.0)
            };
            if self.last_applied_min_size != Some(desired_min) {
                ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(desired_min));
                self.last_applied_min_size = Some(desired_min);
            }
        }

        if self.settings_open && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.settings_open = false;
        }

        let best_tool = self.best_tool_now();
        let alerts = evaluate_alerts(&self.providers, &self.settings);
        let compact_only = self.settings.compact_flyout_only || ctx.screen_rect().width() < 860.0;

        if compact_only {
            egui::CentralPanel::default()
                .frame(
                    egui::Frame::NONE
                        .fill(pal.bg_root)
                        .stroke(Stroke::new(1.0_f32, pal.border_outer))
                        .inner_margin(Margin::symmetric(14, 10)),
                )
                .show(ctx, |ui| {
                    self.render_flyout_column(ctx, ui, &pal, best_tool);
                });
        } else {
            egui::SidePanel::left("openusage_flyout_col")
                .resizable(true)
                .default_width(348.0)
                .min_width(324.0)
                .max_width(400.0)
                .frame(
                    egui::Frame::NONE
                        .fill(pal.bg_root)
                        .stroke(Stroke::new(1.0_f32, pal.border_divider))
                        .inner_margin(Margin::symmetric(14, 10)),
                )
                .show(ctx, |ui| {
                    self.render_flyout_column(ctx, ui, &pal, best_tool);
                });

            egui::CentralPanel::default()
                .frame(
                    egui::Frame::NONE
                        .fill(pal.bg_root)
                        .inner_margin(Margin::symmetric(14, 10)),
                )
                .show(ctx, |ui| {
                    self.render_insights_pane(ui, &pal, best_tool, &alerts);
                });
        }

        if self.screenshot_path.is_none() {
            self.render_windows_taskbar_bar(ctx, &pal);
        }
    }

    /// Renders and docks the live borderless pill bar directly on the Windows taskbar.
    fn render_windows_taskbar_bar(&mut self, ctx: &egui::Context, pal: &ThemePalette) {
        let bar_vp_id = egui::ViewportId::from_hash_of("quota_watch_taskbar_bar");

        if !self.settings.show_taskbar_preview {
            taskbar::set_bar_active(false, 130.0, 30.0, RADIUS_PANEL as f32);
            if self.taskbar_bar_open {
                ctx.send_viewport_cmd_to(bar_vp_id, egui::ViewportCommand::Close);
                self.taskbar_bar_open = false;
                taskbar::reset_region_cache();
            }
            return;
        }

        let bar_h = 30.0_f32;
        let bar_size = measure_taskbar_pill_size(ctx, &self.providers, &self.settings, bar_h);
        let items = collect_taskbar_pill_items(pal, &self.providers, &self.settings);
        if let Ok(mut guard) = self.bar_shared.lock() {
            guard.pal = *pal;
            guard.items = items;
            guard.style = self.settings.status_display_style;
            guard.show_remaining = self.settings.show_remaining_percent;
            guard.size = bar_size;
        }
        taskbar::set_bar_active(true, bar_size.x, bar_size.y, RADIUS_PANEL as f32);
        taskbar::ensure_watchdog_started(ctx.clone());
        let Some(slot) = taskbar::compute_taskbar_slot(bar_size.x, bar_size.y) else {
            return;
        };

        let builder = egui::ViewportBuilder::default()
            .with_title("Quota Watch Bar")
            .with_decorations(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_active(false)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_inner_size(bar_size)
            .with_position(egui::Pos2::new(slot.logical_x, slot.logical_y));

        let shared = Arc::clone(&self.bar_shared);
        let reopen_flag = Arc::clone(&self.bar_reopen_flag);
        let closed_flag = Arc::clone(&self.bar_closed_flag);

        ctx.show_viewport_deferred(bar_vp_id, builder, move |bar_ctx, _class| {
            let snap = match shared.lock() {
                Ok(g) => g.clone(),
                Err(_) => return,
            };
            snap.pal.apply_to_ctx(bar_ctx);
            bar_ctx.request_repaint_after(std::time::Duration::from_secs(1));
            if bar_ctx.input(|i| i.viewport().close_requested()) {
                closed_flag.store(true, Ordering::SeqCst);
                bar_ctx.request_repaint_of(egui::ViewportId::ROOT);
                return;
            }
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE.fill(snap.pal.bar_bg).inner_margin(Margin::ZERO))
                .show(bar_ctx, |ui| {
                    let resp = draw_taskbar_pill_items(
                        ui,
                        &snap.pal,
                        &snap.items,
                        snap.style,
                        snap.show_remaining,
                        snap.size,
                    );
                    let any_release = bar_ctx.input(|i| i.pointer.primary_released());
                    if resp.clicked() || resp.secondary_clicked() || any_release {
                        reopen_flag.store(true, Ordering::SeqCst);
                        taskbar::focus_main_window();
                        bar_ctx.send_viewport_cmd_to(
                            egui::ViewportId::ROOT,
                            egui::ViewportCommand::Visible(true),
                        );
                        bar_ctx.send_viewport_cmd_to(
                            egui::ViewportId::ROOT,
                            egui::ViewportCommand::Minimized(false),
                        );
                        bar_ctx.send_viewport_cmd_to(
                            egui::ViewportId::ROOT,
                            egui::ViewportCommand::Focus,
                        );
                        bar_ctx.request_repaint_of(egui::ViewportId::ROOT);
                    }
                });
        });

        self.taskbar_bar_open = true;

        if self.elapsed_secs - self.last_taskbar_sync_secs >= 0.4 || self.last_taskbar_sync_secs < 0.0 {
            taskbar::sync_taskbar_overlay_window(slot, RADIUS_PANEL as f32);
            self.last_taskbar_sync_secs = self.elapsed_secs;
        }
    }

    fn render_flyout_column(
        &mut self,
        ctx: &egui::Context,
        ui: &mut Ui,
        pal: &ThemePalette,
        best_tool: Option<(ProviderId, f64)>,
    ) {
        // 2-STACK TOP BAR:
        // Stack 1: Limit | Usage
        let mut tab = self.settings.active_tab;
        if draw_segmented_control(
            ui,
            pal,
            &[("Limit", MainTab::Limit), ("Usage", MainTab::Usage)],
            &mut tab,
            32.0,
            None,
        ) {
            self.settings.active_tab = tab;
            self.settings_open = false;
            self.save_settings();
        }

        ui.add_space(6.0);

        // Stack 2: 5h | 7d | 30d | All
        if !self.settings_open {
            let mut rng = self.settings.time_range;
            if draw_segmented_control(
                ui,
                pal,
                &[
                    ("5h", TimeRange::FiveHours),
                    ("7d", TimeRange::SevenDays),
                    ("30d", TimeRange::ThirtyDays),
                    ("All", TimeRange::All),
                ],
                &mut rng,
                26.0,
                None,
            ) {
                self.settings.time_range = rng;
                self.save_settings();
            }

            // Compact "Best now" recommendation pill
            if let Some((best_id, left)) = best_tool {
                ui.add_space(6.0);
                let meta = provider_meta(best_id);
                let pill_resp = egui::Frame::NONE
                    .fill(blend_srgb(pal.bg_root, pal.accent, 0.14))
                    .stroke(Stroke::new(1.0_f32, blend_srgb(pal.bg_root, pal.accent, 0.30)))
                    .corner_radius(CornerRadius::same(RADIUS_CONTROL))
                    .inner_margin(Margin::symmetric(8, 4))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (ir, _) = ui.allocate_exact_size(Vec2::splat(13.0), Sense::hover());
                            paint_provider_glyph(ui.painter(), best_id, ir.center(), 5.5, pal.accent);
                            ui.label(RichText::new("Best now").size(10.0).color(pal.text_secondary));
                            ui.label(
                                RichText::new(meta.display_name)
                                    .strong()
                                    .size(10.5)
                                    .color(pal.text_primary),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let best_txt = if self.settings.show_remaining_percent {
                                    format!("{:.0}% left", left)
                                } else {
                                    format!("{:.0}% used", (100.0 - left).clamp(0.0, 100.0))
                                };
                                ui.label(
                                    RichText::new(best_txt)
                                        .strong()
                                        .size(10.5)
                                        .color(pal.status_live),
                                );
                            });
                        });
                    })
                    .response
                    .interact(Sense::click());
                if pill_resp.clicked() {
                    self.focused_provider = best_id;
                }
            }

            ui.add_space(5.0);
        }

        // Scrollable Body (reserve exact space so bottom circular buttons never clip)
        let footer_reserve = if self.settings.show_taskbar_preview && !self.settings_open {
            90.0
        } else {
            58.0
        };
        let body_h = (ui.available_height() - footer_reserve).max(120.0);

        ScrollArea::vertical()
            .id_salt("flyout_body_scroll")
            .max_height(body_h)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Frame::NONE
                    .inner_margin(Margin {
                        left: 0,
                        right: 4,
                        top: 2,
                        bottom: 4,
                    })
                    .show(ui, |ui| {
                        if self.settings_open {
                            self.render_settings_view(ui, pal);
                        } else {
                            match self.settings.active_tab {
                                MainTab::Limit => self.render_limit_view(ui, pal),
                                MainTab::Usage => self.render_usage_view(ui, pal),
                            }
                        }
                    });
            });

        // Taskbar Bar Preview strip
        if self.settings.show_taskbar_preview && !self.settings_open {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("TASKBAR BAR")
                        .size(9.0)
                        .strong()
                        .color(pal.text_muted),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let _ = draw_taskbar_pill_strip(ui, pal, &self.providers, &self.settings, 26.0)
                        .on_hover_text("Live on Windows taskbar (toggle with bar button below)");
                });
            });
        }

        // Minimalist Footer Bar
        ui.add_space(6.0);
        let (div_r, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
        ui.painter().line_segment(
            [div_r.left_center(), div_r.right_center()],
            Stroke::new(1.0_f32, pal.border_divider),
        );
        ui.add_space(6.0);

        ui.horizontal(|ui| {
            let rem = (self.settings.refresh_interval_sec as f64 - self.seconds_since_sync)
                .ceil()
                .max(1.0) as u64;
            let status_txt = if self.is_loading {
                "Syncing live quotas...".to_string()
            } else {
                format!("Next update in {}s", rem)
            };
            let lbl_resp = ui
                .add(
                    egui::Label::new(RichText::new(status_txt).size(10.5).color(pal.text_muted))
                        .sense(Sense::click()),
                )
                .on_hover_text("Click to sync live Claude & Antigravity quotas and rescan local logs");
            if lbl_resp.clicked() {
                self.trigger_refresh(Some(ctx.clone()));
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                if draw_circle_icon_button(
                    ui,
                    pal,
                    "more",
                    self.settings_open,
                    "Settings (General, Theme, Providers)",
                ) {
                    self.settings_open = !self.settings_open;
                }
                if draw_circle_icon_button(
                    ui,
                    pal,
                    "pin",
                    self.settings.pinned_window,
                    "Pin window on top",
                ) {
                    self.settings.pinned_window = !self.settings.pinned_window;
                    self.save_settings();
                }
                if draw_circle_icon_button(
                    ui,
                    pal,
                    "bar",
                    self.settings.show_taskbar_preview,
                    "Show or hide the live Windows taskbar bar",
                ) {
                    self.settings.show_taskbar_preview = !self.settings.show_taskbar_preview;
                    self.last_taskbar_sync_secs = -10.0;
                    self.save_settings();
                }
                if draw_circle_icon_button(
                    ui,
                    pal,
                    "panel",
                    !self.settings.compact_flyout_only,
                    "Switch between Compact Flyout (360px) and Full Insights (980px)",
                ) {
                    self.settings.compact_flyout_only = !self.settings.compact_flyout_only;
                    if self.screenshot_path.is_none() {
                        let (min_sz, target) = if self.settings.compact_flyout_only {
                            (Vec2::new(340.0, 500.0), Vec2::new(360.0, 560.0))
                        } else {
                            (Vec2::new(920.0, 680.0), Vec2::new(980.0, 720.0))
                        };
                        ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(min_sz));
                        self.last_applied_min_size = Some(min_sz);
                        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(target));
                    }
                    self.save_settings();
                }
            });
        });
    }

    fn render_insights_pane(
        &mut self,
        ui: &mut Ui,
        pal: &ThemePalette,
        best_tool: Option<(ProviderId, f64)>,
        alerts: &[ActiveAlert],
    ) {
        let now = Local::now();

        let alert_lbl = if alerts.is_empty() {
            "Alerts".to_string()
        } else {
            format!("Alerts ({})", alerts.len())
        };
        let avail_w = ui.available_width();
        let fmeta = provider_meta(self.focused_provider);

        let draw_right_controls = |ui: &mut Ui, pal: &ThemePalette, focused: ProviderId, name: &str| -> bool {
            let mut do_refresh = false;
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(if self.is_loading { "Syncing..." } else { "Sync Now" })
                                .strong()
                                .size(11.0)
                                .color(pal.accent_fg),
                        )
                        .fill(pal.accent)
                        .corner_radius(CornerRadius::same(RADIUS_CONTROL))
                        .min_size(Vec2::new(82.0, 30.0)),
                    )
                    .on_hover_text("Sync live Antigravity & Claude quotas and rescan local logs")
                    .clicked()
                {
                    do_refresh = true;
                }

                // Exact-width provider pill (never expands or overlaps inside right_to_left)
                let font_id = egui::FontId::proportional(11.0);
                let galley = ui
                    .painter()
                    .layout_no_wrap(name.to_string(), font_id, pal.text_primary);
                let pill_w = (8.0 + 13.0 + 6.0 + galley.size().x + 9.0).ceil();
                let (rect, _) = ui.allocate_exact_size(Vec2::new(pill_w, 30.0), Sense::hover());
                let p = ui.painter();
                p.rect_filled(rect, CornerRadius::same(RADIUS_CONTROL), pal.bg_pill);
                p.rect_stroke(
                    rect,
                    CornerRadius::same(RADIUS_CONTROL),
                    Stroke::new(1.0_f32, pal.border_outer),
                    egui::StrokeKind::Inside,
                );
                let cy = rect.center().y;
                paint_provider_glyph(
                    p,
                    focused,
                    egui::Pos2::new(rect.left() + 8.0 + 6.5, cy),
                    5.5,
                    pal.text_primary,
                );
                p.galley(
                    egui::Pos2::new(rect.left() + 8.0 + 13.0 + 6.0, cy - galley.size().y * 0.5),
                    galley,
                    pal.text_primary,
                );
            });
            do_refresh
        };

        let mut want_refresh = false;
        if avail_w >= 475.0 {
            let seg_w = (avail_w - 205.0).clamp(235.0, 310.0);
            ui.horizontal(|ui| {
                ui.allocate_ui(Vec2::new(seg_w, 32.0), |ui| {
                    draw_segmented_control(
                        ui,
                        pal,
                        &[
                            ("Analytics", InsightsTab::Analytics),
                            ("Tokens & Sessions", InsightsTab::Tokens),
                            (&alert_lbl, InsightsTab::Alerts),
                        ],
                        &mut self.insights_tab,
                        32.0,
                        None,
                    );
                });
                want_refresh = draw_right_controls(ui, pal, self.focused_provider, fmeta.display_name);
            });
        } else {
            draw_segmented_control(
                ui,
                pal,
                &[
                    ("Analytics", InsightsTab::Analytics),
                    ("Tokens & Sessions", InsightsTab::Tokens),
                    (&alert_lbl, InsightsTab::Alerts),
                ],
                &mut self.insights_tab,
                32.0,
                None,
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                want_refresh = draw_right_controls(ui, pal, self.focused_provider, fmeta.display_name);
            });
        }
        if want_refresh {
            self.trigger_refresh(Some(ui.ctx().clone()));
        }

        if let Some((msg, _)) = &self.toast {
            ui.add_space(6.0);
            egui::Frame::NONE
                .fill(blend_srgb(pal.bg_root, pal.accent, 0.16))
                .stroke(Stroke::new(1.0_f32, blend_srgb(pal.bg_root, pal.accent, 0.36)))
                .corner_radius(CornerRadius::same(RADIUS_CONTROL))
                .inner_margin(Margin::symmetric(10, 5))
                .show(ui, |ui| {
                    ui.label(RichText::new(msg).size(10.5).color(pal.text_primary));
                });
        }

        ui.add_space(8.0);

        ScrollArea::vertical()
            .id_salt("insights_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Frame::NONE
                    .inner_margin(Margin {
                        left: 0,
                        right: 6,
                        top: 0,
                        bottom: 4,
                    })
                    .show(ui, |ui| match self.insights_tab {
                        InsightsTab::Analytics => {
                            self.render_insights_analytics(ui, pal, best_tool, alerts, now)
                        }
                        InsightsTab::Tokens => self.render_insights_tokens(ui, pal),
                        InsightsTab::Alerts => self.render_insights_alerts(ui, pal, alerts),
                    });
            });
    }

    fn render_insights_analytics(
        &mut self,
        ui: &mut Ui,
        pal: &ThemePalette,
        best_tool: Option<(ProviderId, f64)>,
        alerts: &[ActiveAlert],
        now: chrono::DateTime<Local>,
    ) {
        let active_states = self.active_providers();
        let rng = self.settings.time_range;
        let avg_headroom = if active_states.is_empty() {
            0.0
        } else {
            active_states
                .iter()
                .map(|p| p.remaining_headroom(rng))
                .sum::<f64>()
                / active_states.len() as f64
        };
        let total_agents: usize = active_states.iter().map(|p| p.active_agents).sum();
        let total_rng_tok: u64 = active_states.iter().map(|p| p.range_metrics(rng).0).sum();
        let total_rng_cost: f64 = active_states.iter().map(|p| p.range_metrics(rng).4).sum();

        // Top 3 KPI Panels reflecting real data for active tools + selected range
        ui.columns(3, |cols| {
            egui::Frame::NONE
                .fill(pal.bg_elevated)
                .stroke(Stroke::new(1.0_f32, pal.border_outer))
                .corner_radius(CornerRadius::same(RADIUS_PANEL))
                .inner_margin(Margin::symmetric(10, 7))
                .show(&mut cols[0], |ui| {
                    ui.label(
                        RichText::new(format!("ACTIVE POOL ({})", rng.label().to_uppercase()))
                            .size(9.0)
                            .strong()
                            .color(pal.text_muted),
                    );
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("{:.0}%", avg_headroom))
                                .size(18.0)
                                .strong()
                                .color(pal.remaining_color(avg_headroom, false)),
                        );
                        ui.label(RichText::new("avg left").size(10.0).color(pal.text_muted));
                    });
                    let sub = best_tool
                        .map(|(id, h)| format!("Best: {} ({:.0}% left)", provider_meta(id).display_name, h))
                        .unwrap_or_else(|| "No active tools today".into());
                    ui.label(RichText::new(sub).size(10.0).color(pal.text_secondary));
                });

            egui::Frame::NONE
                .fill(pal.bg_elevated)
                .stroke(Stroke::new(1.0_f32, pal.border_outer))
                .corner_radius(CornerRadius::same(RADIUS_PANEL))
                .inner_margin(Margin::symmetric(10, 7))
                .show(&mut cols[1], |ui| {
                    ui.label(
                        RichText::new(format!("{} REAL VOLUME", rng.label().to_uppercase()))
                            .size(9.0)
                            .strong()
                            .color(pal.text_muted),
                    );
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format_tokens(total_rng_tok))
                                .size(18.0)
                                .strong()
                                .color(pal.text_primary),
                        );
                        ui.label(
                            RichText::new(format_cost(total_rng_cost))
                                .size(11.0)
                                .strong()
                                .color(pal.status_live),
                        );
                    });
                    ui.label(
                        RichText::new(format!(
                            "{} active in 24h · {} live now",
                            active_states.len(),
                            total_agents
                        ))
                        .size(10.0)
                        .color(pal.text_secondary),
                    );
                });

            egui::Frame::NONE
                .fill(pal.bg_elevated)
                .stroke(Stroke::new(1.0_f32, pal.border_outer))
                .corner_radius(CornerRadius::same(RADIUS_PANEL))
                .inner_margin(Margin::symmetric(10, 7))
                .show(&mut cols[2], |ui| {
                    ui.label(RichText::new("ALERTS & AUTO-HIDE").size(9.0).strong().color(pal.text_muted));
                    let a_col = if alerts.iter().any(|a| a.severity == DangerLevel::Alert) {
                        pal.status_crit
                    } else if !alerts.is_empty() {
                        pal.status_warn
                    } else {
                        pal.status_live
                    };
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("{}", alerts.len()))
                                .size(18.0)
                                .strong()
                                .color(a_col),
                        );
                        ui.label(
                            RichText::new(if alerts.len() == 1 { "notice" } else { "notices" })
                                .size(10.0)
                                .color(pal.text_muted),
                        );
                    });
                    let hidden_cnt = ALL_PROVIDERS.len().saturating_sub(active_states.len());
                    ui.label(
                        RichText::new(format!("{} unused tools hidden", hidden_cnt))
                            .size(10.0)
                            .color(pal.text_secondary),
                    );
                });
        });

        ui.add_space(7.0);

        let focus_idx = self
            .providers
            .iter()
            .position(|p| p.id == self.focused_provider)
            .unwrap_or(0);
        let focus = self.providers[focus_idx].clone();
        let focus_name = focus.meta().display_name;

        // Focused Provider Quota & Pace Forecast Card
        egui::Frame::NONE
            .fill(pal.bg_elevated)
            .stroke(Stroke::new(1.0_f32, pal.border_outer))
            .corner_radius(CornerRadius::same(RADIUS_PANEL))
            .inner_margin(Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{} · Quota & Pace Forecast", focus_name))
                            .strong()
                            .size(12.5)
                            .color(pal.text_primary),
                    );
                    ui.label(RichText::new(&focus.plan_label).size(10.0).color(pal.text_muted));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (rtok, _, rcache, rlbl, rcost) = focus.range_metrics(rng);
                        ui.label(
                            RichText::new(format!(
                                "{}: {} ({} · {:.0}% cache)",
                                rlbl,
                                format_tokens(rtok),
                                format_cost(rcost),
                                rcache
                            ))
                            .size(10.0)
                            .color(pal.text_secondary),
                        );
                    });
                });
                ui.add_space(4.0);

                for (wi, w) in focus.windows.iter().take(2).enumerate() {
                    if wi > 0 {
                        ui.add_space(4.0);
                        let (dr, _) =
                            ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
                        ui.painter().line_segment(
                            [dr.left_center(), dr.right_center()],
                            Stroke::new(1.0_f32, pal.border_divider),
                        );
                        ui.add_space(4.0);
                    }
                    let pace = w.pace();
                    let left = w.left_percent();
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&w.label).strong().size(11.0).color(pal.text_primary));
                        let chip_col = match pace.danger {
                            DangerLevel::Alert => pal.status_crit,
                            DangerLevel::Caution => pal.status_warn,
                            _ => pal.status_healthy,
                        };
                        egui::Frame::NONE
                            .fill(blend_srgb(pal.bg_elevated, chip_col, 0.16))
                            .corner_radius(CornerRadius::same(RADIUS_CONTROL))
                            .inner_margin(Margin::symmetric(5, 1))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(pace.signed_delta_chip())
                                        .size(9.5)
                                        .strong()
                                        .color(chip_col),
                                );
                            });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("{:.0}% used", w.used_percent))
                                    .size(10.0)
                                    .color(pal.text_muted),
                            );
                            ui.label(
                                RichText::new(format!("{:.0}% left", left))
                                    .strong()
                                    .size(11.5)
                                    .color(pal.remaining_color(left, false)),
                            );
                        });
                    });

                    draw_pill_progress_with_pace(
                        ui,
                        pal,
                        left,
                        pace.projected,
                        pace.elapsed_percent,
                        ui.available_width(),
                        6.0,
                    );

                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format_reset_full(w, now)).size(9.5).color(pal.text_muted));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if let Some(fline) = pace.forecast_line() {
                                let fc = match pace.danger {
                                    DangerLevel::Alert => pal.status_crit,
                                    DangerLevel::Caution => pal.status_warn,
                                    _ => pal.accent,
                                };
                                ui.label(RichText::new(fline).size(9.5).color(fc));
                            }
                        });
                    });
                }
            });

        ui.add_space(7.0);

        // Week vs Usual / 5hr / Pace curve chart (real hourly log data!)
        draw_week_vs_usual_panel(
            ui,
            pal,
            focus_name,
            &focus.weekly_comparison,
            &mut self.settings.usual_tab,
            self.settings.week_starts_on_monday,
        );

        ui.add_space(7.0);

        // Daily Usage synced with 5h/7d/30d/All (7d shows 7 real daily token bars!)
        draw_daily_usage_panel(
            ui,
            pal,
            &focus.daily_history,
            &focus.daily_tokens,
            self.settings.time_range,
            &mut self.settings.daily_chart_mode,
        );
    }

    fn render_insights_tokens(&mut self, ui: &mut Ui, pal: &ThemePalette) {
        let focus_idx = self
            .providers
            .iter()
            .position(|p| p.id == self.focused_provider)
            .unwrap_or(0);
        let focus = self.providers[focus_idx].clone();
        let tok = &focus.tokens;

        egui::Frame::NONE
            .fill(pal.bg_elevated)
            .stroke(Stroke::new(1.0_f32, pal.border_outer))
            .corner_radius(CornerRadius::same(RADIUS_PANEL))
            .inner_margin(Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{} · Real Token Usage & Model Share", focus.meta().display_name))
                            .strong()
                            .size(12.5)
                            .color(pal.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(&focus.watched_path).monospace().size(9.5).color(pal.text_muted));
                    });
                });
                ui.add_space(6.0);
                ui.columns(4, |cols| {
                    for (i, (lbl, t, c)) in [
                        ("5h", tok.window_5h_tokens, tok.window_5h_cost),
                        ("Today (24h)", tok.today_tokens, tok.today_cost),
                        ("7d", tok.week_tokens, tok.week_cost),
                        ("30d", tok.month_tokens, tok.month_cost),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        egui::Frame::NONE
                            .fill(pal.bg_root)
                            .corner_radius(CornerRadius::same(RADIUS_CONTROL))
                            .inner_margin(Margin::symmetric(8, 6))
                            .show(&mut cols[i], |ui| {
                                ui.label(RichText::new(lbl).size(9.5).color(pal.text_muted));
                                ui.label(RichText::new(format_tokens(t)).strong().size(14.5).color(pal.text_primary));
                                ui.label(RichText::new(format_cost(c)).size(10.5).color(pal.status_live));
                            });
                    }
                });

                ui.add_space(8.0);
                ui.label(RichText::new("TOP MODELS (7D REAL LOGS)").size(9.5).strong().color(pal.text_muted));
                ui.add_space(3.0);
                if tok.models.is_empty() {
                    ui.label(RichText::new("No model entries found in local logs.").size(10.5).color(pal.text_muted));
                } else {
                    for m in &tok.models {
                        ui.horizontal(|ui| {
                            ui.add_sized(
                                Vec2::new(150.0, 16.0),
                                egui::Label::new(RichText::new(&m.model).monospace().size(10.5).color(pal.text_primary)),
                            );
                            let bar_w = (ui.available_width() - 165.0).max(50.0);
                            let (br, _) = ui.allocate_exact_size(Vec2::new(bar_w, 6.0), Sense::hover());
                            ui.painter().rect_filled(br, CornerRadius::same(3), pal.border_outer);
                            ui.painter().rect_filled(
                                egui::Rect::from_min_size(br.min, Vec2::new((br.width() * m.share.clamp(0.03, 1.0)).max(6.0), 6.0)),
                                CornerRadius::same(3),
                                pal.accent,
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(RichText::new(format!("{:.0}% cache", m.cache_hit_pct)).size(9.5).color(pal.status_live));
                                ui.label(
                                    RichText::new(format!("{} · {}", format_tokens(m.tokens), format_cost(m.cost_usd)))
                                        .size(10.0)
                                        .color(pal.text_secondary),
                                );
                            });
                        });
                        ui.add_space(2.0);
                    }
                }
            });

        ui.add_space(8.0);

        // Top Sessions (7d real logs)
        egui::Frame::NONE
            .fill(pal.bg_elevated)
            .stroke(Stroke::new(1.0_f32, pal.border_outer))
            .corner_radius(CornerRadius::same(RADIUS_PANEL))
            .inner_margin(Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.label(RichText::new("TOP SESSIONS (7D REAL LOGS)").size(9.5).strong().color(pal.text_muted));
                ui.add_space(4.0);
                if tok.top_sessions.is_empty() {
                    ui.label(RichText::new("No sessions recorded in the last 7 days.").size(11.0).color(pal.text_muted));
                } else {
                    for s in &tok.top_sessions {
                        egui::Frame::NONE
                            .fill(pal.bg_root)
                            .corner_radius(CornerRadius::same(RADIUS_CONTROL))
                            .inner_margin(Margin::symmetric(10, 6))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(&s.title).strong().size(11.5).color(pal.text_primary));
                                        ui.label(
                                            RichText::new(format!("{} · {} · {}", s.project, s.model, s.when_label))
                                                .size(9.5)
                                                .color(pal.text_muted),
                                        );
                                    });
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if let Some(cmd) = &s.resume_cmd {
                                            if ui
                                                .add(
                                                    egui::Button::new(RichText::new("Copy resume").size(9.5))
                                                        .fill(pal.bg_pill)
                                                        .corner_radius(CornerRadius::same(RADIUS_CONTROL)),
                                                )
                                                .clicked()
                                            {
                                                ui.ctx().copy_text(cmd.clone());
                                                self.show_toast(format!("Copied: {}", cmd));
                                            }
                                        }
                                        ui.label(
                                            RichText::new(format!("{} ({})", format_tokens(s.tokens), format_cost(s.cost_usd)))
                                                .size(10.5)
                                                .strong()
                                                .color(pal.text_secondary),
                                        );
                                    });
                                });
                            });
                        ui.add_space(4.0);
                    }
                }
            });
    }

    fn render_insights_alerts(&mut self, ui: &mut Ui, pal: &ThemePalette, alerts: &[ActiveAlert]) {
        egui::Frame::NONE
            .fill(pal.bg_elevated)
            .stroke(Stroke::new(1.0_f32, pal.border_outer))
            .corner_radius(CornerRadius::same(RADIUS_PANEL))
            .inner_margin(Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Threshold Alerts & Pace Insights").strong().size(13.0).color(pal.text_primary));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new("70% / 90% · 5% hysteresis · 3h cooldown").size(9.5).color(pal.text_muted));
                    });
                });
                ui.add_space(6.0);
                if alerts.is_empty() {
                    ui.label(RichText::new("All active tools are within healthy quota limits.").size(11.5).color(pal.status_live));
                } else {
                    for alert in alerts {
                        let col = match alert.severity {
                            DangerLevel::Alert => pal.status_crit,
                            DangerLevel::Caution => pal.status_warn,
                            _ => pal.accent,
                        };
                        egui::Frame::NONE
                            .fill(blend_srgb(pal.bg_elevated, col, 0.12))
                            .stroke(Stroke::new(1.0_f32, blend_srgb(pal.bg_elevated, col, 0.30)))
                            .corner_radius(CornerRadius::same(RADIUS_CONTROL))
                            .inner_margin(Margin::symmetric(10, 7))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let (dr, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                                    ui.painter().circle_filled(dr.center(), 3.5, col);
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(&alert.title).strong().size(11.5).color(pal.text_primary));
                                        ui.label(RichText::new(&alert.body).size(10.5).color(pal.text_secondary));
                                    });
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if ui
                                            .add(
                                                egui::Button::new(RichText::new("Inspect").size(10.0))
                                                    .fill(pal.bg_pill)
                                                    .corner_radius(CornerRadius::same(RADIUS_CONTROL)),
                                            )
                                            .clicked()
                                        {
                                            self.focused_provider = alert.provider;
                                            self.insights_tab = InsightsTab::Analytics;
                                        }
                                    });
                                });
                            });
                        ui.add_space(5.0);
                    }
                }
            });
    }

    fn render_section_header(&self, ui: &mut Ui, pal: &ThemePalette, title: &str, top_pad: f32) {
        ui.add_space(top_pad);
        ui.label(RichText::new(title).size(10.5).strong().color(pal.text_muted));
        ui.add_space(2.0);
    }

    fn render_limit_view(&mut self, ui: &mut Ui, pal: &ThemePalette) {
        let (active_list, pinned_list, running_out, used_up) = self.collect_limit_items();

        if active_list.is_empty() && pinned_list.is_empty() && running_out.is_empty() && used_up.is_empty() {
            egui::Frame::NONE
                .fill(pal.bg_elevated)
                .stroke(Stroke::new(1.0_f32, pal.border_outer))
                .corner_radius(CornerRadius::same(RADIUS_PANEL))
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.label(RichText::new("No tools active in the last 24h").strong().size(12.0).color(pal.text_primary));
                    ui.label(
                        RichText::new("Unused tools are auto-disabled. Start a session or turn off the 24h filter in Settings.")
                            .size(10.5)
                            .color(pal.text_secondary),
                    );
                });
            return;
        }

        let mut clicked_provider: Option<ProviderId> = None;

        if !active_list.is_empty() {
            self.render_section_header(ui, pal, "Active Today", 2.0);
            for it in &active_list {
                if self.render_priority_row(ui, pal, it) {
                    clicked_provider = Some(it.provider_id);
                }
            }
        }
        if !pinned_list.is_empty() {
            self.render_section_header(ui, pal, "Used in Last 24h", if !active_list.is_empty() { 8.0 } else { 2.0 });
            for it in &pinned_list {
                if self.render_priority_row(ui, pal, it) {
                    clicked_provider = Some(it.provider_id);
                }
            }
        }
        if !running_out.is_empty() {
            self.render_section_header(
                ui,
                pal,
                "Running Out",
                if !active_list.is_empty() || !pinned_list.is_empty() { 8.0 } else { 2.0 },
            );
            for it in &running_out {
                if self.render_priority_row(ui, pal, it) {
                    clicked_provider = Some(it.provider_id);
                }
            }
        }
        if !used_up.is_empty() {
            self.render_section_header(
                ui,
                pal,
                "Used Up",
                if !active_list.is_empty() || !pinned_list.is_empty() || !running_out.is_empty() { 8.0 } else { 2.0 },
            );
            for it in &used_up {
                if self.render_used_up_row(ui, pal, it) {
                    clicked_provider = Some(it.provider_id);
                }
            }
        }

        // Collapsible note showing how many inactive tools were auto-disabled
        let inactive_count = self.providers.len().saturating_sub(self.active_providers().len());
        if inactive_count > 0 {
            ui.add_space(10.0);
            let arrow = if self.show_inactive { "v" } else { ">" };
            if ui
                .add(
                    egui::Label::new(
                        RichText::new(format!(
                            "Auto-disabled ({} inactive >24h) {}",
                            inactive_count, arrow
                        ))
                        .size(10.0)
                        .color(pal.text_muted),
                    )
                    .sense(Sense::click()),
                )
                .clicked()
            {
                self.show_inactive = !self.show_inactive;
            }
            if self.show_inactive {
                ui.add_space(4.0);
                for p in &self.providers {
                    if self.settings.is_enabled(p.id) && (!self.settings.active_in_day_only || p.active_in_day) {
                        continue;
                    }
                    ui.horizontal(|ui| {
                        let (ic_r, _) = ui.allocate_exact_size(Vec2::splat(13.0), Sense::hover());
                        paint_provider_glyph(ui.painter(), p.id, ic_r.center(), 5.4, pal.text_muted);
                        ui.label(RichText::new(p.meta().display_name).size(10.5).color(pal.text_muted));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let st = if p.tokens.week_tokens > 0 {
                                format!("{} 7d", format_tokens(p.tokens.week_tokens))
                            } else {
                                "Off".into()
                            };
                            ui.label(RichText::new(st).size(9.5).color(pal.text_muted));
                        });
                    });
                }
            }
        }

        if let Some(pid) = clicked_provider {
            self.focused_provider = pid;
            self.expanded_agents.insert(pid);
        }
    }

    fn render_priority_row(&self, ui: &mut Ui, pal: &ThemePalette, it: &PriorityItem) -> bool {
        let selected = self.focused_provider == it.provider_id;
        let row_resp = egui::Frame::NONE
            .fill(if selected { pal.bg_elevated } else { Color32::TRANSPARENT })
            .stroke(if selected { Stroke::new(1.0_f32, pal.border_outer) } else { Stroke::NONE })
            .corner_radius(CornerRadius::same(RADIUS_CONTROL))
            .inner_margin(Margin::symmetric(5, 5))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let fill_pct = if self.settings.show_remaining_percent {
                        it.left_percent
                    } else {
                        (100.0 - it.left_percent).clamp(0.0, 100.0)
                    };
                    draw_ring_badge(ui, pal, it.provider_id, fill_pct, 34.0);
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(RichText::new(&it.window_label).strong().size(12.0).color(pal.text_primary));
                        let sub = if it.is_active {
                            format!("{} · Active", it.display_name)
                        } else {
                            format!("{} · {}", it.display_name, it.pace_hint)
                        };
                        ui.label(
                            RichText::new(sub)
                                .size(10.0)
                                .color(if it.is_active { pal.status_live } else { pal.text_muted }),
                        );
                        if self.settings.status_display_style == StatusDisplayStyle::Bar {
                            ui.add_space(2.0);
                            let (br, _) = ui.allocate_exact_size(Vec2::new(88.0, 5.0), Sense::hover());
                            let col = pal.remaining_color(it.left_percent, false);
                            ui.painter().rect_filled(br, CornerRadius::same(2), pal.bg_pill);
                            let fw = (br.width() * (fill_pct as f32 / 100.0)).clamp(0.0, br.width());
                            if fw > 1.0 {
                                ui.painter().rect_filled(
                                    egui::Rect::from_min_size(br.min, Vec2::new(fw, br.height())),
                                    CornerRadius::same(2),
                                    col,
                                );
                            }
                        } else if self.settings.status_display_style == StatusDisplayStyle::Dots {
                            ui.add_space(2.0);
                            let (dr, _) = ui.allocate_exact_size(Vec2::new(48.0, 6.0), Sense::hover());
                            let col = pal.remaining_color(it.left_percent, false);
                            let lit = ((fill_pct / 100.0) * 5.0).round().clamp(0.0, 5.0) as usize;
                            for d in 0..5 {
                                let cx = dr.left() + 3.0 + d as f32 * 9.5;
                                let dc = if d < lit { col } else { pal.bg_pill };
                                ui.painter().circle_filled(egui::Pos2::new(cx, dr.center().y), 2.8, dc);
                            }
                        }
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.vertical(|ui| {
                            ui.with_layout(Layout::top_down(Align::Max), |ui| {
                                ui.spacing_mut().item_spacing.y = 1.0;
                                ui.label(RichText::new(&it.metric_top).strong().size(12.0).color(pal.text_primary));
                                ui.label(RichText::new(&it.metric_sub).size(10.0).color(pal.text_muted));
                            });
                        });
                    });
                });
            })
            .response
            .interact(Sense::click());

        if row_resp.hovered() && !selected {
            ui.painter().rect_stroke(
                row_resp.rect,
                CornerRadius::same(RADIUS_CONTROL),
                Stroke::new(1.0_f32, pal.border_outer),
                egui::StrokeKind::Inside,
            );
        }
        row_resp.clicked()
    }

    fn render_used_up_row(&self, ui: &mut Ui, pal: &ThemePalette, it: &PriorityItem) -> bool {
        let row_resp = egui::Frame::NONE
            .fill(if self.focused_provider == it.provider_id { pal.bg_elevated } else { Color32::TRANSPARENT })
            .corner_radius(CornerRadius::same(RADIUS_CONTROL))
            .inner_margin(Margin::symmetric(5, 4))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (ic_r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                    paint_provider_glyph(ui.painter(), it.provider_id, ic_r.center(), 6.8, pal.status_used_up);
                    ui.add_space(4.0);
                    ui.label(RichText::new(&it.window_label).size(11.5).color(pal.text_secondary));
                    ui.label(RichText::new(&it.display_name).size(10.0).color(pal.text_muted));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(format_compact_duration(it.reset_sec)).size(10.0).color(pal.text_muted));
                    });
                });
            })
            .response
            .interact(Sense::click());
        row_resp.clicked()
    }

    fn render_usage_view(&mut self, ui: &mut Ui, pal: &ThemePalette) {
        let mut active: Vec<ProviderState> = self.active_providers().into_iter().cloned().collect();
        let rng = self.settings.time_range;
        active.sort_by(|a, b| b.range_metrics(rng).0.cmp(&a.range_metrics(rng).0));

        let mut clicked_agent: Option<ProviderId> = None;

        for (idx, snap) in active.iter().enumerate() {
            if idx > 0 {
                ui.add_space(6.0);
                let (dr, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
                ui.painter().line_segment(
                    [dr.left_center(), dr.right_center()],
                    Stroke::new(1.0_f32, pal.border_divider),
                );
                ui.add_space(6.0);
            }
            if self.render_usage_section(ui, pal, snap) {
                clicked_agent = Some(snap.id);
            }
        }

        if let Some(pid) = clicked_agent {
            self.focused_provider = pid;
            if !self.expanded_agents.remove(&pid) {
                self.expanded_agents.insert(pid);
            }
        }
    }

    fn render_usage_section(&self, ui: &mut Ui, pal: &ThemePalette, snap: &ProviderState) -> bool {
        let meta = snap.meta();
        let expanded = self.expanded_agents.contains(&snap.id);
        let rng = self.settings.time_range;
        let (r_tok, r_unc, r_cache, r_lbl, r_cost) = snap.range_metrics(rng);

        let hdr_resp = egui::Frame::NONE
            .fill(if self.focused_provider == snap.id { pal.bg_elevated } else { Color32::TRANSPARENT })
            .corner_radius(CornerRadius::same(RADIUS_CONTROL))
            .inner_margin(Margin::symmetric(5, 4))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(meta.display_name).strong().size(13.5).color(pal.text_primary));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (ic_r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                        paint_provider_glyph(ui.painter(), snap.id, ic_r.center(), 7.0, pal.text_secondary);
                    });
                });
                ui.horizontal(|ui| {
                    let st_txt = if snap.is_active { "Active now · Live logs" } else { "Active today · Local logs" };
                    ui.label(
                        RichText::new(st_txt)
                            .size(10.0)
                            .color(if snap.is_active { pal.status_live } else { pal.text_muted }),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        egui::Frame::NONE
                            .fill(pal.bg_pill)
                            .corner_radius(CornerRadius::same(RADIUS_CONTROL))
                            .inner_margin(Margin::symmetric(6, 2))
                            .show(ui, |ui| {
                                ui.label(RichText::new(&snap.plan_label).size(9.5).color(pal.text_secondary));
                            });
                    });
                });
            })
            .response
            .interact(Sense::click());

        if let Some(w) = snap.window_for_range(rng) {
            let pace = w.pace();
            ui.horizontal(|ui| {
                ui.add_space(4.0);
                ui.add_sized(
                    Vec2::new(58.0, 14.0),
                    egui::Label::new(RichText::new(&w.label).size(10.5).color(pal.text_primary)),
                );
                let bar_w = (ui.available_width() - 96.0).max(56.0);
                draw_pill_progress_with_pace(
                    ui,
                    pal,
                    w.left_percent(),
                    pace.projected,
                    pace.elapsed_percent,
                    bar_w,
                    6.0,
                );
                ui.add_sized(
                    Vec2::new(32.0, 14.0),
                    egui::Label::new(
                        RichText::new(format!("{:.0}%", w.left_percent()))
                            .size(10.5)
                            .color(pal.text_secondary),
                    ),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format_compact_duration(w.remaining_seconds))
                            .size(10.0)
                            .color(pal.text_muted),
                    );
                });
            });
        }

        // Real token breakdown for the active range
        ui.horizontal(|ui| {
            ui.add_space(4.0);
            ui.label(RichText::new(format!("{} Logs", r_lbl)).size(10.5).color(pal.text_primary));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let txt = if r_tok == 0 {
                    "0".into()
                } else {
                    format!("{} ({} new · {:.0}% cache)", format_tokens(r_tok), format_tokens(r_unc), r_cache)
                };
                ui.label(RichText::new(txt).size(9.5).color(pal.text_secondary));
            });
        });

        ui.horizontal(|ui| {
            ui.add_space(4.0);
            ui.label(RichText::new(format!("{} Total", r_lbl)).size(10.5).color(pal.text_primary));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{} tokens · {}", format_tokens(r_tok), format_cost(r_cost)))
                        .size(10.0)
                        .color(pal.text_muted),
                );
            });
        });

        if expanded && !snap.tokens.models.is_empty() {
            ui.add_space(4.0);
            egui::Frame::NONE
                .fill(pal.bg_elevated)
                .stroke(Stroke::new(1.0_f32, pal.border_outer))
                .corner_radius(CornerRadius::same(RADIUS_PANEL))
                .inner_margin(Margin::symmetric(9, 6))
                .show(ui, |ui| {
                    ui.label(RichText::new("TOP MODELS").size(9.0).strong().color(pal.text_muted));
                    for m in snap.tokens.models.iter().take(3) {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&m.model).size(10.0).color(pal.text_primary));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(format!("{} · {}", format_tokens(m.tokens), format_cost(m.cost_usd)))
                                        .size(10.0)
                                        .color(pal.text_muted),
                                );
                            });
                        });
                    }
                });
        }

        hdr_resp.clicked()
    }

    fn render_settings_view(&mut self, ui: &mut Ui, pal: &ThemePalette) {
        egui::Frame::NONE
            .fill(pal.bg_elevated)
            .stroke(Stroke::new(1.0_f32, pal.border_outer))
            .corner_radius(CornerRadius::same(RADIUS_PANEL))
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                let mut sub = self.settings_tab;
                if draw_segmented_control(
                    ui,
                    pal,
                    &[
                        ("General", SettingsSubTab::General),
                        ("Theme", SettingsSubTab::Theme),
                        ("Providers", SettingsSubTab::Providers),
                    ],
                    &mut sub,
                    28.0,
                    Some(pal.bg_root),
                ) {
                    self.settings_tab = sub;
                }

                ui.add_space(10.0);

                match self.settings_tab {
                    SettingsSubTab::General => self.render_settings_general(ui, pal),
                    SettingsSubTab::Theme => self.render_settings_theme(ui, pal),
                    SettingsSubTab::Providers => self.render_settings_providers(ui, pal),
                }

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new("Sync Now").size(10.5).color(pal.text_secondary))
                                .fill(pal.bg_pill)
                                .corner_radius(CornerRadius::same(RADIUS_CONTROL))
                                .min_size(Vec2::new(68.0, 24.0)),
                        )
                        .clicked()
                    {
                        self.trigger_refresh(Some(ui.ctx().clone()));
                    }

                    if ui
                        .add(
                            egui::Button::new(RichText::new("Quit").size(10.5).color(pal.status_crit))
                                .fill(blend_srgb(pal.bg_elevated, pal.status_crit, 0.14))
                                .corner_radius(CornerRadius::same(RADIUS_CONTROL))
                                .min_size(Vec2::new(48.0, 24.0)),
                        )
                        .on_hover_text("Exit Quota Watch for AI and close the taskbar bar (Ctrl+Q)")
                        .clicked()
                    {
                        self.request_quit = true;
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(RichText::new("Done").strong().size(10.5).color(pal.accent_fg))
                                    .fill(pal.accent)
                                    .corner_radius(CornerRadius::same(RADIUS_CONTROL))
                                    .min_size(Vec2::new(62.0, 24.0)),
                            )
                            .clicked()
                        {
                            self.settings_open = false;
                            self.save_settings();
                        }
                    });
                });
            });
    }

    fn render_settings_general(&mut self, ui: &mut Ui, pal: &ThemePalette) {
        ui.label(RichText::new("STATUS DISPLAY STYLE").size(9.5).strong().color(pal.text_muted));
        ui.add_space(3.0);
        let mut style_changed = false;
        let row1 = [
            ("Percent", StatusDisplayStyle::Percent),
            ("Ring", StatusDisplayStyle::Ring),
            ("Bar", StatusDisplayStyle::Bar),
        ];
        let row2 = [
            ("Dots", StatusDisplayStyle::Dots),
            ("% + Pace", StatusDisplayStyle::PercentPace),
            ("% + Reset", StatusDisplayStyle::PercentReset),
        ];
        for row in [row1, row2] {
            let full_w = ui.available_width();
            let gap = 4.0_f32;
            let btn_w = ((full_w - gap * 2.0) / 3.0).max(50.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (lbl, opt) in row {
                    let active = self.settings.status_display_style == opt;
                    let fill = if active { pal.accent } else { pal.bg_root };
                    let txt_col = if active { pal.accent_fg } else { pal.text_secondary };
                    let resp = ui.add(
                        egui::Button::new(RichText::new(lbl).size(10.5).strong().color(txt_col))
                            .fill(fill)
                            .stroke(Stroke::new(
                                1.0_f32,
                                if active { pal.accent } else { pal.border_outer },
                            ))
                            .corner_radius(CornerRadius::same(RADIUS_CONTROL))
                            .min_size(Vec2::new(btn_w, 24.0)),
                    );
                    if resp.clicked() && !active {
                        self.settings.status_display_style = opt;
                        style_changed = true;
                    }
                }
            });
            ui.add_space(4.0);
        }

        ui.add_space(4.0);
        ui.label(RichText::new("WINDOWS SHOWN").size(9.5).strong().color(pal.text_muted));
        ui.add_space(3.0);
        let mut scope = self.settings.window_scope;
        if draw_segmented_control(
            ui,
            pal,
            &[
                ("Active Tab", TaskbarWindowScope::ActiveTab),
                ("5h + 7d", TaskbarWindowScope::Both5h7d),
                ("5h + 7d + Pool", TaskbarWindowScope::BothWithPool),
            ],
            &mut scope,
            26.0,
            Some(pal.bg_root),
        ) {
            self.settings.window_scope = scope;
            style_changed = true;
        }

        ui.add_space(6.0);
        ui.label(RichText::new("PERCENTAGE MODE").size(9.5).strong().color(pal.text_muted));
        ui.add_space(3.0);
        let mut show_rem = self.settings.show_remaining_percent;
        if draw_segmented_control(
            ui,
            pal,
            &[("Remaining (% left)", true), ("Used (% used)", false)],
            &mut show_rem,
            26.0,
            Some(pal.bg_root),
        ) {
            self.settings.show_remaining_percent = show_rem;
            style_changed = true;
        }
        if style_changed {
            self.last_taskbar_sync_secs = -10.0;
            self.save_settings();
        }

        ui.add_space(5.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Live preview").size(10.0).color(pal.text_muted));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let _ = draw_taskbar_pill_strip(ui, pal, &self.providers, &self.settings, 26.0);
            });
        });

        ui.add_space(8.0);
        ui.label(RichText::new("REFRESH INTERVAL").size(9.5).strong().color(pal.text_muted));
        ui.add_space(3.0);
        let mut interval = self.settings.refresh_interval_sec;
        if draw_segmented_control(
            ui,
            pal,
            &[("10s", 10), ("15s", 15), ("30s", 30), ("60s", 60)],
            &mut interval,
            26.0,
            Some(pal.bg_root),
        ) {
            self.settings.refresh_interval_sec = interval;
            self.save_settings();
        }

        ui.add_space(8.0);
        let mut changed = false;
        let mut rescan = false;

        ui.horizontal(|ui| {
            ui.label(RichText::new("Active in 24h only (auto-disable unused)").size(10.5).color(pal.text_primary));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if draw_toggle_switch(ui, pal, &mut self.settings.active_in_day_only) {
                    changed = true;
                    rescan = true;
                }
            });
        });
        ui.add_space(3.0);

        for (lbl, flag) in [
            ("Live Windows Taskbar Bar", &mut self.settings.show_taskbar_preview),
            ("Pin window on top", &mut self.settings.pinned_window),
            ("Compact flyout only", &mut self.settings.compact_flyout_only),
            ("Threshold alerts (70% / 90%)", &mut self.settings.notifications_enabled),
            ("Under-use weekly nudge", &mut self.settings.notify_on_under_use),
            ("Week starts on Monday", &mut self.settings.week_starts_on_monday),
        ] {
            ui.horizontal(|ui| {
                ui.label(RichText::new(lbl).size(10.5).color(pal.text_primary));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    changed |= draw_toggle_switch(ui, pal, flag);
                });
            });
            ui.add_space(3.0);
        }
        if rescan {
            let _ = scan_local_logs_and_apply(&mut self.providers, &mut self.settings);
        }
        if changed {
            self.save_settings();
        }
    }

    fn render_settings_theme(&mut self, ui: &mut Ui, pal: &ThemePalette) {
        ui.label(RichText::new("APP THEME STYLE").size(9.5).strong().color(pal.text_muted));
        ui.add_space(3.0);
        let mut style = self.settings.bar_theme;
        if draw_segmented_control(
            ui,
            pal,
            &[
                (BarThemeStyle::Transparent.label(), BarThemeStyle::Transparent),
                (BarThemeStyle::Glass.label(), BarThemeStyle::Glass),
                (BarThemeStyle::Color.label(), BarThemeStyle::Color),
            ],
            &mut style,
            26.0,
            Some(pal.bg_root),
        ) {
            self.settings.bar_theme = style;
            self.save_settings();
        }

        ui.add_space(8.0);
        ui.label(RichText::new("COLOR & TINT").size(9.5).strong().color(pal.text_muted));
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            for (name, hex) in THEME_SWATCHES {
                let selected = self.settings.bar_color.eq_ignore_ascii_case(hex);
                let (r, resp) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
                ui.painter().rect_filled(r, CornerRadius::same(RADIUS_CONTROL), parse_hex(hex));
                ui.painter().rect_stroke(
                    r,
                    CornerRadius::same(RADIUS_CONTROL),
                    Stroke::new(if selected { 2.0_f32 } else { 1.0_f32 }, if selected { pal.focus_ring } else { pal.border_outer }),
                    egui::StrokeKind::Inside,
                );
                if resp.on_hover_text(name).clicked() {
                    self.settings.bar_color = hex.to_string();
                    if self.settings.bar_theme == BarThemeStyle::Transparent {
                        self.settings.bar_theme = BarThemeStyle::Color;
                    }
                    self.save_settings();
                }
            }
        });

        ui.add_space(8.0);
        ui.label(RichText::new(format!("Opacity ({:.0}%)", self.settings.bar_opacity * 100.0)).size(10.5).color(pal.text_secondary));
        if ui
            .add(egui::Slider::new(&mut self.settings.bar_opacity, 0.55..=1.0).step_by(0.05).show_value(false))
            .changed()
        {
            self.save_settings();
        }
    }

    fn render_settings_providers(&mut self, ui: &mut Ui, pal: &ThemePalette) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Search:").size(10.5).color(pal.text_secondary));
            ui.add_sized(
                Vec2::new(ui.available_width().max(110.0), 22.0),
                egui::TextEdit::singleline(&mut self.provider_search).hint_text("Filter 26 providers..."),
            );
        });
        ui.add_space(6.0);

        let q = self.provider_search.trim().to_lowercase();
        let mut changed = false;

        for meta in ALL_PROVIDERS.iter() {
            if !q.is_empty()
                && !meta.display_name.to_lowercase().contains(&q)
                && !meta.key.contains(&q)
                && !meta.category.to_lowercase().contains(&q)
            {
                continue;
            }
            let active_24h = self
                .providers
                .iter()
                .find(|p| p.id == meta.id)
                .map(|p| p.active_in_day)
                .unwrap_or(false);
            let mut enabled = self.settings.is_enabled(meta.id);
            let pinned = self.settings.is_pinned(meta.id);

            ui.horizontal(|ui| {
                let (ic_r, _) = ui.allocate_exact_size(Vec2::splat(15.0), Sense::hover());
                paint_provider_glyph(
                    ui.painter(),
                    meta.id,
                    ic_r.center(),
                    6.2,
                    if active_24h { pal.status_live } else if enabled { pal.text_primary } else { pal.text_muted },
                );
                ui.label(
                    RichText::new(meta.display_name)
                        .size(11.0)
                        .color(if enabled { pal.text_primary } else { pal.text_muted }),
                );
                if active_24h {
                    ui.label(RichText::new("24h").size(9.0).strong().color(pal.status_live));
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if draw_toggle_switch(ui, pal, &mut enabled) {
                        self.settings.active_in_day_only = false;
                        self.settings.toggle_enabled(meta.id);
                        changed = true;
                    }
                    let pin_btn = egui::Button::new(
                        RichText::new(if pinned { "Pinned" } else { "Pin" })
                            .size(9.5)
                            .color(if pinned { pal.accent } else { pal.text_muted }),
                    )
                    .fill(if pinned { blend_srgb(pal.bg_elevated, pal.accent, 0.18) } else { pal.bg_pill })
                    .corner_radius(CornerRadius::same(RADIUS_CONTROL))
                    .min_size(Vec2::new(40.0, 18.0));
                    if ui.add(pin_btn).clicked() {
                        self.settings.toggle_pinned(meta.id);
                        changed = true;
                    }
                });
            });
            ui.add_space(2.0);
        }

        if changed {
            self.save_settings();
        }
    }
}

fn settings_file_path() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("HOME"))
        .map(std::path::PathBuf::from)?;
    Some(base.join("QuotaWatch").join("settings_v4.json"))
}

pub fn initial_compact_mode() -> bool {
    load_settings_from_disk()
        .map(|s| s.compact_flyout_only)
        .unwrap_or(false)
}

fn load_settings_from_disk() -> Option<AppSettings> {
    let path = settings_file_path()?;
    let txt = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&txt).ok()
}
