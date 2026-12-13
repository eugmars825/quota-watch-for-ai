use egui::{Color32, CornerRadius, FontFamily, FontId, Stroke, Style, TextStyle, Visuals};
use serde::{Deserialize, Serialize};

/// Unified border-radius scale for windows, panels, controls, and bars.
#[allow(dead_code)]
pub const RADIUS_WINDOW: u8 = 8;
pub const RADIUS_PANEL: u8 = 8;
pub const RADIUS_CONTROL: u8 = 6;
pub const RADIUS_BAR: u8 = 3;

#[allow(dead_code)]
pub const POPOVER_WIDTH: f32 = 360.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BarThemeStyle {
    Transparent,
    Glass,
    Color,
}

impl BarThemeStyle {
    pub fn label(self) -> &'static str {
        match self {
            Self::Transparent => "Transparent",
            Self::Glass => "Flashy Glass",
            Self::Color => "Color",
        }
    }
}

pub const THEME_SWATCHES: [(&str, &str); 6] = [
    ("Obsidian", "#1C1C1E"),
    ("Warm Sand", "#D6B77E"),
    ("Midnight", "#0F172A"),
    ("Light Frost", "#F1F5F9"),
    ("Emerald", "#0A2E24"),
    ("Crimson", "#2A1620"),
];

pub fn parse_hex(hex: &str) -> Color32 {
    let h = hex.trim().trim_start_matches('#');
    if h.len() != 6 {
        return Color32::from_rgb(28, 28, 30);
    }
    let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(28);
    let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(28);
    let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(30);
    Color32::from_rgb(r, g, b)
}

pub fn blend_srgb(base: Color32, fg: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    let r = (base.r() as f32 * inv + fg.r() as f32 * t).round().clamp(0.0, 255.0) as u8;
    let g = (base.g() as f32 * inv + fg.g() as f32 * t).round().clamp(0.0, 255.0) as u8;
    let b = (base.b() as f32 * inv + fg.b() as f32 * t).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(r, g, b)
}

pub fn tint_color(c: Color32, delta: i32) -> Color32 {
    Color32::from_rgb(
        (c.r() as i32 + delta).clamp(0, 255) as u8,
        (c.g() as i32 + delta).clamp(0, 255) as u8,
        (c.b() as i32 + delta).clamp(0, 255) as u8,
    )
}

fn relative_luminance(c: Color32) -> f64 {
    fn lin(v: u8) -> f64 {
        let f = v as f64 / 255.0;
        if f <= 0.03928 {
            f / 12.92
        } else {
            ((f + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

fn contrast_ratio(a: Color32, b: Color32) -> f64 {
    let l1 = relative_luminance(a);
    let l2 = relative_luminance(b);
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

pub fn is_light_surface(c: Color32) -> bool {
    contrast_ratio(Color32::BLACK, c) > contrast_ratio(Color32::WHITE, c)
}

fn ensure_contrast_multi(fg: Color32, bgs: &[Color32], min_ratio: f64) -> Color32 {
    if bgs.iter().all(|&bg| contrast_ratio(fg, bg) >= min_ratio) {
        return fg;
    }
    let dark_min = bgs
        .iter()
        .map(|&bg| contrast_ratio(Color32::BLACK, bg))
        .fold(f64::INFINITY, f64::min);
    let light_min = bgs
        .iter()
        .map(|&bg| contrast_ratio(Color32::WHITE, bg))
        .fold(f64::INFINITY, f64::min);
    let pole = if dark_min >= light_min {
        Color32::from_rgb(5, 7, 11)
    } else {
        Color32::WHITE
    };
    let hard_pole = if dark_min >= light_min {
        Color32::BLACK
    } else {
        Color32::WHITE
    };
    for step in 1..=50 {
        let cand = blend_srgb(fg, pole, step as f32 / 50.0);
        if bgs.iter().all(|&bg| contrast_ratio(cand, bg) >= min_ratio) {
            return cand;
        }
    }
    for step in 1..=20 {
        let cand = blend_srgb(pole, hard_pole, step as f32 / 20.0);
        if bgs.iter().all(|&bg| contrast_ratio(cand, bg) >= min_ratio) {
            return cand;
        }
    }
    hard_pole
}

/// Harmonized WCAG AA color palette resolved from the active theme style and base color.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub is_light: bool,
    pub bg_root: Color32,
    pub bg_elevated: Color32,
    pub bg_pill: Color32,
    pub bg_pill_active: Color32,
    pub bg_hover: Color32,
    pub bg_pressed: Color32,
    pub bg_input: Color32,
    pub border_outer: Color32,
    pub border_divider: Color32,
    pub focus_ring: Color32,

    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_fg: Color32,

    pub status_healthy: Color32,
    pub status_warn: Color32,
    pub status_crit: Color32,
    pub status_live: Color32,
    pub status_used_up: Color32,
    pub error_bg: Color32,
    pub error_fg: Color32,

    // Taskbar pill strip tokens
    pub bar_bg: Color32,
    pub bar_hover_bg: Color32,
    pub bar_outline: Color32,
    pub bar_divider: Color32,
    pub bar_track: Color32,
    pub bar_text_primary: Color32,
    pub bar_text_sub: Color32,
    pub bar_status_healthy: Color32,
    pub bar_status_warn: Color32,
    pub bar_status_crit: Color32,
    pub bar_status_live: Color32,
}

impl ThemePalette {
    pub fn resolve(style: BarThemeStyle, bar_color_hex: &str) -> Self {
        let color = parse_hex(bar_color_hex);
        let light_mode =
            matches!(style, BarThemeStyle::Color | BarThemeStyle::Glass) && is_light_surface(color);

        let (
            bg_root,
            bg_elevated,
            bg_pill,
            bg_pill_active,
            bg_hover,
            bg_pressed,
            bg_input,
            border_outer,
            border_divider,
            focus_ring,
            text_primary,
            text_secondary,
            text_muted,
            accent,
            accent_fg,
            status_healthy,
            status_warn,
            status_crit,
            status_live,
            status_used_up,
            error_bg,
            error_fg,
        ) = if light_mode {
            let bg_root = if bar_color_hex.eq_ignore_ascii_case("#F1F5F9") {
                parse_hex("#F5F7FA")
            } else {
                blend_srgb(color, parse_hex("#F8FAFC"), 0.72)
            };
            let bg_elevated = Color32::WHITE;
            let bg_pill = blend_srgb(bg_root, parse_hex("#CBD5E1"), 0.42);
            let bg_pill_active = Color32::WHITE;
            let bg_hover = blend_srgb(bg_root, parse_hex("#94A3B8"), 0.28);
            let bg_pressed = blend_srgb(bg_root, parse_hex("#94A3B8"), 0.48);
            let bg_input = Color32::WHITE;
            let border_outer = parse_hex("#B8C2CC");
            let border_divider = parse_hex("#DCE2E8");
            let focus_ring = parse_hex("#1D4ED8");

            let surfaces = [bg_root, bg_elevated, bg_pill];
            let text_primary = ensure_contrast_multi(parse_hex("#0F172A"), &surfaces, 4.5);
            let text_secondary = ensure_contrast_multi(parse_hex("#334155"), &surfaces, 4.5);
            let text_muted = ensure_contrast_multi(parse_hex("#475569"), &surfaces, 4.5);
            let accent = ensure_contrast_multi(parse_hex("#0A66C2"), &surfaces, 4.5);
            let accent_fg = Color32::WHITE;

            let status_healthy = ensure_contrast_multi(parse_hex("#0A66C2"), &surfaces, 4.5);
            let status_warn = ensure_contrast_multi(parse_hex("#B45309"), &surfaces, 4.5);
            let status_crit = ensure_contrast_multi(parse_hex("#B91C1C"), &surfaces, 4.5);
            let status_live = ensure_contrast_multi(parse_hex("#15803D"), &surfaces, 4.5);
            let status_used_up = ensure_contrast_multi(parse_hex("#52525B"), &surfaces, 4.5);
            let error_bg = parse_hex("#FEE2E2");
            let error_fg = ensure_contrast_multi(parse_hex("#991B1B"), &[error_bg], 4.5);

            (
                bg_root,
                bg_elevated,
                bg_pill,
                bg_pill_active,
                bg_hover,
                bg_pressed,
                bg_input,
                border_outer,
                border_divider,
                focus_ring,
                text_primary,
                text_secondary,
                text_muted,
                accent,
                accent_fg,
                status_healthy,
                status_warn,
                status_crit,
                status_live,
                status_used_up,
                error_bg,
                error_fg,
            )
        } else {
            let bg_root = if style == BarThemeStyle::Color
                && !bar_color_hex.eq_ignore_ascii_case("#1C1C1E")
            {
                blend_srgb(parse_hex("#1C1C1E"), color, 0.25)
            } else {
                parse_hex("#1C1C1E")
            };
            let bg_elevated = tint_color(bg_root, 10);
            let bg_pill = tint_color(bg_root, 20);
            let bg_pill_active = tint_color(bg_root, 48);
            let bg_hover = tint_color(bg_root, 30);
            let bg_pressed = tint_color(bg_root, 40);
            let bg_input = tint_color(bg_root, -8);
            let border_outer = tint_color(bg_root, 28);
            let border_divider = tint_color(bg_root, 18);
            let focus_ring = parse_hex("#60A5FA");

            let surfaces = [bg_root, bg_elevated, bg_pill];
            let text_primary = ensure_contrast_multi(parse_hex("#F5F5F7"), &surfaces, 4.5);
            let text_secondary = ensure_contrast_multi(parse_hex("#C2C2C8"), &surfaces, 4.5);
            let text_muted = ensure_contrast_multi(parse_hex("#9C9CA3"), &surfaces, 4.5);
            let accent = ensure_contrast_multi(parse_hex("#4DA3FF"), &surfaces, 4.5);
            let accent_fg = parse_hex("#08121E");

            let status_healthy = ensure_contrast_multi(parse_hex("#389BFF"), &surfaces, 4.5);
            let status_warn = ensure_contrast_multi(parse_hex("#FFA01A"), &surfaces, 4.5);
            let status_crit = ensure_contrast_multi(parse_hex("#FF6259"), &surfaces, 4.5);
            let status_live = ensure_contrast_multi(parse_hex("#34D759"), &surfaces, 4.5);
            let status_used_up = ensure_contrast_multi(parse_hex("#9A9AA1"), &surfaces, 4.5);
            let error_bg = parse_hex("#3A181B");
            let error_fg = ensure_contrast_multi(parse_hex("#FCA5A5"), &[error_bg], 4.5);

            (
                bg_root,
                bg_elevated,
                bg_pill,
                bg_pill_active,
                bg_hover,
                bg_pressed,
                bg_input,
                border_outer,
                border_divider,
                focus_ring,
                text_primary,
                text_secondary,
                text_muted,
                accent,
                accent_fg,
                status_healthy,
                status_warn,
                status_crit,
                status_live,
                status_used_up,
                error_bg,
                error_fg,
            )
        };

        // Taskbar bar tokens
        let bar_bg = if style == BarThemeStyle::Transparent {
            if is_light_surface(color) {
                parse_hex("#F1F5F9")
            } else {
                parse_hex("#1C1C1F")
            }
        } else {
            color
        };
        let bar_light = is_light_surface(bar_bg);
        let bar_hover_bg = tint_color(bar_bg, if bar_light { -12 } else { 14 });
        let bar_outline = tint_color(bar_bg, if bar_light { -38 } else { 36 });
        let bar_divider = tint_color(bar_bg, if bar_light { -28 } else { 24 });
        let bar_track = tint_color(bar_bg, if bar_light { -24 } else { 20 });
        let bar_surfs = [bar_bg, bar_hover_bg];

        let (
            bar_text_primary,
            bar_text_sub,
            bar_status_healthy,
            bar_status_warn,
            bar_status_crit,
            bar_status_live,
        ) = if bar_light {
            (
                ensure_contrast_multi(parse_hex("#0F172A"), &bar_surfs, 4.5),
                ensure_contrast_multi(parse_hex("#334155"), &bar_surfs, 4.5),
                ensure_contrast_multi(parse_hex("#0A66C2"), &bar_surfs, 4.5),
                ensure_contrast_multi(parse_hex("#9A3412"), &bar_surfs, 4.5),
                ensure_contrast_multi(parse_hex("#991B1B"), &bar_surfs, 4.5),
                ensure_contrast_multi(parse_hex("#15803D"), &bar_surfs, 4.5),
            )
        } else {
            (
                ensure_contrast_multi(parse_hex("#F5F5F7"), &bar_surfs, 4.5),
                ensure_contrast_multi(parse_hex("#B8B8BF"), &bar_surfs, 4.5),
                ensure_contrast_multi(parse_hex("#389BFF"), &bar_surfs, 4.5),
                ensure_contrast_multi(parse_hex("#FFA01A"), &bar_surfs, 4.5),
                ensure_contrast_multi(parse_hex("#FF6259"), &bar_surfs, 4.5),
                ensure_contrast_multi(parse_hex("#34D759"), &bar_surfs, 4.5),
            )
        };

        Self {
            is_light: light_mode,
            bg_root,
            bg_elevated,
            bg_pill,
            bg_pill_active,
            bg_hover,
            bg_pressed,
            bg_input,
            border_outer,
            border_divider,
            focus_ring,
            text_primary,
            text_secondary,
            text_muted,
            accent,
            accent_fg,
            status_healthy,
            status_warn,
            status_crit,
            status_live,
            status_used_up,
            error_bg,
            error_fg,
            bar_bg,
            bar_hover_bg,
            bar_outline,
            bar_divider,
            bar_track,
            bar_text_primary,
            bar_text_sub,
            bar_status_healthy,
            bar_status_warn,
            bar_status_crit,
            bar_status_live,
        }
    }

    /// Status color based on remaining quota percentage.
    pub fn remaining_color(&self, left_percent: f64, for_bar: bool) -> Color32 {
        if left_percent <= 0.0 {
            if for_bar {
                self.bar_text_sub
            } else {
                self.status_used_up
            }
        } else if left_percent <= 10.0 {
            if for_bar {
                self.bar_status_crit
            } else {
                self.status_crit
            }
        } else if left_percent <= 30.0 {
            if for_bar {
                self.bar_status_warn
            } else {
                self.status_warn
            }
        } else if for_bar {
            self.bar_status_healthy
        } else {
            self.status_healthy
        }
    }

    pub fn apply_to_ctx(&self, ctx: &egui::Context) {
        let mut visuals = if self.is_light {
            Visuals::light()
        } else {
            Visuals::dark()
        };
        visuals.panel_fill = self.bg_root;
        visuals.window_fill = self.bg_root;
        visuals.extreme_bg_color = self.bg_input;
        visuals.faint_bg_color = self.bg_elevated;
        visuals.override_text_color = Some(self.text_primary);
        visuals.selection.bg_fill = blend_srgb(self.bg_elevated, self.accent, 0.30);
        visuals.selection.stroke = Stroke::new(1.0_f32, self.focus_ring);

        visuals.widgets.noninteractive.bg_fill = self.bg_elevated;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, self.border_outer);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(RADIUS_PANEL);

        visuals.widgets.inactive.bg_fill = self.bg_pill;
        visuals.widgets.inactive.weak_bg_fill = self.bg_pill;
        visuals.widgets.inactive.bg_stroke = Stroke::NONE;
        visuals.widgets.inactive.corner_radius = CornerRadius::same(RADIUS_CONTROL);

        visuals.widgets.hovered.bg_fill = self.bg_hover;
        visuals.widgets.hovered.weak_bg_fill = self.bg_hover;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, self.border_outer);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(RADIUS_CONTROL);

        visuals.widgets.active.bg_fill = self.bg_pressed;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, self.focus_ring);
        visuals.widgets.active.corner_radius = CornerRadius::same(RADIUS_CONTROL);

        let mut style = Style {
            visuals,
            ..Style::default()
        };
        style.text_styles = [
            (TextStyle::Heading, FontId::new(15.0, FontFamily::Proportional)),
            (TextStyle::Body, FontId::new(12.0, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(11.5, FontFamily::Proportional)),
            (TextStyle::Small, FontId::new(10.0, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(11.0, FontFamily::Monospace)),
        ]
        .into();
        style.spacing.item_spacing = egui::vec2(6.0, 5.0);
        style.spacing.button_padding = egui::vec2(8.0, 4.0);
        ctx.set_style(style);
    }
}
