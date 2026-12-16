#![windows_subsystem = "windows"]
#![allow(deprecated)]
//! Anti Sun Setup – a round, borderless installer drawn as a solar eclipse.
//! Installing slides the moon over the sun; uninstalling brings the sun back.
//!
//! Flags: `--uninstall`, `--lang de|en|es|fr`, `--silent` (no window, `--no-desktop` skips the desktop shortcut),
//! preview: `--screenshot out.png [--stage welcome|working|done|error] [--progress 0.6]`.

mod install;
mod logo;
mod text;

use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use text::{TEXTS, T};

// ---------- look ----------
const W: f32 = 400.0;
const H: f32 = 630.0;
const CENTER: Pos2 = Pos2::new(200.0, 200.0);
const R: f32 = 184.0; // the sky disc
const SUN_R: f32 = 58.0;
const PANEL: Rect = Rect { min: Pos2::new(36.0, 330.0), max: Pos2::new(364.0, 620.0) };

const SPACE: Color32 = Color32::from_rgb(14, 11, 31);
const SPACE_CORE: Color32 = Color32::from_rgb(31, 22, 62);
const MOON: Color32 = Color32::from_rgb(17, 13, 36);
const INK: Color32 = Color32::from_rgb(244, 238, 230);
const MUTED: Color32 = Color32::from_rgb(156, 147, 184);
const FAINT: Color32 = Color32::from_rgb(58, 49, 96);
const GOLD: Color32 = Color32::from_rgb(255, 196, 92);
const ORANGE: Color32 = Color32::from_rgb(255, 138, 61);
const DANGER: Color32 = Color32::from_rgb(255, 107, 129);
const BUTTON_TEXT: Color32 = Color32::from_rgb(26, 18, 48);

/// Where the moon rests on the welcome screen (a crescent like the logo).
const MOON_REST: Vec2 = Vec2::new(54.0, -40.0);
/// Where it ends up after uninstalling (the sun is free again).
const MOON_GONE: Vec2 = Vec2::new(-104.0, 52.0);

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Install,
    Uninstall,
}

#[derive(Clone, PartialEq)]
enum Stage {
    Welcome,
    Working,
    Done,
    Failed(String),
}

#[derive(Default)]
struct Job {
    progress: f32,
    result: Option<Result<(), String>>,
}

struct Setup {
    mode: Mode,
    stage: Stage,
    lang: usize,
    dir: PathBuf,
    desktop: bool,
    delete_notes: bool,
    update: bool,
    job: Arc<Mutex<Job>>,
    /// animated progress (0..1), runs a little slower than the real one so the eclipse is visible
    shown: f32,
    work_started: f64,
    finished_at: Option<f64>,
    shot: Option<Shot>,
}

struct Shot {
    path: PathBuf,
    frames: u32,
    requested: bool,
    done: Arc<std::sync::atomic::AtomicBool>,
    fixed_progress: Option<f32>,
}

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if let Some(p) = arg(&args, "--icon") {
        let ic = logo::logo(256);
        let _ = image::save_buffer(p, &ic.rgba, ic.width, ic.height, image::ColorType::Rgba8);
        return Ok(());
    }
    let mode = if args.iter().any(|a| a == "--uninstall") { Mode::Uninstall } else { Mode::Install };
    let lang = arg(&args, "--lang")
        .and_then(|l| ["de", "en", "es", "fr"].iter().position(|c| *c == l.to_lowercase()))
        .unwrap_or_else(text::system_lang);

    // the uninstaller lives inside the install folder; the installer uses the default folder
    let here = std::env::current_exe().ok().and_then(|p| p.parent().map(|p| p.to_path_buf()));
    let dir = match (mode, here) {
        (Mode::Uninstall, Some(h)) if install::is_installed(&h) || h.join(install::UNINSTALLER).is_file() => h,
        _ => install::default_dir(),
    };

    // unattended: `--silent` installs (or with `--uninstall` removes) without a window
    if args.iter().any(|a| a == "--silent") {
        let none = |_: f32| {};
        let r = match mode {
            Mode::Install => install::install(&dir, !args.iter().any(|a| a == "--no-desktop"), &none),
            Mode::Uninstall => install::uninstall(&dir, false, &none),
        };
        if r.is_ok() && mode == Mode::Uninstall {
            install::remove_folder_after_exit(&dir);
        }
        std::process::exit(match r {
            Ok(()) => 0,
            Err(install::Fail::Running) => 2,
            Err(install::Fail::Other(_)) => 1,
        });
    }

    let shot = arg(&args, "--screenshot").map(|p| Shot {
        path: PathBuf::from(p),
        frames: 0,
        requested: false,
        done: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        fixed_progress: arg(&args, "--progress").and_then(|v| v.parse().ok()),
    });
    let stage = match arg(&args, "--stage").as_deref() {
        Some("working") => Stage::Working,
        Some("done") => Stage::Done,
        Some("error") => Stage::Failed(TEXTS[lang].running.to_string()),
        _ => Stage::Welcome,
    };
    let shown = match (&stage, &shot) {
        (Stage::Done, _) => 1.0,
        (_, Some(s)) => s.fixed_progress.unwrap_or(0.0),
        _ => 0.0,
    };

    let viewport = egui::ViewportBuilder::default()
        .with_title(if mode == Mode::Install { "Anti Sun Setup" } else { "Anti Sun entfernen" })
        .with_app_id("anti-sun-setup")
        .with_inner_size([W, H])
        .with_resizable(false)
        .with_decorations(false)
        .with_transparent(true)
        .with_icon(Arc::new(logo::logo(64)));
    let options = eframe::NativeOptions { viewport, centered: true, ..Default::default() };

    // previews made on Linux show a Windows-style folder
    let dir = if shot.is_some() && cfg!(not(windows)) { PathBuf::from(r"C:\Users\you\AppData\Local\Programs\Anti Sun") } else { dir };
    let update = install::is_installed(&dir);
    eframe::run_native(
        "Anti Sun Setup",
        options,
        Box::new(move |cc| {
            let mut v = egui::Visuals::dark();
            v.panel_fill = Color32::TRANSPARENT;
            v.window_fill = Color32::TRANSPARENT;
            cc.egui_ctx.set_visuals(v);
            Ok(Box::new(Setup {
                mode,
                stage,
                lang,
                dir,
                desktop: true,
                delete_notes: false,
                update,
                job: Arc::default(),
                shown,
                work_started: 0.0,
                finished_at: None,
                shot,
            }))
        }),
    )
}

impl Setup {
    fn t(&self) -> &'static T {
        &TEXTS[self.lang]
    }

    fn start(&mut self, now: f64) {
        *self.job.lock().unwrap() = Job::default();
        self.stage = Stage::Working;
        self.shown = 0.0;
        self.work_started = now;
        self.finished_at = None;
        let job = self.job.clone();
        let (mode, dir, desktop, notes, lang) = (self.mode, self.dir.clone(), self.desktop, self.delete_notes, self.lang);
        std::thread::spawn(move || {
            let p = job.clone();
            let progress = move |v: f32| p.lock().unwrap().progress = v;
            let r = match mode {
                Mode::Install => install::install(&dir, desktop, &progress),
                Mode::Uninstall => install::uninstall(&dir, notes, &progress),
            };
            let r = r.map_err(|e| match e {
                install::Fail::Running => TEXTS[lang].running.to_string(),
                install::Fail::Other(m) => format!("{}\n{m}", TEXTS[lang].failed),
            });
            job.lock().unwrap().result = Some(r);
        });
    }

    /// Moon position relative to the sun for the current animation state.
    fn moon_offset(&self, hover: Vec2) -> Vec2 {
        let e = ease(self.shown);
        match self.mode {
            Mode::Install => match self.stage {
                Stage::Welcome | Stage::Failed(_) => MOON_REST + hover,
                _ => MOON_REST * (1.0 - e),
            },
            Mode::Uninstall => match self.stage {
                Stage::Welcome | Stage::Failed(_) => hover * 0.3,
                _ => MOON_GONE * e,
            },
        }
    }
}

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    // ease-in-out cubic
    if x < 0.5 { 4.0 * x * x * x } else { 1.0 - (-2.0 * x + 2.0).powi(3) / 2.0 }
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()), m(a.a(), b.a()))
}

fn alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a.clamp(0.0, 1.0) * 255.0) as u8)
}

/// Small deterministic pseudo-random numbers for the star field.
fn hash(i: u32) -> f32 {
    let mut x = i.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    x = ((x >> ((x >> 28) + 4)) ^ x).wrapping_mul(277_803_737);
    ((x >> 22) ^ x) as f32 / u32::MAX as f32
}

impl eframe::App for Setup {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        let t = now as f32;
        ctx.request_repaint();

        // ---- progress ----
        if self.stage == Stage::Working {
            if let Some(p) = self.shot.as_ref().and_then(|s| s.fixed_progress) {
                self.shown = p;
            } else {
                let (real, result) = {
                    let j = self.job.lock().unwrap();
                    (j.progress, j.result.clone())
                };
                let paced = ((now - self.work_started) / 2.8) as f32;
                let target = real.min(paced);
                self.shown += (target - self.shown) * 0.12;
                match result {
                    Some(Err(e)) => self.stage = Stage::Failed(e),
                    Some(Ok(())) if self.shown > 0.995 => {
                        self.shown = 1.0;
                        self.stage = Stage::Done;
                        self.finished_at = Some(now);
                    }
                    _ => {}
                }
            }
        }

        let painter = ui.painter().clone();
        let full = Rect::from_min_size(Pos2::ZERO, Vec2::new(W, H));

        // the whole shape can be dragged (it has no title bar)
        let bg = ui.interact(full, egui::Id::new("drag"), Sense::click_and_drag());
        if bg.drag_started() {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }

        // ---- shape: sky disc + panel, with a warm halo ----
        let eclipse = 1.0 - (self.moon_offset(Vec2::ZERO).length() / (SUN_R * 2.0)).clamp(0.0, 1.0);
        let halo = lerp_color(ORANGE, Color32::from_rgb(170, 190, 255), eclipse);
        for i in 0..10 {
            let a = 0.035 * (1.0 - i as f32 / 10.0);
            painter.circle_filled(CENTER, R + 1.0 + i as f32 * 1.6, alpha(halo, a));
            painter.rect_filled(PANEL.expand(1.0 + i as f32 * 1.6), CornerRadius::same(34 + i * 2), alpha(Color32::BLACK, a * 2.0));
        }
        painter.rect_filled(PANEL, CornerRadius::same(34), SPACE);
        for i in 0..40 {
            let k = i as f32 / 39.0;
            painter.circle_filled(CENTER, R * (1.0 - k * 0.75), lerp_color(SPACE, SPACE_CORE, k.powf(1.6)));
        }

        // ---- stars (fade as the sun comes out) ----
        let sun_light = 1.0 - eclipse;
        for i in 0..90u32 {
            let ang = hash(i * 3) * std::f32::consts::TAU;
            let dist = (0.25 + 0.72 * hash(i * 3 + 1).sqrt()) * (R - 8.0);
            let p = CENTER + Vec2::angled(ang) * dist;
            let tw = 0.55 + 0.45 * (t * (0.6 + hash(i * 3 + 2) * 2.0) + i as f32).sin();
            let vis = (0.25 + 0.75 * eclipse) * tw;
            painter.circle_filled(p, 0.5 + hash(i * 7) * 1.1, alpha(INK, vis * 0.9));
        }

        // ---- the sun ----
        let hover = ctx
            .input(|i| i.pointer.hover_pos())
            .map(|p| ((p - CENTER) * 0.05).clamp(Vec2::splat(-9.0), Vec2::splat(9.0)))
            .unwrap_or(Vec2::ZERO);
        let moon = CENTER + self.moon_offset(hover);

        // soft glow
        for i in 0..18 {
            let k = i as f32 / 17.0;
            painter.circle_filled(CENTER, SUN_R + 46.0 * (1.0 - k), alpha(ORANGE, 0.018 + 0.03 * k * sun_light));
        }
        // rays, slowly turning and breathing
        let rays = 18;
        for i in 0..rays {
            let a = t * 0.12 + i as f32 / rays as f32 * std::f32::consts::TAU;
            let long = if i % 2 == 0 { 26.0 } else { 15.0 };
            let len = long + 6.0 * (t * 1.3 + i as f32 * 0.9).sin();
            let base = SUN_R + 5.0;
            let w = 0.075;
            let pts = vec![
                CENTER + Vec2::angled(a - w) * base,
                CENTER + Vec2::angled(a) * (base + len * (0.4 + 0.6 * sun_light)),
                CENTER + Vec2::angled(a + w) * base,
            ];
            painter.add(Shape::convex_polygon(pts, alpha(GOLD, 0.25 + 0.6 * sun_light), Stroke::NONE));
        }
        // disc with a warm gradient (light from the upper left)
        for i in 0..28 {
            let k = i as f32 / 27.0;
            let c = CENTER + Vec2::new(-12.0, -14.0) * k;
            let col = lerp_color(Color32::from_rgb(255, 122, 61), Color32::from_rgb(255, 226, 140), k);
            painter.circle_filled(c, SUN_R * (1.0 - k * 0.8), col);
        }

        // corona – appears while the moon covers the sun
        let total = ((eclipse - 0.82) / 0.18).clamp(0.0, 1.0);
        if total > 0.0 {
            let pale = Color32::from_rgb(235, 240, 255);
            for i in 0..24 {
                let a = i as f32 / 24.0 * std::f32::consts::TAU + (t * 0.05);
                let len = 30.0 + 28.0 * hash(i as u32 + 99) + 8.0 * (t * 0.7 + i as f32).sin();
                let w = 0.03 + 0.03 * hash(i as u32 + 7);
                let pts = vec![
                    moon + Vec2::angled(a - w) * (SUN_R - 2.0),
                    moon + Vec2::angled(a) * (SUN_R + len),
                    moon + Vec2::angled(a + w) * (SUN_R - 2.0),
                ];
                painter.add(Shape::convex_polygon(pts, alpha(pale, 0.10 * total), Stroke::NONE));
            }
            for i in 0..14 {
                painter.circle_stroke(moon, SUN_R + 1.0 + i as f32 * 1.3, Stroke::new(1.6, alpha(pale, total * 0.22 * (1.0 - i as f32 / 14.0))));
            }
        }

        // the moon
        painter.circle_filled(moon, SUN_R + 1.5, MOON);
        painter.circle_stroke(moon, SUN_R + 1.5, Stroke::new(1.0, alpha(Color32::from_rgb(120, 110, 170), 0.25)));

        // diamond ring: a flash on the rim the moment the eclipse is total
        if let (Mode::Install, Some(f)) = (self.mode, self.finished_at) {
            let age = (now - f) as f32;
            let flash = (1.0 - age / 1.6).clamp(0.0, 1.0);
            if flash > 0.0 {
                let p = moon + Vec2::angled(-2.35) * (SUN_R + 2.0);
                for i in 0..16 {
                    painter.circle_filled(p, 2.0 + i as f32 * 2.2, alpha(Color32::WHITE, flash * 0.07));
                }
                painter.circle_filled(p, 3.5, alpha(Color32::WHITE, flash));
            }
        }

        // ---- top: languages + close ----
        let mut lx = CENTER.x - 58.0;
        for (i, code) in text::LANGS.iter().enumerate() {
            let r = Rect::from_center_size(Pos2::new(lx, 38.0), Vec2::new(28.0, 18.0));
            let resp = ui.interact(r, egui::Id::new(("lang", i)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            let col = if i == self.lang { GOLD } else if resp.hovered() { INK } else { MUTED };
            painter.text(r.center(), Align2::CENTER_CENTER, *code, FontId::monospace(11.0), col);
            if i == self.lang {
                painter.line_segment([r.center_bottom() + Vec2::new(-6.0, 1.0), r.center_bottom() + Vec2::new(6.0, 1.0)], Stroke::new(1.5, GOLD));
            }
            if resp.clicked() && self.stage != Stage::Working {
                self.lang = i;
            }
            lx += 39.0;
        }
        let close_c = Pos2::new(344.0, 58.0);
        let close = ui
            .interact(Rect::from_center_size(close_c, Vec2::splat(30.0)), egui::Id::new("close"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        painter.circle_filled(close_c, 14.0, if close.hovered() { FAINT } else { MOON });
        painter.circle_stroke(close_c, 14.0, Stroke::new(1.0, FAINT));
        let x = 4.5;
        let xc = if close.hovered() { INK } else { MUTED };
        painter.line_segment([close_c + Vec2::new(-x, -x), close_c + Vec2::new(x, x)], Stroke::new(1.6, xc));
        painter.line_segment([close_c + Vec2::new(-x, x), close_c + Vec2::new(x, -x)], Stroke::new(1.6, xc));
        if close.clicked() && self.stage != Stage::Working {
            self.quit(&ctx);
        }

        // ---- panel content ----
        let tx = self.t();
        let cx = CENTER.x;
        let mut y = 404.0;
        match (self.stage.clone(), self.mode) {
            (Stage::Welcome, mode) => {
                let (title, size) = if mode == Mode::Install { ("Anti Sun", 36.0) } else { (tx.remove_title, 28.0) };
                title_text(&painter, cx, y, title, size);
                y += 34.0;
                painter.text(Pos2::new(cx, y), Align2::CENTER_CENTER, format!("{}  ·  v{}", tx.tagline, install::VERSION), FontId::proportional(13.0), MUTED);
                y += 40.0;
                if mode == Mode::Install {
                    toggle(ui, &painter, y, tx.desktop, &mut self.desktop, GOLD, "desktop");
                    y += 36.0;
                    // folder
                    let folder = shorten(&self.dir.display().to_string(), 30);
                    let g = painter.layout_no_wrap(format!("{}  {}", tx.folder, folder), FontId::proportional(11.5), MUTED);
                    let lg = painter.layout_no_wrap(tx.change.to_string(), FontId::proportional(11.5), GOLD);
                    let total_w = g.size().x + 10.0 + lg.size().x;
                    let x0 = cx - total_w / 2.0;
                    painter.galley(Pos2::new(x0, y - g.size().y / 2.0), g.clone(), MUTED);
                    let lr = Rect::from_min_size(Pos2::new(x0 + g.size().x + 10.0, y - lg.size().y / 2.0), lg.size());
                    let lresp = ui.interact(lr.expand(4.0), egui::Id::new("change"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                    painter.galley(lr.min, lg, GOLD);
                    if lresp.hovered() {
                        painter.line_segment([lr.left_bottom(), lr.right_bottom()], Stroke::new(1.0, GOLD));
                    }
                    if lresp.clicked() {
                        if let Some(p) = rfd::FileDialog::new().set_directory(self.dir.parent().unwrap_or(&self.dir)).pick_folder() {
                            self.dir = install::own_folder(p);
                            self.update = install::is_installed(&self.dir);
                        }
                    }
                    y += 46.0;
                    let label = if self.update { tx.update } else { tx.install };
                    if big_button(ui, &painter, Pos2::new(cx, y), label, GOLD, t, "go") {
                        self.start(now);
                    }
                } else {
                    toggle(ui, &painter, y, tx.remove_notes, &mut self.delete_notes, DANGER, "notes");
                    y += 82.0;
                    let accent = if self.delete_notes { DANGER } else { Color32::from_rgb(196, 182, 255) };
                    if big_button(ui, &painter, Pos2::new(cx, y), tx.remove, accent, t, "go") {
                        self.start(now);
                    }
                }
            }
            (Stage::Working, mode) => {
                title_text(&painter, cx, y, "Anti Sun", 36.0);
                y += 34.0;
                let msg = if mode == Mode::Install { tx.working } else { tx.removing };
                painter.text(Pos2::new(cx, y), Align2::CENTER_CENTER, msg, FontId::proportional(13.0), MUTED);
                y += 70.0;
                // thin orbit-like progress line with a little "moon" riding on it
                let bar = Rect::from_center_size(Pos2::new(cx, y), Vec2::new(236.0, 4.0));
                painter.rect_filled(bar, CornerRadius::same(2), FAINT);
                let p = self.shown.clamp(0.0, 1.0);
                let filled = Rect::from_min_max(bar.min, Pos2::new(bar.min.x + bar.width() * p, bar.max.y));
                painter.rect_filled(filled, CornerRadius::same(2), GOLD);
                painter.circle_filled(Pos2::new(filled.max.x, bar.center().y), 7.0, MOON);
                painter.circle_stroke(Pos2::new(filled.max.x, bar.center().y), 7.0, Stroke::new(1.5, GOLD));
                y += 34.0;
                painter.text(Pos2::new(cx, y), Align2::CENTER_CENTER, format!("{:>3} %", (p * 100.0).round() as i32), FontId::monospace(12.0), MUTED);
            }
            (Stage::Done, mode) => {
                let title = if mode == Mode::Install { tx.done } else { tx.removed };
                title_text(&painter, cx, y, title, 36.0);
                y += 34.0;
                let sub = if mode == Mode::Install { tx.done_sub } else { tx.removed_sub };
                painter.text(Pos2::new(cx, y), Align2::CENTER_CENTER, sub, FontId::proportional(13.0), MUTED);
                y += 88.0;
                if mode == Mode::Install {
                    if big_button(ui, &painter, Pos2::new(cx, y), tx.open, GOLD, t, "open") {
                        install::launch(&self.dir);
                        self.quit(&ctx);
                    }
                    y += 50.0;
                    if text_link(ui, &painter, Pos2::new(cx, y), tx.close, "close2") {
                        self.quit(&ctx);
                    }
                } else if big_button(ui, &painter, Pos2::new(cx, y), tx.close, Color32::from_rgb(196, 182, 255), t, "close3") {
                    self.quit(&ctx);
                }
            }
            (Stage::Failed(msg), _) => {
                title_text(&painter, cx, y, "Hm.", 36.0);
                y += 30.0;
                let g = painter.layout(msg, FontId::proportional(13.0), DANGER, 270.0);
                let h = g.size().y;
                painter.galley(Pos2::new(cx - g.size().x / 2.0, y), g, DANGER);
                y += h + 50.0;
                if big_button(ui, &painter, Pos2::new(cx, y.max(546.0)), tx.retry, GOLD, t, "retry") {
                    self.start(now);
                }
            }
        }

        self.screenshot(&ctx);
    }
}

impl Setup {
    fn quit(&self, ctx: &egui::Context) {
        // the hidden cleanup waits until this process is gone, then removes the folder
        if self.mode == Mode::Uninstall && self.stage == Stage::Done && self.shot.is_none() {
            install::remove_folder_after_exit(&self.dir);
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    fn screenshot(&mut self, ctx: &egui::Context) {
        let Some(job) = &mut self.shot else { return };
        job.frames += 1;
        if job.frames >= 90 && !job.requested {
            job.requested = true;
            let (path, done) = (job.path.clone(), job.done.clone());
            ctx.request_screenshot(move |img| {
                let [w, h] = img.size;
                let mut buf = Vec::with_capacity(w * h * 4);
                for p in &img.pixels {
                    buf.extend_from_slice(&p.to_srgba_unmultiplied());
                }
                let _ = image::save_buffer(&path, &buf, w as u32, h as u32, image::ColorType::Rgba8);
                done.store(true, std::sync::atomic::Ordering::SeqCst);
            });
        }
        if job.done.load(std::sync::atomic::Ordering::SeqCst) {
            std::process::exit(0);
        }
    }
}

fn title_text(painter: &egui::Painter, cx: f32, y: f32, s: &str, size: f32) {
    // a faint warm shadow under the title
    painter.text(Pos2::new(cx, y + 2.0), Align2::CENTER_CENTER, s, FontId::proportional(size), alpha(ORANGE, 0.25));
    painter.text(Pos2::new(cx, y), Align2::CENTER_CENTER, s, FontId::proportional(size), INK);
}

fn shorten(s: &str, max: usize) -> String {
    let n = s.chars().count();
    if n <= max {
        s.to_string()
    } else {
        format!("…{}", s.chars().skip(n - max + 1).collect::<String>())
    }
}

/// A round switch with its label, centred as one row.
fn toggle(ui: &mut egui::Ui, painter: &egui::Painter, y: f32, label: &str, on: &mut bool, accent: Color32, id: &str) {
    let font = FontId::proportional(13.5);
    let g = painter.layout_no_wrap(label.to_string(), font, INK);
    let sw = Vec2::new(38.0, 22.0);
    let total = sw.x + 12.0 + g.size().x;
    let x0 = CENTER.x - total / 2.0;
    let sr = Rect::from_min_size(Pos2::new(x0, y - sw.y / 2.0), sw);
    let row = Rect::from_min_max(sr.min, Pos2::new(x0 + total, sr.max.y)).expand(4.0);
    let resp = ui.interact(row, egui::Id::new(id), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    if resp.clicked() {
        *on = !*on;
    }
    let k = ui.ctx().animate_bool(egui::Id::new((id, "anim")), *on);
    painter.rect_filled(sr, CornerRadius::same(11), lerp_color(FAINT, accent, k));
    let knob = Pos2::new(sr.min.x + 11.0 + (sw.x - 22.0) * k, sr.center().y);
    // the knob is a tiny eclipse: a moon that slides over when switched off
    painter.circle_filled(knob, 8.0, if resp.hovered() { Color32::WHITE } else { INK });
    painter.circle_filled(knob + Vec2::new(5.0 * (1.0 - k), -3.0 * (1.0 - k)), 7.0 * (1.0 - k), lerp_color(FAINT, accent, k));
    painter.galley(Pos2::new(sr.max.x + 12.0, y - g.size().y / 2.0), g, INK);
}

/// The main pill button with a breathing glow.
fn big_button(ui: &mut egui::Ui, painter: &egui::Painter, c: Pos2, label: &str, accent: Color32, t: f32, id: &str) -> bool {
    let size = Vec2::new(232.0, 48.0);
    let r = Rect::from_center_size(c, size);
    let resp = ui.interact(r, egui::Id::new(id), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let hov = ui.ctx().animate_bool(egui::Id::new((id, "hover")), resp.hovered());
    let breathe = 0.5 + 0.5 * (t * 2.0).sin();
    for i in 0..10 {
        let g = 2.0 + i as f32 * 2.2;
        painter.rect_filled(r.expand(g), CornerRadius::same((24.0 + g) as u8), alpha(accent, (0.018 + 0.012 * breathe + 0.03 * hov) * (1.0 - i as f32 / 10.0)));
    }
    let r = r.expand(hov * 2.0);
    painter.rect_filled(r, CornerRadius::same(26), accent);
    // light on the upper half
    let top = Rect::from_min_max(r.min + Vec2::new(10.0, 3.0), Pos2::new(r.max.x - 10.0, r.center().y));
    painter.rect_filled(top, CornerRadius::same(18), alpha(Color32::WHITE, 0.16 + 0.08 * hov));
    painter.text(r.center(), Align2::CENTER_CENTER, label, FontId::proportional(17.0), BUTTON_TEXT);
    resp.clicked()
}

fn text_link(ui: &mut egui::Ui, painter: &egui::Painter, c: Pos2, label: &str, id: &str) -> bool {
    let g = painter.layout_no_wrap(label.to_string(), FontId::proportional(13.0), MUTED);
    let r = Rect::from_center_size(c, g.size());
    let resp = ui.interact(r.expand(6.0), egui::Id::new(id), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let col = if resp.hovered() { INK } else { MUTED };
    painter.galley(r.min, g, col);
    if resp.hovered() {
        painter.line_segment([r.left_bottom(), r.right_bottom()], Stroke::new(1.0, col));
    }
    resp.clicked()
}
