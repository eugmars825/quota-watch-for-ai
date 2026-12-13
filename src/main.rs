#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod charts;
mod data;
mod live_sync;
mod models;
mod taskbar;
mod theme;
mod ui;

use std::path::Path;
use std::sync::Arc;

use eframe::egui;
use ui::QuotaWatchApp;

const APP_LOGO_PNG: &[u8] = include_bytes!("../assets/quota_watch_logo.png");

fn load_app_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(APP_LOGO_PNG).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn parse_screenshot_arg() -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--screenshot" {
            return args.next();
        }
        if let Some(rest) = arg.strip_prefix("--screenshot=") {
            return Some(rest.to_string());
        }
    }
    None
}

impl eframe::App for QuotaWatchApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.render(ctx);

        // Handle --screenshot <file.png>
        if let Some(path) = self.screenshot_path.clone() {
            let captured = ctx.input(|i| {
                for ev in &i.events {
                    if let egui::Event::Screenshot { image, .. } = ev {
                        return Some(image.clone());
                    }
                }
                None
            });

            if let Some(color_image) = captured {
                if !self.screenshot_saved {
                    if let Some(parent) = Path::new(&path).parent() {
                        if !parent.as_os_str().is_empty() {
                            let _ = std::fs::create_dir_all(parent);
                        }
                    }
                    let [w, h] = color_image.size;
                    let mut rgba = Vec::with_capacity(w * h * 4);
                    for px in &color_image.pixels {
                        rgba.push(px.r());
                        rgba.push(px.g());
                        rgba.push(px.b());
                        rgba.push(px.a());
                    }
                    if let Err(err) = image::save_buffer(
                        &path,
                        &rgba,
                        w as u32,
                        h as u32,
                        image::ColorType::Rgba8,
                    ) {
                        eprintln!("Failed to save screenshot to {}: {}", path, err);
                    }
                    self.screenshot_saved = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            } else {
                self.screenshot_frames += 1;
                if self.screenshot_frames >= 120 && !self.screenshot_requested {
                    self.screenshot_requested = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
                }
                if self.screenshot_frames > 240 {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                ctx.request_repaint();
            }
        } else {
            ctx.request_repaint_after(std::time::Duration::from_secs(1));
        }
    }
}

fn main() -> eframe::Result<()> {
    let screenshot_path = parse_screenshot_arg();
    let is_screenshot = screenshot_path.is_some();

    let start_compact = !is_screenshot && ui::initial_compact_mode();
    let (init_size, min_size) = if start_compact {
        ([360.0, 560.0], [340.0, 500.0])
    } else {
        ([980.0, 720.0], [920.0, 680.0])
    };

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Quota Watch for AI")
        .with_inner_size(init_size)
        .with_min_inner_size(min_size);

    if let Some(icon) = load_app_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    if is_screenshot {
        viewport = viewport.with_active(false);
        #[cfg(target_os = "windows")]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Quota Watch for AI",
        options,
        Box::new(move |_cc| Ok(Box::new(QuotaWatchApp::new(screenshot_path)))),
    )
}
