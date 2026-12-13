use std::f32::consts::TAU;

use egui::{
    Align2, Color32, CornerRadius, FontId, Margin, Painter, Pos2, Rect, Sense, Shape, Stroke, Ui,
    Vec2,
};

use crate::models::{
    format_compact_duration, format_tokens, AppSettings, DailyChartMode, MainTab, ProviderId,
    ProviderState, StatusDisplayStyle, TaskbarWindowScope, TimeRange, UsualCardTab,
    WeeklyComparisonData,
};
use crate::theme::{blend_srgb, ThemePalette, RADIUS_BAR, RADIUS_CONTROL, RADIUS_PANEL};

fn with_alpha_mesh(c: Color32, alpha: f32) -> Color32 {
    let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

/// Crisp monochrome geometric provider icons.
pub fn paint_provider_glyph(
    painter: &Painter,
    id: ProviderId,
    center: Pos2,
    r: f32,
    color: Color32,
) {
    let lw = (r * 0.22).max(1.3);
    match id {
        ProviderId::Claude => {
            for i in 0..8 {
                let ang = ((i as f32) * 45.0 + 12.0).to_radians();
                let inner = r * 0.22;
                let outer = r * if i % 2 == 0 { 0.96 } else { 0.76 };
                let p0 = center + Vec2::new(ang.cos() * inner, ang.sin() * inner);
                let p1 = center + Vec2::new(ang.cos() * outer, ang.sin() * outer);
                painter.line_segment([p0, p1], Stroke::new((r * 0.20).max(1.2), color));
            }
            painter.circle_filled(center, r * 0.24, color);
        }
        ProviderId::Codex | ProviderId::OpenAiApi => {
            let pet_r = r * 0.42;
            let orbit = r * 0.42;
            for i in 0..6 {
                let ang = ((i as f32) * 60.0 - 90.0).to_radians();
                let pc = center + Vec2::new(ang.cos() * orbit, ang.sin() * orbit);
                painter.circle_stroke(pc, pet_r, Stroke::new((r * 0.16).max(1.1), color));
            }
        }
        ProviderId::Antigravity => {
            let top = center + Vec2::new(0.0, -r * 0.88);
            let bl = center + Vec2::new(-r * 0.78, r * 0.78);
            let br = center + Vec2::new(r * 0.78, r * 0.78);
            let mid = center + Vec2::new(0.0, r * 0.12);
            painter.line_segment([bl, top], Stroke::new(lw * 1.15, color));
            painter.line_segment([top, br], Stroke::new(lw * 1.15, color));
            painter.line_segment([bl + Vec2::new(r * 0.28, -r * 0.22), mid], Stroke::new(lw, color));
            painter.line_segment([br + Vec2::new(-r * 0.28, -r * 0.22), mid], Stroke::new(lw, color));
        }
        ProviderId::Gemini => {
            let pts = vec![
                center + Vec2::new(0.0, -r * 0.94),
                center + Vec2::new(r * 0.26, -r * 0.26),
                center + Vec2::new(r * 0.94, 0.0),
                center + Vec2::new(r * 0.26, r * 0.26),
                center + Vec2::new(0.0, r * 0.94),
                center + Vec2::new(-r * 0.26, r * 0.26),
                center + Vec2::new(-r * 0.94, 0.0),
                center + Vec2::new(-r * 0.26, -r * 0.26),
            ];
            painter.add(Shape::convex_polygon(
                vec![pts[0], pts[1], pts[3], pts[4], pts[5], pts[7]],
                color,
                Stroke::NONE,
            ));
            painter.add(Shape::convex_polygon(
                vec![pts[1], pts[2], pts[3], pts[5], pts[6], pts[7]],
                color,
                Stroke::NONE,
            ));
        }
        ProviderId::Cursor => {
            let mut hex = Vec::with_capacity(6);
            for i in 0..6 {
                let ang = ((i as f32) * 60.0 - 90.0).to_radians();
                hex.push(center + Vec2::new(ang.cos() * r * 0.86, ang.sin() * r * 0.86));
            }
            for i in 0..6 {
                painter.line_segment([hex[i], hex[(i + 1) % 6]], Stroke::new(lw, color));
            }
            painter.line_segment([center, hex[0]], Stroke::new(lw * 0.9, color));
            painter.line_segment([center, hex[2]], Stroke::new(lw * 0.9, color));
            painter.line_segment([center, hex[4]], Stroke::new(lw * 0.9, color));
        }
        ProviderId::Copilot => {
            let vr = Rect::from_center_size(center, Vec2::new(r * 1.76, r * 1.04));
            painter.rect_stroke(
                vr,
                CornerRadius::same((r * 0.42).round() as u8),
                Stroke::new(lw, color),
                egui::StrokeKind::Middle,
            );
            painter.line_segment(
                [
                    center + Vec2::new(-r * 0.30, -r * 0.14),
                    center + Vec2::new(-r * 0.30, r * 0.18),
                ],
                Stroke::new(lw, color),
            );
            painter.line_segment(
                [
                    center + Vec2::new(r * 0.30, -r * 0.14),
                    center + Vec2::new(r * 0.30, r * 0.18),
                ],
                Stroke::new(lw, color),
            );
        }
        ProviderId::OpenCode => {
            let outer = Rect::from_center_size(center, Vec2::splat(r * 1.62));
            painter.rect_stroke(
                outer,
                CornerRadius::same((r * 0.28).round() as u8),
                Stroke::new(lw, color),
                egui::StrokeKind::Middle,
            );
            let inner = Rect::from_center_size(center, Vec2::splat(r * 0.68));
            painter.rect_filled(inner, CornerRadius::same(1), color);
        }
        _ => {
            let meta = crate::models::provider_meta(id);
            let txt = &meta.prefix[..2.min(meta.prefix.len())];
            painter.circle_stroke(center, r * 0.86, Stroke::new(lw, color));
            painter.text(
                center,
                Align2::CENTER_CENTER,
                txt,
                FontId::proportional((r * 0.88).max(7.0)),
                color,
            );
        }
    }
}

/// Circular remaining-quota ring gauge.
pub fn draw_ring_badge(
    ui: &mut Ui,
    pal: &ThemePalette,
    id: ProviderId,
    left_percent: f64,
    size: f32,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let painter = ui.painter_at(rect);
    let center = rect.center();
    let radius = size * 0.43;
    let ring_w = 3.0_f32;

    painter.circle_stroke(center, radius, Stroke::new(ring_w, pal.border_outer));

    let pct = left_percent.clamp(0.0, 100.0) as f32;
    if pct > 0.0 {
        let span = ((pct / 100.0) * TAU).max(0.14);
        let col = pal.remaining_color(left_percent, false);
        let steps = ((span / TAU) * 44.0).ceil().max(6.0) as usize;
        let start_ang = -std::f32::consts::FRAC_PI_2;
        let mut pts = Vec::with_capacity(steps + 1);
        for i in 0..=steps {
            let a = start_ang + span * (i as f32 / steps as f32);
            pts.push(center + Vec2::new(a.cos() * radius, a.sin() * radius));
        }
        painter.add(Shape::line(pts, Stroke::new(ring_w, col)));
    }

    paint_provider_glyph(&painter, id, center, size * 0.23, pal.text_primary);
}

/// Crisp 6px rounded remaining-quota pill bar with optional projected shadow & even-pace tick.
pub fn draw_pill_progress_with_pace(
    ui: &mut Ui,
    pal: &ThemePalette,
    left_percent: f64,
    projected_used: Option<f64>,
    elapsed_pct: f64,
    width: f32,
    height: f32,
) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height + 6.0), Sense::hover());
    let painter = ui.painter_at(rect);
    let bar_rect = Rect::from_min_size(
        Pos2::new(rect.left(), rect.center().y - height * 0.5),
        Vec2::new(rect.width(), height),
    );
    let r = CornerRadius::same(RADIUS_BAR);
    painter.rect_filled(bar_rect, r, pal.border_outer);

    let left = left_percent.clamp(0.0, 100.0);
    let col = pal.remaining_color(left, false);

    // Remaining mode fill: pale = current left, solid = projected left by reset
    if left > 0.0 {
        let cur_w = (bar_rect.width() * (left as f32 / 100.0)).max(height + 1.0);
        if let Some(proj_used) = projected_used {
            let proj_left = (100.0 - proj_used.min(100.0)).clamp(0.0, left);
            // Pale full current remaining
            painter.rect_filled(
                Rect::from_min_size(bar_rect.min, Vec2::new(cur_w.min(bar_rect.width()), height)),
                r,
                blend_srgb(pal.bg_elevated, col, 0.36),
            );
            // Solid projected remaining at reset
            if proj_left > 0.5 {
                let solid_w = (bar_rect.width() * (proj_left as f32 / 100.0)).max(height);
                painter.rect_filled(
                    Rect::from_min_size(bar_rect.min, Vec2::new(solid_w.min(bar_rect.width()), height)),
                    r,
                    col,
                );
            }
        } else {
            painter.rect_filled(
                Rect::from_min_size(bar_rect.min, Vec2::new(cur_w.min(bar_rect.width()), height)),
                r,
                col,
            );
        }
    }

    // Vertical even-pace tick (remaining even pace = 100 - elapsed)
    let tick_frac = ((100.0 - elapsed_pct) / 100.0).clamp(0.03, 0.97) as f32;
    let tx = bar_rect.left() + bar_rect.width() * tick_frac;
    painter.line_segment(
        [Pos2::new(tx, bar_rect.top() - 2.0), Pos2::new(tx, bar_rect.bottom() + 2.0)],
        Stroke::new(1.4_f32, pal.text_secondary),
    );

    if resp.hovered() {
        resp.on_hover_ui(|ui| {
            ui.label(format!("{:.0}% remaining · {:.0}% of window elapsed", left, elapsed_pct));
            ui.small("Solid: projected left at reset · Pale: current left · Tick: even pace.");
        });
    }
}

/// Seamless N-option segmented control (`RADIUS_PANEL = 8` outer, `RADIUS_CONTROL = 6` active thumb).
pub fn draw_segmented_control<T: Copy + PartialEq>(
    ui: &mut Ui,
    pal: &ThemePalette,
    options: &[(&str, T)],
    active: &mut T,
    height: f32,
    outer_fill: Option<Color32>,
) -> bool {
    let width = ui.available_width().max(110.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let painter = ui.painter_at(rect);

    let bg = outer_fill.unwrap_or(pal.bg_pill);
    painter.rect_filled(rect, CornerRadius::same(RADIUS_PANEL), bg);

    let n = options.len().max(1);
    let inset = 2.5_f32;
    let seg_w = (rect.width() - inset * 2.0) / n as f32;
    let font_sz = if n <= 2 {
        11.5
    } else if n == 3 {
        11.0
    } else {
        10.5
    };

    let mut changed = false;
    let hover_idx = resp.hover_pos().and_then(|hp| {
        if rect.contains(hp) {
            Some((((hp.x - rect.left() - inset) / seg_w).floor() as isize).clamp(0, n as isize - 1) as usize)
        } else {
            None
        }
    });

    if resp.clicked() {
        if let Some(idx) = hover_idx {
            let picked = options[idx].1;
            if *active != picked {
                *active = picked;
                changed = true;
            }
        }
    }

    for (idx, &(label, val)) in options.iter().enumerate() {
        let x0 = rect.left() + inset + idx as f32 * seg_w;
        let seg_rect = Rect::from_min_size(
            Pos2::new(x0, rect.top() + inset),
            Vec2::new(seg_w, rect.height() - inset * 2.0),
        );
        let is_act = *active == val;
        if is_act {
            painter.rect_filled(seg_rect, CornerRadius::same(RADIUS_CONTROL), pal.bg_pill_active);
        } else if hover_idx == Some(idx) {
            painter.rect_filled(
                seg_rect,
                CornerRadius::same(RADIUS_CONTROL),
                blend_srgb(bg, pal.bg_hover, 0.55),
            );
        }

        let col = if is_act {
            pal.text_primary
        } else {
            pal.text_secondary
        };
        painter.text(
            seg_rect.center(),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(font_sz),
            col,
        );
    }

    changed
}

/// Modern pill toggle switch.
pub fn draw_toggle_switch(ui: &mut Ui, pal: &ThemePalette, on: &mut bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(34.0, 18.0), Sense::click());
    let mut changed = false;
    if resp.clicked() {
        *on = !*on;
        changed = true;
    }
    let painter = ui.painter_at(rect);
    let track_col = if *on { pal.accent } else { pal.bg_pill };
    painter.rect_filled(rect, CornerRadius::same(9), track_col);
    if !*on {
        painter.rect_stroke(
            rect,
            CornerRadius::same(9),
            Stroke::new(1.0_f32, pal.border_outer),
            egui::StrokeKind::Inside,
        );
    }
    let knob_x = if *on {
        rect.right() - 9.0
    } else {
        rect.left() + 9.0
    };
    let knob_col = if *on { pal.accent_fg } else { pal.text_secondary };
    painter.circle_filled(Pos2::new(knob_x, rect.center().y), 6.5, knob_col);
    changed
}

/// Circular footer icon button.
pub fn draw_circle_icon_button(
    ui: &mut Ui,
    pal: &ThemePalette,
    kind: &str,
    active: bool,
    tooltip: &str,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
    let hovered = resp.hovered();
    let painter = ui.painter_at(rect);

    let bg = if active {
        blend_srgb(pal.bg_root, pal.accent, 0.24)
    } else if hovered {
        pal.bg_hover
    } else {
        pal.bg_pill
    };
    painter.circle_filled(rect.center(), 12.5, bg);
    if active {
        painter.circle_stroke(rect.center(), 12.0, Stroke::new(1.2_f32, pal.accent));
    }

    let fg = if active {
        pal.accent
    } else if hovered {
        pal.text_primary
    } else {
        pal.text_secondary
    };
    let c = rect.center();
    match kind {
        "pin" => {
            painter.line_segment([c + Vec2::new(-3.5, -3.5), c + Vec2::new(3.5, -3.5)], Stroke::new(1.5_f32, fg));
            painter.line_segment([c + Vec2::new(-2.0, -3.5), c + Vec2::new(-2.5, 1.0)], Stroke::new(1.3_f32, fg));
            painter.line_segment([c + Vec2::new(2.0, -3.5), c + Vec2::new(2.5, 1.0)], Stroke::new(1.3_f32, fg));
            painter.line_segment([c + Vec2::new(-4.0, 1.0), c + Vec2::new(4.0, 1.0)], Stroke::new(1.5_f32, fg));
            painter.line_segment([c + Vec2::new(0.0, 1.0), c + Vec2::new(0.0, 5.5)], Stroke::new(1.5_f32, fg));
        }
        "more" => {
            for dx in [-4.5_f32, 0.0, 4.5] {
                painter.circle_filled(c + Vec2::new(dx, 0.0), 1.45, fg);
            }
        }
        "panel" => {
            let r = Rect::from_center_size(c, Vec2::new(12.0, 10.0));
            painter.rect_stroke(r, CornerRadius::same(2), Stroke::new(1.3_f32, fg), egui::StrokeKind::Middle);
            painter.line_segment(
                [Pos2::new(c.x - 1.5, r.top() + 1.0), Pos2::new(c.x - 1.5, r.bottom() - 1.0)],
                Stroke::new(1.3_f32, fg),
            );
        }
        _ => {
            let r = Rect::from_center_size(c, Vec2::new(12.0, 7.0));
            painter.rect_stroke(r, CornerRadius::same(2), Stroke::new(1.4_f32, fg), egui::StrokeKind::Middle);
            painter.line_segment([c + Vec2::new(-3.0, 0.0), c + Vec2::new(3.0, 0.0)], Stroke::new(1.4_f32, fg));
        }
    }

    resp.on_hover_text(tooltip).clicked()
}

/// Data model for a single provider pill rendered in the Windows 11 taskbar strip.
#[derive(Debug, Clone)]
pub struct TaskbarPillItem {
    pub id: ProviderId,
    pub is_pool: bool,
    pub is_active: bool,
    pub label: String,
    pub secondary_label: Option<String>,
    pub secondary_color: Color32,
    pub extra: Option<String>,
    pub left_percent: f64,
    pub used_percent: f64,
    pub elapsed_percent: f64,
    pub secondary_left_percent: Option<f64>,
    pub secondary_used_percent: Option<f64>,
    pub secondary_elapsed_percent: Option<f64>,
    pub color: Color32,
    pub extra_color: Color32,
}

fn format_pct_val(left: f64, used: f64, show_remaining: bool, suffix: &str) -> String {
    let pct = if show_remaining { left } else { used }.clamp(0.0, 100.0);
    format!("{:.0}{}", pct, suffix)
}

pub fn collect_taskbar_pill_items(
    pal: &ThemePalette,
    providers: &[ProviderState],
    settings: &AppSettings,
) -> Vec<TaskbarPillItem> {
    let active_list: Vec<&ProviderState> = providers
        .iter()
        .filter(|p| settings.is_enabled(p.id) && (!settings.active_in_day_only || p.active_in_day))
        .take(4)
        .collect();

    let dual_mode = settings.window_scope != TaskbarWindowScope::ActiveTab
        && settings.active_tab == MainTab::Limit;

    let mut out = Vec::new();

    if settings.window_scope == TaskbarWindowScope::BothWithPool && !active_list.is_empty() {
        let avg_left_5h: f64 = active_list
            .iter()
            .filter_map(|p| p.window_5h().map(|w| w.left_percent()))
            .sum::<f64>()
            / active_list.len().max(1) as f64;
        let avg_left_7d: f64 = active_list
            .iter()
            .filter_map(|p| p.window_weekly().map(|w| w.left_percent()))
            .sum::<f64>()
            / active_list.len().max(1) as f64;
        let avg_used_5h = (100.0 - avg_left_5h).clamp(0.0, 100.0);
        let avg_used_7d = (100.0 - avg_left_7d).clamp(0.0, 100.0);
        out.push(TaskbarPillItem {
            id: ProviderId::Antigravity,
            is_pool: true,
            is_active: true,
            label: format_pct_val(avg_left_5h, avg_used_5h, settings.show_remaining_percent, "%"),
            secondary_label: None,
            secondary_color: pal.remaining_color(avg_left_7d, true),
            extra: None,
            left_percent: avg_left_5h,
            used_percent: avg_used_5h,
            elapsed_percent: 0.0,
            secondary_left_percent: Some(avg_left_7d),
            secondary_used_percent: Some(avg_used_7d),
            secondary_elapsed_percent: None,
            color: pal.remaining_color(avg_left_5h, true),
            extra_color: pal.bar_text_sub,
        });
    }

    for prov in active_list {
        let primary_win = if dual_mode {
            prov.window_5h().or_else(|| prov.window_for_range(settings.time_range))
        } else {
            prov.window_for_range(settings.time_range)
        };
        let secondary_win = if dual_mode {
            prov.window_weekly()
        } else {
            None
        };

        let left_percent = primary_win.map(|win| win.left_percent()).unwrap_or(100.0);
        let used_percent = primary_win.map(|win| win.used_percent).unwrap_or(0.0);
        let elapsed_percent = primary_win.map(|win| win.elapsed_percent()).unwrap_or(0.0);

        let (label, secondary_label, secondary_color, secondary_left, secondary_used, secondary_elapsed) =
            if settings.active_tab == MainTab::Usage
                || (!dual_mode && settings.time_range == TimeRange::All)
            {
                let (tok, _, _, _, _) = prov.range_metrics(settings.time_range);
                (format_tokens(tok), None, pal.bar_text_sub, None, None, None)
            } else if let Some(w7) = secondary_win {
                let l7 = w7.left_percent();
                let u7 = w7.used_percent;
                (
                    format_pct_val(left_percent, used_percent, settings.show_remaining_percent, ""),
                    Some(format_pct_val(l7, u7, settings.show_remaining_percent, "%")),
                    pal.remaining_color(l7, true),
                    Some(l7),
                    Some(u7),
                    Some(w7.elapsed_percent()),
                )
            } else {
                (
                    format_pct_val(left_percent, used_percent, settings.show_remaining_percent, "%"),
                    None,
                    pal.bar_text_sub,
                    None,
                    None,
                    None,
                )
            };

        let color = if settings.active_tab == MainTab::Limit
            && (dual_mode || settings.time_range != TimeRange::All)
        {
            pal.remaining_color(left_percent, true)
        } else {
            pal.bar_text_primary
        };

        let (extra, extra_color) = match settings.status_display_style {
            StatusDisplayStyle::PercentPace => {
                if let Some(win) = primary_win {
                    let delta = win.pace().delta;
                    let txt = if delta >= 0.0 {
                        format!("+{:.0}%", delta)
                    } else {
                        format!("{:.0}%", delta)
                    };
                    let col = if delta >= 10.0 {
                        pal.bar_status_crit
                    } else if delta > 1.0 {
                        pal.bar_status_warn
                    } else {
                        pal.bar_status_healthy
                    };
                    (Some(txt), col)
                } else {
                    (None, pal.bar_text_sub)
                }
            }
            StatusDisplayStyle::PercentReset => {
                if let Some(win) = primary_win {
                    (
                        Some(format_compact_duration(win.remaining_seconds)),
                        pal.bar_text_sub,
                    )
                } else {
                    (None, pal.bar_text_sub)
                }
            }
            _ => (None, pal.bar_text_sub),
        };

        out.push(TaskbarPillItem {
            id: prov.id,
            is_pool: false,
            is_active: prov.is_active,
            label,
            secondary_label,
            secondary_color,
            extra,
            left_percent,
            used_percent,
            elapsed_percent,
            secondary_left_percent: secondary_left,
            secondary_used_percent: secondary_used,
            secondary_elapsed_percent: secondary_elapsed,
            color,
            extra_color,
        });
    }

    out
}

/// Computes the exact tight size of the taskbar pill strip for the currently visible tools and active style.
pub fn measure_taskbar_pill_size(
    ctx: &egui::Context,
    providers: &[ProviderState],
    settings: &AppSettings,
    height: f32,
) -> Vec2 {
    let dummy_pal = ThemePalette::resolve(settings.bar_theme, &settings.bar_color);
    let items = collect_taskbar_pill_items(&dummy_pal, providers, settings);

    let pad_x = 10.0_f32;
    let div_total = 17.0_f32;
    let font_id = FontId::proportional(11.5);
    let sub_font_id = FontId::proportional(10.0);
    let pool_font_id = FontId::proportional(9.5);
    let style = settings.status_display_style;

    let inner_w: f32 = ctx.fonts(|fonts| {
        if items.is_empty() {
            return fonts
                .layout_no_wrap("Idle".to_string(), FontId::proportional(10.5), Color32::WHITE)
                .size()
                .x;
        }
        let mut total = 0.0_f32;
        for (i, it) in items.iter().enumerate() {
            if i > 0 {
                total += div_total;
            }
            let tw_main = fonts
                .layout_no_wrap(it.label.clone(), font_id.clone(), Color32::WHITE)
                .size()
                .x;
            let tw_sec = it
                .secondary_label
                .as_ref()
                .map(|s| {
                    let slash = fonts
                        .layout_no_wrap("/".to_string(), sub_font_id.clone(), Color32::WHITE)
                        .size()
                        .x;
                    let sw = fonts
                        .layout_no_wrap(s.clone(), font_id.clone(), Color32::WHITE)
                        .size()
                        .x;
                    1.0 + slash + 1.0 + sw
                })
                .unwrap_or(0.0);
            let tw = tw_main + tw_sec;

            if it.is_pool {
                let pw = fonts
                    .layout_no_wrap("ALL".to_string(), pool_font_id.clone(), Color32::WHITE)
                    .size()
                    .x;
                total += pw + 4.0 + tw;
                continue;
            }

            match style {
                StatusDisplayStyle::Percent => {
                    total += 14.0 + 5.0 + tw;
                }
                StatusDisplayStyle::Ring => {
                    total += 21.0 + 5.0 + tw;
                }
                StatusDisplayStyle::Bar => {
                    total += 14.0 + 5.0 + 30.0 + 5.0 + tw;
                }
                StatusDisplayStyle::Dots => {
                    total += 14.0 + 5.0 + 35.0;
                }
                StatusDisplayStyle::PercentPace | StatusDisplayStyle::PercentReset => {
                    let ew = it
                        .extra
                        .as_ref()
                        .map(|e| {
                            4.0 + fonts
                                .layout_no_wrap(e.clone(), sub_font_id.clone(), Color32::WHITE)
                                .size()
                                .x
                        })
                        .unwrap_or(0.0);
                    total += 14.0 + 5.0 + tw + ew;
                }
            }
        }
        total
    });

    Vec2::new((inner_w + pad_x * 2.0).ceil().max(56.0), height)
}

fn paint_dual_label(
    p: &Painter,
    x: &mut f32,
    cy: f32,
    item: &TaskbarPillItem,
    font_id: &FontId,
    sub_font_id: &FontId,
    pal: &ThemePalette,
) {
    let g1 = p.layout_no_wrap(item.label.clone(), font_id.clone(), item.color);
    let tw1 = g1.size().x;
    let th1 = g1.size().y;
    p.galley(Pos2::new(*x, cy - th1 * 0.5), g1, item.color);
    *x += tw1;

    if let Some(sec) = &item.secondary_label {
        *x += 1.0;
        let gs = p.layout_no_wrap("/".to_string(), sub_font_id.clone(), pal.bar_text_sub);
        let sw = gs.size().x;
        let sh = gs.size().y;
        p.galley(Pos2::new(*x, cy - sh * 0.5), gs, pal.bar_text_sub);
        *x += sw + 1.0;

        let g2 = p.layout_no_wrap(sec.clone(), font_id.clone(), item.secondary_color);
        let tw2 = g2.size().x;
        let th2 = g2.size().y;
        p.galley(Pos2::new(*x, cy - th2 * 0.5), g2, item.secondary_color);
        *x += tw2;
    }
}

pub fn draw_taskbar_pill_items(
    ui: &mut Ui,
    pal: &ThemePalette,
    items: &[TaskbarPillItem],
    style: StatusDisplayStyle,
    show_remaining: bool,
    size: Vec2,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();

    let fill = if resp.hovered() {
        pal.bar_hover_bg
    } else {
        pal.bar_bg
    };
    let stroke_col = if resp.hovered() {
        pal.border_outer
    } else {
        pal.bar_outline
    };

    p.rect_filled(rect, CornerRadius::same(RADIUS_PANEL), fill);
    p.rect_stroke(
        rect,
        CornerRadius::same(RADIUS_PANEL),
        Stroke::new(1.0_f32, stroke_col),
        egui::StrokeKind::Inside,
    );

    let pad_x = 10.0_f32;
    let div_pad = 8.0_f32;
    let cy = rect.center().y;

    if items.is_empty() {
        p.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "Idle",
            FontId::proportional(10.5),
            pal.bar_text_sub,
        );
        return resp;
    }

    let font_id = FontId::proportional(11.5);
    let sub_font_id = FontId::proportional(10.0);
    let pool_font_id = FontId::proportional(9.5);
    let mut x = rect.left() + pad_x;

    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            x += div_pad;
            p.line_segment(
                [Pos2::new(x, cy - 7.5), Pos2::new(x, cy + 7.5)],
                Stroke::new(1.0_f32, pal.bar_divider),
            );
            x += 1.0 + div_pad;
        }

        if item.is_pool {
            let pg = p.layout_no_wrap("ALL".to_string(), pool_font_id.clone(), pal.bar_text_sub);
            let pw = pg.size().x;
            let ph = pg.size().y;
            p.galley(Pos2::new(x, cy - ph * 0.5 + 0.5), pg, pal.bar_text_sub);
            x += pw + 4.0;
            paint_dual_label(p, &mut x, cy, item, &font_id, &sub_font_id, pal);
            continue;
        }

        let fill_pct = if show_remaining {
            item.left_percent
        } else {
            item.used_percent
        }
        .clamp(0.0, 100.0);

        let sec_fill_pct = match (item.secondary_left_percent, item.secondary_used_percent) {
            (Some(l7), Some(u7)) => Some(if show_remaining { l7 } else { u7 }.clamp(0.0, 100.0)),
            _ => None,
        };

        let icon_col = if item.is_active {
            pal.bar_status_live
        } else {
            pal.bar_text_primary
        };

        match style {
            StatusDisplayStyle::Ring => {
                let ring_d = 21.0_f32;
                let center = Pos2::new(x + ring_d * 0.5, cy);
                let paint_arc = |radius: f32, stroke_w: f32, pct: f64, col: Color32| {
                    p.circle_stroke(center, radius, Stroke::new(stroke_w, pal.bar_track));
                    let frac = (pct / 100.0) as f32;
                    if frac > 0.01 {
                        let segs = ((frac * 28.0).ceil() as usize).max(3);
                        let start = -std::f32::consts::FRAC_PI_2;
                        let sweep = frac * TAU;
                        let pts: Vec<Pos2> = (0..=segs)
                            .map(|k| {
                                let a = start + sweep * (k as f32 / segs as f32);
                                Pos2::new(center.x + radius * a.cos(), center.y + radius * a.sin())
                            })
                            .collect();
                        p.add(Shape::line(pts, Stroke::new(stroke_w, col)));
                    }
                };
                if let Some(p7) = sec_fill_pct {
                    // Concentric dual rings: outer = 5h, inner = 7d
                    paint_arc(9.2, 1.8, fill_pct, item.color);
                    paint_arc(6.6, 1.5, p7, item.secondary_color);
                    paint_provider_glyph(p, item.id, center, 3.6, icon_col);
                } else {
                    paint_arc(8.5, 2.0, fill_pct, item.color);
                    paint_provider_glyph(p, item.id, center, 4.4, icon_col);
                }
                x += ring_d + 5.0;
                paint_dual_label(p, &mut x, cy, item, &font_id, &sub_font_id, pal);
            }
            StatusDisplayStyle::Bar => {
                paint_provider_glyph(p, item.id, Pos2::new(x + 7.0, cy), 5.6, icon_col);
                x += 14.0 + 5.0;

                let bw = 30.0_f32;
                let paint_bar = |y_top: f32, bh: f32, pct: f64, elapsed: f64, col: Color32| {
                    let bar_rect = Rect::from_min_size(Pos2::new(x, y_top), Vec2::new(bw, bh));
                    p.rect_filled(bar_rect, CornerRadius::same(RADIUS_BAR), pal.bar_track);
                    let fw = (bw * (pct as f32 / 100.0)).clamp(0.0, bw);
                    if fw > 1.0 {
                        let fill_rect = Rect::from_min_size(bar_rect.min, Vec2::new(fw, bh));
                        p.rect_filled(fill_rect, CornerRadius::same(RADIUS_BAR), col);
                    }
                    if elapsed > 2.0 && elapsed < 98.0 {
                        let pace_frac = if show_remaining {
                            (100.0 - elapsed) as f32 / 100.0
                        } else {
                            elapsed as f32 / 100.0
                        };
                        let px = bar_rect.left() + bw * pace_frac.clamp(0.05, 0.95);
                        p.line_segment(
                            [Pos2::new(px, bar_rect.top() - 0.5), Pos2::new(px, bar_rect.bottom() + 0.5)],
                            Stroke::new(1.0_f32, pal.bar_text_sub),
                        );
                    }
                };

                if let Some(p7) = sec_fill_pct {
                    // Stacked dual bars: top = 5h, bottom = 7d
                    paint_bar(cy - 5.2, 4.0, fill_pct, item.elapsed_percent, item.color);
                    paint_bar(
                        cy + 1.2,
                        4.0,
                        p7,
                        item.secondary_elapsed_percent.unwrap_or(0.0),
                        item.secondary_color,
                    );
                } else {
                    paint_bar(cy - 2.75, 5.5, fill_pct, item.elapsed_percent, item.color);
                }
                x += bw + 5.0;
                paint_dual_label(p, &mut x, cy, item, &font_id, &sub_font_id, pal);
            }
            StatusDisplayStyle::Dots => {
                paint_provider_glyph(p, item.id, Pos2::new(x + 7.0, cy), 5.6, icon_col);
                x += 14.0 + 5.0;

                if let Some(p7) = sec_fill_pct {
                    // Two crisp rows of 5 micro-dots: top = 5h, bottom = 7d
                    let lit5 = ((fill_pct / 100.0) * 5.0).round().clamp(0.0, 5.0) as usize;
                    let lit7 = ((p7 / 100.0) * 5.0).round().clamp(0.0, 5.0) as usize;
                    let dot_r = 2.0_f32;
                    let dot_step = 7.5_f32;
                    for d in 0..5 {
                        let cx = x + 2.5 + d as f32 * dot_step;
                        let c5 = if d < lit5 { item.color } else { pal.bar_track };
                        let c7 = if d < lit7 { item.secondary_color } else { pal.bar_track };
                        p.circle_filled(Pos2::new(cx, cy - 3.6), dot_r, c5);
                        p.circle_filled(Pos2::new(cx, cy + 3.6), dot_r, c7);
                    }
                } else {
                    let lit = ((fill_pct / 100.0) * 5.0).round().clamp(0.0, 5.0) as usize;
                    let dot_r = 2.5_f32;
                    let dot_step = 7.5_f32;
                    for d in 0..5 {
                        let cx = x + dot_r + d as f32 * dot_step;
                        let dc = if d < lit { item.color } else { pal.bar_track };
                        p.circle_filled(Pos2::new(cx, cy), dot_r, dc);
                    }
                }
                x += 35.0;
            }
            StatusDisplayStyle::Percent
            | StatusDisplayStyle::PercentPace
            | StatusDisplayStyle::PercentReset => {
                paint_provider_glyph(p, item.id, Pos2::new(x + 7.0, cy), 5.8, icon_col);
                x += 14.0 + 5.0;
                paint_dual_label(p, &mut x, cy, item, &font_id, &sub_font_id, pal);

                if let Some(extra) = &item.extra {
                    x += 4.0;
                    let eg = p.layout_no_wrap(extra.clone(), sub_font_id.clone(), item.extra_color);
                    let ew = eg.size().x;
                    let eh = eg.size().y;
                    p.galley(Pos2::new(x, cy - eh * 0.5 + 0.5), eg, item.extra_color);
                    x += ew;
                }
            }
        }
    }

    resp
}

/// Paints a tightly fitted taskbar pill strip (no stretched empty border) and returns its response.
pub fn draw_taskbar_pill_strip(
    ui: &mut Ui,
    pal: &ThemePalette,
    providers: &[ProviderState],
    settings: &AppSettings,
    height: f32,
) -> egui::Response {
    let items = collect_taskbar_pill_items(pal, providers, settings);
    let size = measure_taskbar_pill_size(ui.ctx(), providers, settings, height);
    draw_taskbar_pill_items(
        ui,
        pal,
        &items,
        settings.status_display_style,
        settings.show_remaining_percent,
        size,
    )
}

fn draw_dashed_line(painter: &Painter, pts: &[Pos2], stroke: Stroke, dash: f32, gap: f32) {
    if pts.len() < 2 {
        return;
    }
    let mut on = true;
    let mut rem = dash;
    for seg in pts.windows(2) {
        let mut a = seg[0];
        let b = seg[1];
        let d = b - a;
        let mut dist = d.length();
        if dist < 0.001 {
            continue;
        }
        let dir = d / dist;
        while dist > 0.001 {
            let step = dist.min(rem);
            let next = a + dir * step;
            if on {
                painter.line_segment([a, next], stroke);
            }
            a = next;
            dist -= step;
            rem -= step;
            if rem <= 0.001 {
                on = !on;
                rem = if on { dash } else { gap };
            }
        }
    }
}

fn line_color_for_delta(pal: &ThemePalette, delta: f32) -> Color32 {
    if delta >= WeeklyComparisonData::FAR_AHEAD_BAND {
        pal.status_crit
    } else if delta > WeeklyComparisonData::EVEN_BAND {
        pal.status_warn
    } else {
        pal.status_healthy
    }
}

/// Weekly comparison curve and hourly burn-rate chart panel.
pub fn draw_week_vs_usual_panel(
    ui: &mut Ui,
    pal: &ThemePalette,
    provider_name: &str,
    data: &WeeklyComparisonData,
    tab: &mut UsualCardTab,
    week_starts_monday: bool,
) {
    egui::Frame::NONE
        .fill(pal.bg_elevated)
        .stroke(Stroke::new(1.0_f32, pal.border_outer))
        .corner_radius(CornerRadius::same(RADIUS_PANEL))
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let title = match *tab {
                    UsualCardTab::Week => format!("{} · Week vs Usual", provider_name),
                    UsualCardTab::FiveHour => format!("{} · 5hr vs Usual", provider_name),
                    UsualCardTab::Pace => format!("{} · Pace Delta", provider_name),
                };
                ui.label(
                    egui::RichText::new(title)
                        .strong()
                        .size(12.5)
                        .color(pal.text_primary),
                );

                let delta = data.delta();
                let (chip_text, chip_col) = if delta.abs() <= WeeklyComparisonData::EVEN_BAND {
                    ("On usual".into(), pal.status_live)
                } else if delta > WeeklyComparisonData::FAR_AHEAD_BAND {
                    (format!("+{:.0}% ahead", delta), pal.status_crit)
                } else if delta > 0.0 {
                    (format!("+{:.0}% ahead", delta), pal.status_warn)
                } else {
                    (format!("{:.0}% behind", delta), pal.status_healthy)
                };

                egui::Frame::NONE
                    .fill(blend_srgb(pal.bg_elevated, chip_col, 0.16))
                    .stroke(Stroke::new(1.0_f32, blend_srgb(pal.bg_elevated, chip_col, 0.34)))
                    .corner_radius(CornerRadius::same(RADIUS_CONTROL))
                    .inner_margin(Margin::symmetric(6, 2))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(chip_text)
                                .size(10.0)
                                .strong()
                                .color(chip_col),
                        );
                    });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.allocate_ui(Vec2::new(136.0, 22.0), |ui| {
                        draw_segmented_control(
                            ui,
                            pal,
                            &[
                                ("Week", UsualCardTab::Week),
                                ("5hr", UsualCardTab::FiveHour),
                                ("Pace", UsualCardTab::Pace),
                            ],
                            tab,
                            22.0,
                            Some(pal.bg_root),
                        );
                    });
                });
            });

            ui.add_space(5.0);

            match *tab {
                UsualCardTab::Week => {
                    draw_curve_plot(
                        ui,
                        pal,
                        &data.usual_curve,
                        &data.this_week_curve,
                        168.0,
                        data.delta(),
                        week_starts_monday,
                        true,
                    );
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        let line_c = line_color_for_delta(pal, data.delta());
                        let (sw1, _) = ui.allocate_exact_size(Vec2::new(10.0, 10.0), Sense::hover());
                        ui.painter().circle_filled(sw1.center(), 3.2, line_c);
                        ui.label(egui::RichText::new("This week").size(10.0).color(line_c));
                        ui.add_space(6.0);
                        let (sw2, _) = ui.allocate_exact_size(Vec2::new(14.0, 10.0), Sense::hover());
                        let cy = sw2.center().y;
                        ui.painter().line_segment(
                            [Pos2::new(sw2.left(), cy), Pos2::new(sw2.left() + 5.0, cy)],
                            Stroke::new(1.5_f32, pal.text_muted),
                        );
                        ui.painter().line_segment(
                            [Pos2::new(sw2.left() + 8.0, cy), Pos2::new(sw2.right(), cy)],
                            Stroke::new(1.5_f32, pal.text_muted),
                        );
                        ui.label(
                            egui::RichText::new("Usual (4-wk avg)")
                                .size(10.0)
                                .color(pal.text_muted),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "Busiest: {}, {:.1}x · Ends ~{:.0}%",
                                    data.busiest_day_name,
                                    data.busiest_day_ratio,
                                    data.projected_end().min(100.0)
                                ))
                                .size(10.0)
                                .color(pal.text_secondary),
                            );
                        });
                    });

                    ui.add_space(5.0);
                    egui::Frame::NONE
                        .fill(pal.bg_root)
                        .corner_radius(CornerRadius::same(RADIUS_CONTROL))
                        .inner_margin(Margin::symmetric(8, 4))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new("Past Weeks")
                                        .size(10.0)
                                        .strong()
                                        .color(pal.text_secondary),
                                );
                                ui.label(
                                    egui::RichText::new(format!("avg {:.0}%", data.past_weeks_avg()))
                                        .size(10.0)
                                        .color(pal.text_muted),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        for (lbl, pct) in data.past_weeks.iter().rev() {
                                            let c = pal.remaining_color((100.0 - *pct) as f64, false);
                                            let mut job = egui::text::LayoutJob::default();
                                            job.append(
                                                lbl,
                                                0.0,
                                                egui::TextFormat {
                                                    font_id: FontId::proportional(9.5),
                                                    color: pal.text_secondary,
                                                    ..Default::default()
                                                },
                                            );
                                            job.append(
                                                &format!("  {:.0}%", pct),
                                                0.0,
                                                egui::TextFormat {
                                                    font_id: FontId::proportional(10.0),
                                                    color: pal.text_primary,
                                                    ..Default::default()
                                                },
                                            );
                                            egui::Frame::NONE
                                                .fill(blend_srgb(pal.bg_root, c, 0.14))
                                                .stroke(Stroke::new(
                                                    1.0_f32,
                                                    blend_srgb(pal.bg_root, c, 0.28),
                                                ))
                                                .corner_radius(CornerRadius::same(RADIUS_CONTROL))
                                                .inner_margin(Margin::symmetric(6, 2))
                                                .show(ui, |ui| {
                                                    ui.label(job);
                                                });
                                        }
                                    },
                                );
                            });
                        });
                }
                UsualCardTab::FiveHour => {
                    let d5 = data.today_24h.last().copied().unwrap_or(0.0)
                        - data.usual_24h.get(data.now_hour_of_day).copied().unwrap_or(0.0);
                    draw_curve_plot(
                        ui,
                        pal,
                        &data.usual_24h,
                        &data.today_24h,
                        24.0,
                        d5,
                        week_starts_monday,
                        false,
                    );
                    ui.add_space(4.0);
                    let avg5: f32 =
                        data.usual_24h.iter().sum::<f32>() / (data.usual_24h.len().max(1) as f32);
                    ui.label(
                        egui::RichText::new(format!(
                            "5-hour window by time of day · On average you use {:.0}% of one.",
                            avg5
                        ))
                        .size(10.0)
                        .color(pal.text_secondary),
                    );
                }
                UsualCardTab::Pace => {
                    draw_rate_chart(ui, pal, &data.pace_points);
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(
                            "Signed pace delta over 24h (above 0 = faster than even pace, below 0 = headroom).",
                        )
                        .size(10.0)
                        .color(pal.text_secondary),
                    );
                }
            }
        });
}

#[allow(clippy::too_many_arguments)]
fn draw_curve_plot(
    ui: &mut Ui,
    pal: &ThemePalette,
    usual: &[f32],
    current: &[f32],
    max_x: f32,
    delta: f32,
    week_starts_monday: bool,
    is_week: bool,
) {
    let plot_h = 84.0;
    let desired = Vec2::new(ui.available_width().max(120.0), plot_h + 16.0);
    let (full_rect, resp) = ui.allocate_exact_size(desired, Sense::hover());
    let painter = ui.painter_at(full_rect);

    let plot_rect = Rect::from_min_max(
        Pos2::new(full_rect.left() + 24.0, full_rect.top() + 5.0),
        Pos2::new(full_rect.right() - 6.0, full_rect.bottom() - 16.0),
    );

    for (pct, label) in [(100.0_f32, "100"), (50.0_f32, "50"), (0.0_f32, "0")] {
        let y = plot_rect.bottom() - (pct / 100.0) * plot_rect.height();
        painter.line_segment(
            [Pos2::new(plot_rect.left(), y), Pos2::new(plot_rect.right(), y)],
            Stroke::new(1.0_f32, pal.border_divider),
        );
        painter.text(
            Pos2::new(plot_rect.left() - 4.0, y),
            Align2::RIGHT_CENTER,
            label,
            FontId::proportional(9.0),
            pal.text_muted,
        );
    }

    if is_week {
        let days = if week_starts_monday {
            ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
        } else {
            ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]
        };
        for (i, d) in days.iter().enumerate() {
            let x = plot_rect.left() + ((i as f32 + 0.5) / 7.0) * plot_rect.width();
            painter.text(
                Pos2::new(x, full_rect.bottom() - 6.0),
                Align2::CENTER_CENTER,
                *d,
                FontId::proportional(9.0),
                pal.text_muted,
            );
        }
    } else {
        for (h, lbl) in [(0, "12a"), (6, "6a"), (12, "12p"), (18, "6p"), (24, "12a")] {
            let x = plot_rect.left() + (h as f32 / 24.0) * plot_rect.width();
            painter.text(
                Pos2::new(x, full_rect.bottom() - 6.0),
                Align2::CENTER_CENTER,
                lbl,
                FontId::proportional(9.0),
                pal.text_muted,
            );
        }
    }

    let to_pos = |idx: usize, val: f32| -> Pos2 {
        let fx = (idx as f32 / max_x).clamp(0.0, 1.0);
        let fy = (val / 100.0).clamp(0.0, 1.0);
        Pos2::new(
            plot_rect.left() + fx * plot_rect.width(),
            plot_rect.bottom() - fy * plot_rect.height(),
        )
    };

    let usual_pts: Vec<Pos2> = usual.iter().enumerate().map(|(i, v)| to_pos(i, *v)).collect();
    draw_dashed_line(&painter, &usual_pts, Stroke::new(1.4_f32, pal.text_muted), 5.0, 4.0);

    let line_c = line_color_for_delta(pal, delta);
    let curr_pts: Vec<Pos2> = current.iter().enumerate().map(|(i, v)| to_pos(i, *v)).collect();
    if curr_pts.len() >= 2 {
        let mut mesh = egui::Mesh::default();
        for w in curr_pts.windows(2) {
            let base = mesh.vertices.len() as u32;
            mesh.colored_vertex(w[0], with_alpha_mesh(line_c, 0.14));
            mesh.colored_vertex(w[1], with_alpha_mesh(line_c, 0.14));
            mesh.colored_vertex(Pos2::new(w[1].x, plot_rect.bottom()), with_alpha_mesh(line_c, 0.01));
            mesh.colored_vertex(Pos2::new(w[0].x, plot_rect.bottom()), with_alpha_mesh(line_c, 0.01));
            mesh.add_triangle(base, base + 1, base + 2);
            mesh.add_triangle(base, base + 2, base + 3);
        }
        painter.add(Shape::mesh(mesh));
        painter.add(Shape::line(curr_pts.clone(), Stroke::new(2.0_f32, line_c)));
        let last = *curr_pts.last().unwrap();
        painter.circle_filled(last, 5.0, with_alpha_mesh(line_c, 0.22));
        painter.circle_filled(last, 2.8, line_c);
    }

    if let Some(hp) = resp.hover_pos() {
        if plot_rect.contains(hp) {
            let frac = ((hp.x - plot_rect.left()) / plot_rect.width()).clamp(0.0, 1.0);
            let idx = (frac * max_x).round() as usize;
            let x = plot_rect.left() + frac * plot_rect.width();
            painter.line_segment(
                [Pos2::new(x, plot_rect.top()), Pos2::new(x, plot_rect.bottom())],
                Stroke::new(1.0_f32, pal.text_secondary),
            );
            let u_val = usual.get(idx).copied().unwrap_or(0.0);
            let tip = if let Some(cv) = current.get(idx).copied() {
                format!("{:.0}%  (usual {:.0}%)", cv, u_val)
            } else {
                format!("usual {:.0}%", u_val)
            };
            painter.text(
                Pos2::new(x.clamp(plot_rect.left() + 48.0, plot_rect.right() - 48.0), plot_rect.top() + 8.0),
                Align2::CENTER_CENTER,
                tip,
                FontId::proportional(9.5),
                pal.text_primary,
            );
        }
    }
}

fn draw_rate_chart(ui: &mut Ui, pal: &ThemePalette, points: &[f32]) {
    let desired = Vec2::new(ui.available_width().max(120.0), 104.0);
    let (full_rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    let painter = ui.painter_at(full_rect);
    let plot_rect = Rect::from_min_max(
        Pos2::new(full_rect.left() + 28.0, full_rect.top() + 6.0),
        Pos2::new(full_rect.right() - 6.0, full_rect.bottom() - 6.0),
    );
    let max_abs = points.iter().map(|v| v.abs()).fold(5.0_f32, f32::max).ceil();
    let mid_y = plot_rect.center().y;

    painter.line_segment(
        [Pos2::new(plot_rect.left(), mid_y), Pos2::new(plot_rect.right(), mid_y)],
        Stroke::new(1.0_f32, pal.border_outer),
    );
    painter.text(Pos2::new(plot_rect.left() - 4.0, plot_rect.top() + 4.0), Align2::RIGHT_CENTER, format!("+{:.0}", max_abs), FontId::proportional(9.0), pal.status_crit);
    painter.text(Pos2::new(plot_rect.left() - 4.0, mid_y), Align2::RIGHT_CENTER, "0", FontId::proportional(9.0), pal.text_muted);
    painter.text(Pos2::new(plot_rect.left() - 4.0, plot_rect.bottom() - 4.0), Align2::RIGHT_CENTER, format!("-{:.0}", max_abs), FontId::proportional(9.0), pal.status_healthy);

    if points.len() < 2 {
        return;
    }
    let n = (points.len() - 1) as f32;
    let to_pos = |i: usize, v: f32| -> Pos2 {
        Pos2::new(
            plot_rect.left() + (i as f32 / n) * plot_rect.width(),
            mid_y - (v / max_abs) * (plot_rect.height() * 0.48),
        )
    };
    for (i, seg) in points.windows(2).enumerate() {
        let p0 = to_pos(i, seg[0]);
        let p1 = to_pos(i + 1, seg[1]);
        let col = if 0.5 * (seg[0] + seg[1]) >= 0.0 {
            pal.status_crit
        } else {
            pal.status_healthy
        };
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(p0, with_alpha_mesh(col, 0.22));
        mesh.colored_vertex(p1, with_alpha_mesh(col, 0.22));
        mesh.colored_vertex(Pos2::new(p1.x, mid_y), with_alpha_mesh(col, 0.02));
        mesh.colored_vertex(Pos2::new(p0.x, mid_y), with_alpha_mesh(col, 0.02));
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        painter.add(Shape::mesh(mesh));
        painter.line_segment([p0, p1], Stroke::new(1.8_f32, col));
    }
}

/// Daily usage chart synced with the active `TimeRange` (`7d` bars / `30d`/`182d` trend + `Grid` heatmap) using real token counts.
pub fn draw_daily_usage_panel(
    ui: &mut Ui,
    pal: &ThemePalette,
    history: &[f32],
    daily_tokens: &[u64],
    time_range: TimeRange,
    mode: &mut DailyChartMode,
) {
    let accent = pal.accent;
    let range_days = time_range.daily_chart_days();
    let count = range_days.min(daily_tokens.len()).max(2);
    let tok_slice = &daily_tokens[daily_tokens.len() - count..];
    let range_total_tok: u64 = tok_slice.iter().sum();

    egui::Frame::NONE
        .fill(pal.bg_elevated)
        .stroke(Stroke::new(1.0_f32, pal.border_outer))
        .corner_radius(CornerRadius::same(RADIUS_PANEL))
        .inner_margin(Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!("Daily Usage · {}d", count))
                        .strong()
                        .size(12.5)
                        .color(pal.text_primary),
                );
                ui.label(
                    egui::RichText::new(format!("{} tokens", format_tokens(range_total_tok)))
                        .size(10.5)
                        .strong()
                        .color(pal.status_live),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mode_lbl = match *mode {
                        DailyChartMode::Trend => "Grid",
                        DailyChartMode::Grid => "Bars",
                    };
                    if ui
                        .add(
                            egui::Button::new(egui::RichText::new(mode_lbl).size(10.0))
                                .fill(pal.bg_pill)
                                .corner_radius(CornerRadius::same(RADIUS_CONTROL))
                                .min_size(Vec2::new(42.0, 20.0)),
                        )
                        .clicked()
                    {
                        *mode = match *mode {
                            DailyChartMode::Trend => DailyChartMode::Grid,
                            DailyChartMode::Grid => DailyChartMode::Trend,
                        };
                    }
                });
            });

            ui.add_space(5.0);

            match *mode {
                DailyChartMode::Trend if count <= 7 => {
                    // Crisp 7-day real token bar chart!
                    let max_t = tok_slice.iter().copied().max().unwrap_or(1).max(1) as f32;
                    let desired = Vec2::new(ui.available_width().max(120.0), 74.0);
                    let (full_rect, resp) = ui.allocate_exact_size(desired, Sense::hover());
                    let painter = ui.painter_at(full_rect);
                    let plot_rect = Rect::from_min_max(
                        Pos2::new(full_rect.left() + 4.0, full_rect.top() + 12.0),
                        Pos2::new(full_rect.right() - 4.0, full_rect.bottom() - 14.0),
                    );
                    let n = tok_slice.len();
                    let slot_w = plot_rect.width() / n as f32;
                    let bar_w = (slot_w * 0.56).clamp(10.0, 44.0);

                    let today = chrono::Local::now().date_naive();
                    let hp = resp.hover_pos();
                    let mut hovered_lbl: Option<String> = None;

                    for (i, &toks) in tok_slice.iter().enumerate() {
                        let days_ago = (n - 1 - i) as i64;
                        let day_date = today - chrono::Duration::days(days_ago);
                        let day_lbl = if days_ago == 0 {
                            "Today".to_string()
                        } else {
                            day_date.format("%a").to_string()
                        };
                        let cx = plot_rect.left() + (i as f32 + 0.5) * slot_w;
                        let frac = (toks as f32 / max_t).clamp(0.0, 1.0);
                        let h = if toks > 0 {
                            (frac * plot_rect.height()).max(4.0)
                        } else {
                            2.0
                        };
                        let bar_rect = Rect::from_min_max(
                            Pos2::new(cx - bar_w * 0.5, plot_rect.bottom() - h),
                            Pos2::new(cx + bar_w * 0.5, plot_rect.bottom()),
                        );
                        let fill = if toks == 0 {
                            pal.border_outer
                        } else if days_ago == 0 {
                            accent
                        } else {
                            blend_srgb(pal.bg_elevated, accent, 0.72)
                        };
                        painter.rect_filled(bar_rect, CornerRadius::same(3), fill);

                        if toks > 0 {
                            painter.text(
                                Pos2::new(cx, bar_rect.top() - 6.0),
                                Align2::CENTER_CENTER,
                                format_tokens(toks),
                                FontId::proportional(8.5),
                                pal.text_secondary,
                            );
                        }
                        painter.text(
                            Pos2::new(cx, full_rect.bottom() - 5.0),
                            Align2::CENTER_CENTER,
                            &day_lbl,
                            FontId::proportional(9.0),
                            if days_ago == 0 {
                                pal.text_primary
                            } else {
                                pal.text_muted
                            },
                        );

                        if let Some(p) = hp {
                            if (p.x - cx).abs() <= slot_w * 0.5 && plot_rect.contains(p) {
                                hovered_lbl = Some(format!(
                                    "{} ({}) · {} tokens",
                                    day_lbl,
                                    day_date.format("%b %-d"),
                                    format_tokens(toks)
                                ));
                            }
                        }
                    }

                    if let Some(lbl) = hovered_lbl {
                        painter.text(
                            Pos2::new(plot_rect.right(), full_rect.top() + 4.0),
                            Align2::RIGHT_CENTER,
                            lbl,
                            FontId::proportional(9.5),
                            pal.text_primary,
                        );
                    }
                }
                DailyChartMode::Trend => {
                    let slice = &history[history.len() - count..];
                    let max_val = slice.iter().copied().fold(100.0_f32, f32::max) * 1.06;
                    let desired = Vec2::new(ui.available_width().max(120.0), 68.0);
                    let (full_rect, resp) = ui.allocate_exact_size(desired, Sense::hover());
                    let painter = ui.painter_at(full_rect);
                    let plot_rect = Rect::from_min_max(
                        Pos2::new(full_rect.left() + 4.0, full_rect.top() + 4.0),
                        Pos2::new(full_rect.right() - 4.0, full_rect.bottom() - 14.0),
                    );

                    let y100 = plot_rect.bottom() - (100.0 / max_val) * plot_rect.height();
                    draw_dashed_line(
                        &painter,
                        &[Pos2::new(plot_rect.left(), y100), Pos2::new(plot_rect.right(), y100)],
                        Stroke::new(1.0_f32, pal.border_divider),
                        3.0,
                        3.0,
                    );

                    let n = (slice.len() - 1) as f32;
                    let pts: Vec<Pos2> = slice
                        .iter()
                        .enumerate()
                        .map(|(i, v)| {
                            Pos2::new(
                                plot_rect.left() + (i as f32 / n) * plot_rect.width(),
                                plot_rect.bottom() - (*v / max_val) * plot_rect.height(),
                            )
                        })
                        .collect();

                    let mut mesh = egui::Mesh::default();
                    for w in pts.windows(2) {
                        let base = mesh.vertices.len() as u32;
                        mesh.colored_vertex(w[0], with_alpha_mesh(accent, 0.22));
                        mesh.colored_vertex(w[1], with_alpha_mesh(accent, 0.22));
                        mesh.colored_vertex(Pos2::new(w[1].x, plot_rect.bottom()), with_alpha_mesh(accent, 0.01));
                        mesh.colored_vertex(Pos2::new(w[0].x, plot_rect.bottom()), with_alpha_mesh(accent, 0.01));
                        mesh.add_triangle(base, base + 1, base + 2);
                        mesh.add_triangle(base, base + 2, base + 3);
                    }
                    painter.add(Shape::mesh(mesh));
                    painter.add(Shape::line(pts.clone(), Stroke::new(1.75_f32, accent)));
                    if let Some(last) = pts.last() {
                        painter.circle_filled(*last, 2.8, accent);
                    }

                    painter.text(Pos2::new(plot_rect.left(), full_rect.bottom() - 5.0), Align2::LEFT_CENTER, format!("{}d ago", count), FontId::proportional(8.5), pal.text_muted);
                    painter.text(Pos2::new(plot_rect.center().x, full_rect.bottom() - 5.0), Align2::CENTER_CENTER, format!("{}d ago", count / 2), FontId::proportional(8.5), pal.text_muted);
                    painter.text(Pos2::new(plot_rect.right(), full_rect.bottom() - 5.0), Align2::RIGHT_CENTER, "Today", FontId::proportional(8.5), pal.text_muted);

                    if let Some(hp) = resp.hover_pos() {
                        if plot_rect.contains(hp) {
                            let idx = (((hp.x - plot_rect.left()) / plot_rect.width()) * n)
                                .round()
                                .clamp(0.0, n) as usize;
                            painter.circle_filled(pts[idx], 3.8, pal.text_primary);
                            let days_ago = slice.len() - 1 - idx;
                            let lbl = if days_ago == 0 {
                                format!("Today: {}", format_tokens(tok_slice[idx]))
                            } else {
                                format!("{}d ago: {}", days_ago, format_tokens(tok_slice[idx]))
                            };
                            painter.text(Pos2::new(plot_rect.right(), plot_rect.top() + 7.0), Align2::RIGHT_CENTER, lbl, FontId::proportional(9.5), pal.text_primary);
                        }
                    }
                }
                DailyChartMode::Grid => {
                    let weeks = 26;
                    let desired = Vec2::new(ui.available_width().max(160.0), 82.0);
                    let (rect, resp) = ui.allocate_exact_size(desired, Sense::hover());
                    let painter = ui.painter_at(rect);
                    let gutter_w = 16.0;
                    let top_h = 11.0;
                    let gap = 2.0;
                    let cell = (((rect.width() - gutter_w).max(60.0) - gap * (weeks as f32 - 1.0)) / weeks as f32)
                        .min((rect.height() - top_h - gap * 6.0) / 7.0)
                        .max(4.0);

                    for (row, lbl) in [(0, "M"), (2, "W"), (4, "F")] {
                        let y = rect.top() + top_h + row as f32 * (cell + gap) + cell * 0.5;
                        painter.text(Pos2::new(rect.left() + 2.0, y), Align2::LEFT_CENTER, lbl, FontId::proportional(8.0), pal.text_muted);
                    }
                    for (m_i, m_lbl) in ["Jul", "Aug", "Sep", "Oct", "Nov", "Dec"].iter().enumerate() {
                        let x = rect.left() + gutter_w + (m_i * 4) as f32 * (cell + gap);
                        painter.text(Pos2::new(x, rect.top() + 5.0), Align2::LEFT_CENTER, *m_lbl, FontId::proportional(8.0), pal.text_muted);
                    }

                    let hp = resp.hover_pos();
                    let mut tip: Option<String> = None;
                    for col in 0..weeks {
                        for row in 0..7 {
                            let idx = col * 7 + row;
                            let val = history.get(idx).copied().unwrap_or(0.0);
                            let toks = daily_tokens.get(idx).copied().unwrap_or(0);
                            let sq = Rect::from_min_size(
                                Pos2::new(rect.left() + gutter_w + col as f32 * (cell + gap), rect.top() + top_h + row as f32 * (cell + gap)),
                                Vec2::splat(cell),
                            );
                            let fill = if toks == 0 {
                                pal.bg_pill
                            } else if val < 25.0 {
                                blend_srgb(pal.bg_elevated, accent, 0.28)
                            } else if val < 60.0 {
                                blend_srgb(pal.bg_elevated, accent, 0.52)
                            } else if val < 100.0 {
                                blend_srgb(pal.bg_elevated, accent, 0.76)
                            } else {
                                accent
                            };
                            painter.rect_filled(sq, CornerRadius::same(2), fill);
                            if let Some(p) = hp {
                                if sq.contains(p) {
                                    let d = 181usize.saturating_sub(idx);
                                    tip = Some(if d == 0 { format!("Today · {}", format_tokens(toks)) } else { format!("{}d ago · {}", d, format_tokens(toks)) });
                                }
                            }
                        }
                    }
                    if let Some(t) = tip {
                        painter.text(Pos2::new(rect.right(), rect.top() + 5.0), Align2::RIGHT_CENTER, t, FontId::proportional(9.0), pal.text_primary);
                    }
                }
            }
        });
}
