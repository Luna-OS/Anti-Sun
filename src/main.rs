#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Anti Sun – a free, keyword-driven scratchpad for Windows.
#![allow(deprecated)]

mod app;
mod calc;
mod commands;
mod hotkey;
mod i18n;
mod crypto;
mod store;
mod style;
mod theme;
mod timer;
mod tutorial;
mod tray;

use eframe::egui;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

/// Logo: a sun with eight rays, eclipsed by a dark night disc (the "anti sun").
/// Drawn with signed distances so the edges are anti-aliased at every size.
fn icon() -> egui::IconData {
    let n = 64usize;
    let s = n as f32 / 64.0;
    let c = (n as f32 - 1.0) / 2.0;
    let cov = |sd: f32| (0.5 - sd).clamp(0.0, 1.0);
    let mut rgba = vec![0u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            let (dx, dy) = (x as f32 - c, y as f32 - c);
            let d = (dx * dx + dy * dy).sqrt();
            // layers from back to front: (colour, coverage)
            let mut px = [0.0f32; 4];
            let mut over = |col: [f32; 3], a: f32| {
                let out_a = a + px[3] * (1.0 - a);
                if out_a > 0.0 {
                    for k in 0..3 {
                        px[k] = (col[k] * a + px[k] * px[3] * (1.0 - a)) / out_a;
                    }
                }
                px[3] = out_a;
            };
            // rays: tapered spokes every 45°, slightly rotated
            let ang = dy.atan2(dx) + std::f32::consts::PI / 8.0;
            let step = std::f32::consts::PI / 4.0;
            let delta = ang - (ang / step).round() * step;
            let (along, across) = (d * delta.cos(), d * delta.sin().abs());
            let (r0, r1) = (22.0 * s, 31.0 * s);
            let half_w = (3.2 * (1.0 - (along - r0) / (r1 - r0)) + 0.6) * s;
            let ray = (across - half_w).max(r0 - along).max(along - r1);
            over([255.0, 160.0, 55.0], cov(ray));
            // sun disc with a warm gradient
            let t = ((dy + dx * 0.4) / (36.0 * s) + 0.5).clamp(0.0, 1.0);
            let sun = [255.0, 205.0 - 80.0 * t, 90.0 - 45.0 * t];
            over(sun, cov(d - 18.5 * s));
            // night disc covering the sun, offset to the upper right -> bright crescent
            let (mx, my) = (dx - 5.0 * s, dy + 4.0 * s);
            let md = (mx * mx + my * my).sqrt();
            over([34.0, 30.0, 46.0], cov(md - 15.5 * s));
            let i = (y * n + x) * 4;
            rgba[i..i + 4].copy_from_slice(&[px[0] as u8, px[1] as u8, px[2] as u8, (px[3] * 255.0) as u8]);
        }
    }
    egui::IconData { rgba, width: n as u32, height: n as u32 }
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if let Some(p) = args.iter().position(|a| a == "--icon").and_then(|i| args.get(i + 1)) {
        let ic = icon();
        let _ = image::save_buffer(p, &ic.rgba, ic.width, ic.height, image::ColorType::Rgba8);
        return Ok(());
    }
    let shot_path = args.iter().position(|a| a == "--screenshot").and_then(|i| args.get(i + 1)).map(std::path::PathBuf::from);
    let settings = if shot_path.is_none() { store::load_settings() } else { store::Settings::default() };
    let mut viewport = egui::ViewportBuilder::default().with_title("Anti Sun").with_app_id("anti-sun").with_inner_size([settings.win_w.max(260.0), settings.win_h.max(200.0)]).with_min_inner_size([240.0, 180.0]).with_decorations(false).with_resizable(true).with_icon(Arc::new(icon()));
    if shot_path.is_some() {
        viewport = viewport.with_inner_size([340.0, 420.0]).with_active(false);
        #[cfg(windows)] { viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom); }
    }
    #[allow(unused_mut)]
    let mut options = eframe::NativeOptions { viewport, ..Default::default() };
    #[cfg(target_os = "macos")]
    if shot_path.is_some() {
        use winit::platform::macos::EventLoopBuilderExtMacOS;
        options.event_loop_builder = Some(Box::new(|b| { b.with_activate_ignoring_other_apps(false); }));
    }
    let global_hotkey = settings.global_hotkey && shot_path.is_none();
    eframe::run_native("Anti Sun", options, Box::new(move |cc| {
        if global_hotkey { hotkey::init(&cc.egui_ctx); }
        if shot_path.is_none() {
            let tray_icon = icon();
            if let Err(e) = tray::init(tray_icon.rgba, tray_icon.width, cc.egui_ctx.clone()) { eprintln!("Tray konnte nicht erstellt werden: {e}"); }
        }
        let job = shot_path.map(|p| app::ScreenshotJob { path: p, frames: 0, requested: false, done: Arc::new(AtomicBool::new(false)) });
        Ok(Box::new(app::AntiSun::new(cc, job)))
    }))
}
