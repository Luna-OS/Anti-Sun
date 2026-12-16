//! The Anti Sun window: one note at a time, a hover toolbar on top,
//! nine slotted notes, keywords, slash commands, timer, search and settings.

use crate::calc::{self, LineResult};
use crate::commands::{self, Outcome};
use crate::store::{self, Note, NoteFile, Settings, SLOT_COUNT};
use crate::style::{self, Keyword, StyleCtx};
use crate::theme::{self, Theme};
use crate::timer::{self, Timer};
use crate::i18n::tr;
use eframe::egui::{
    self, text::CCursor, text_selection::CCursorRange, Align2, Color32, CornerRadius, FontFamily, FontId, Id, Key,
    KeyboardShortcut, Modifiers, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const PLANETS: [&str; SLOT_COUNT] = ["Merkur", "Venus", "Erde", "Mars", "Jupiter", "Saturn", "Uranus", "Neptun", "Pluto"];
const PLANET_COLORS: [(u8, u8, u8); SLOT_COUNT] = [
    (150, 150, 155),
    (222, 184, 120),
    (70, 140, 220),
    (210, 90, 60),
    (214, 160, 110),
    (230, 205, 140),
    (130, 210, 220),
    (70, 100, 220),
    (190, 170, 160),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum View {
    Stack(usize),
    Slot(u8),
}

#[derive(PartialEq, Clone, Copy)]
enum Overlay {
    None,
    Search,
    Settings,
    Help,
}

pub struct ScreenshotJob {
    pub path: std::path::PathBuf,
    pub frames: u32,
    pub requested: bool,
    pub done: Arc<AtomicBool>,
}

pub struct AntiSun {
    data: NoteFile,
    settings: Settings,
    themes: Vec<Theme>,
    view: View,
    overlay: Overlay,
    search_query: String,
    search_sel: usize,
    settings_tab: u8,
    timer: Option<Timer>,
    alert: Option<(String, Instant)>,
    toast: Option<(String, Instant)>,
    dirty: bool,
    last_save: Instant,
    last_activity: Instant,
    was_focused: bool,
    autopaste: Option<(u64, String, String)>,
    clipboard: Option<arboard::Clipboard>,
    last_clip_poll: Instant,
    pending_cursor: Option<usize>,
    swipe_acc: f32,
    swipe_cooldown: Instant,
    shot: Option<ScreenshotJob>,
    persist: bool,
    pinned: bool,
    applied_pin: Option<bool>,
    focus_editor: bool,
    theme_error: Option<String>,
    confirm_empty_void: bool,
}

fn editor_id() -> Id {
    Id::new("anti-sun-editor")
}

impl AntiSun {
    pub fn new(cc: &eframe::CreationContext<'_>, shot: Option<ScreenshotJob>) -> Self {
        let persist = shot.is_none();

        let (data, settings) = if persist {
            let mut d = match store::load_notes() {
                Ok(d) => d,
                Err(e) => {
                    let _ = e;
                    NoteFile::default()
                }
            };
            let s = store::load_settings();
            crate::i18n::set_language(&s.language);
            if d.notes.is_empty() {
                d = tutorial_notes();
            }
            (d, s)
        } else {
            let s = Settings::default();
            crate::i18n::set_language(&s.language);
            (demo_notes(), s)
        };
        let mut app = AntiSun {
            data,
            pinned: settings.always_on_top && settings.restore_pin,
            settings,
            themes: vec![],
            view: View::Stack(0),
            overlay: Overlay::None,
            search_query: String::new(),
            search_sel: 0,
            settings_tab: 0,
            timer: None,
            alert: None,
            toast: None,
            dirty: false,
            last_save: Instant::now(),
            last_activity: Instant::now(),
            was_focused: true,
            autopaste: None,
            clipboard: None,
            last_clip_poll: Instant::now(),
            pending_cursor: None,
            swipe_acc: 0.0,
            swipe_cooldown: Instant::now(),
            shot,
            persist,
            applied_pin: None,
            focus_editor: true,
            theme_error: None,
            confirm_empty_void: false,
        };
        app.reload_themes();
        app.purge_void();
        if app.persist && !app.settings.seen_tutorial {
            app.insert_tutorial();
        }
        if app.persist && app.settings.start_with_new_note {
            app.new_note();
        }
        load_system_fonts(&cc.egui_ctx);
        let mut style = (*cc.egui_ctx.global_style()).clone();
        style.spacing.item_spacing = Vec2::new(6.0, 4.0);
        cc.egui_ctx.set_global_style(style);
        app
    }

    // ------------------------------------------------------------ themes

    fn reload_themes(&mut self) {
        let mut v = theme::builtin();
        if self.persist {
            let dir = store::themes_dir();
            let _ = std::fs::create_dir_all(&dir);
            let light = v.iter().find(|t| t.name == "Vancouver").cloned().unwrap_or_else(|| v[0].clone());
            let dark = v.iter().find(|t| t.name == "Nachtfahrt").cloned().unwrap_or_else(|| v[0].clone());
            if let Ok(rd) = std::fs::read_dir(&dir) {
                for e in rd.flatten() {
                    let p = e.path();
                    if p.extension().and_then(|x| x.to_str()).map(|x| x.eq_ignore_ascii_case("json")) == Some(true) {
                        let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("Eigenes Theme").to_string();
                        if let Ok(txt) = std::fs::read_to_string(&p) {
                            match theme::from_json(&txt, &stem, &light, &dark) {
                                Ok(t) => {
                                    v.retain(|o| o.name != t.name);
                                    v.push(t)
                                }
                                Err(e) => self.theme_error = Some(format!("{stem}: {e}")),
                            }
                        }
                    }
                }
            }
        }
        self.themes = v;
    }

    fn theme_named(&self, name: &str) -> Theme {
        self.themes
            .iter()
            .find(|t| t.name == name)
            .or_else(|| self.themes.iter().find(|t| t.name == "Nachtfahrt"))
            .cloned()
            .unwrap_or_else(|| self.themes[0].clone())
    }

    fn current_theme(&self, ctx: &egui::Context) -> Theme {
        let s = &self.settings;
        let dark = ctx.system_theme().map(|t| t == egui::Theme::Dark).unwrap_or(true);
        let in_slot = matches!(self.view, View::Slot(_));
        if in_slot && s.slotted_own_theme {
            return self.theme_named(if dark || !s.follow_system { &s.slotted_dark_theme } else { &s.slotted_light_theme });
        }
        if s.follow_system {
            self.theme_named(if dark { &s.dark_theme } else { &s.light_theme })
        } else {
            self.theme_named(&s.theme)
        }
    }

    // ------------------------------------------------------------ notes

    fn stack_indices(&self) -> Vec<usize> {
        self.data
            .notes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.slot.is_none() && n.deleted_at.is_none() && !n.archived)
            .map(|(i, _)| i)
            .collect()
    }

    fn slot_index(&self, slot: u8) -> Option<usize> {
        self.data.notes.iter().position(|n| n.slot == Some(slot) && n.deleted_at.is_none())
    }

    fn current_index(&mut self) -> usize {
        match self.view {
            View::Stack(i) => {
                let st = self.stack_indices();
                if st.is_empty() {
                    let id = self.next_id();
                    self.data.notes.insert(0, Note::new(id, ""));
                    self.view = View::Stack(0);
                    return 0;
                }
                let i = i.min(st.len() - 1);
                self.view = View::Stack(i);
                st[i]
            }
            View::Slot(s) => match self.slot_index(s) {
                Some(i) => i,
                None => {
                    let id = self.next_id();
                    let mut n = Note::new(id, "");
                    n.slot = Some(s);
                    self.data.notes.push(n);
                    self.data.notes.len() - 1
                }
            },
        }
    }

    fn next_id(&mut self) -> u64 {
        self.data.next_id = self.data.next_id.max(self.data.notes.iter().map(|n| n.id).max().unwrap_or(0)) + 1;
        self.data.next_id
    }

    fn new_note(&mut self) {
        if let View::Slot(_) = self.view {
            self.view = View::Stack(0);
        }
        let st = self.stack_indices();
        if let Some(&front) = st.first() {
            if self.data.notes[front].content.trim().is_empty() {
                self.view = View::Stack(0);
                self.focus_editor = true;
                return;
            }
        }
        let id = self.next_id();
        let pos = st.first().copied().unwrap_or(0);
        self.data.notes.insert(pos, Note::new(id, ""));
        self.view = View::Stack(0);
        self.dirty = true;
        self.focus_editor = true;
    }

    fn go(&mut self, delta: i32) {
        match self.view {
            View::Stack(i) => {
                let n = self.stack_indices().len() as i32;
                let ni = (i as i32 + delta).clamp(0, (n - 1).max(0));
                if ni as usize != i {
                    self.view = View::Stack(ni as usize);
                    self.pending_cursor = Some(usize::MAX);
                }
            }
            View::Slot(s) => {
                let ns = (s as i32 - delta).clamp(1, SLOT_COUNT as i32) as u8;
                self.view = View::Slot(ns);
                self.pending_cursor = Some(usize::MAX);
            }
        }
        self.focus_editor = true;
    }

    fn delete_current(&mut self) {
        let idx = self.current_index();
        if self.data.notes[idx].content.trim().is_empty() && self.data.notes[idx].slot.is_none() {
            self.data.notes.remove(idx);
        } else {
            self.data.notes[idx].deleted_at = Some(store::now());
            self.toast(tr("In die Leere geschickt (Einstellungen → Leere zum Zurückholen)"));
        }
        if let View::Stack(i) = self.view {
            let n = self.stack_indices().len();
            self.view = View::Stack(i.min(n.saturating_sub(1)));
        }
        self.dirty = true;
        self.focus_editor = true;
    }

    fn promote_current(&mut self) {
        match self.view {
            View::Slot(_) => self.toast(tr("Gesteckte Notizen bleiben in ihrem Platz")),
            View::Stack(0) => self.toast(tr("Die Notiz ist schon vorne")),
            View::Stack(_) => {
                let idx = self.current_index();
                let n = self.data.notes.remove(idx);
                let front = self.stack_indices().first().copied().unwrap_or(0);
                self.data.notes.insert(front, n);
                self.view = View::Stack(0);
                self.dirty = true;
                self.toast(tr("Nach vorne geholt"));
            }
        }
    }

    /// Moves the current stack note into a slot (or back into the stack).
    fn toggle_slot_for_current(&mut self, slot: u8) {
        let idx = self.current_index();
        if self.data.notes[idx].slot.is_some() {
            self.data.notes[idx].slot = None;
            let n = self.data.notes.remove(idx);
            let front = self.stack_indices().first().copied().unwrap_or(0);
            self.data.notes.insert(front, n);
            self.view = View::Stack(0);
            self.toast(tr("Zurück in den Stapel gelegt"));
        } else {
            if let Some(other) = self.slot_index(slot) {
                if self.data.notes[other].content.trim().is_empty() {
                    self.data.notes.remove(other);
                } else {
                    self.toast(&format!("Platz {} ({}) ist belegt", slot, PLANETS[slot as usize - 1]));
                    return;
                }
            }
            let idx = self.current_index();
            self.data.notes[idx].slot = Some(slot);
            self.view = View::Slot(slot);
            self.toast(&format!("In Platz {} ({}) gesteckt", slot, PLANETS[slot as usize - 1]));
        }
        self.dirty = true;
    }

    fn purge_void(&mut self) {
        let limit = self.settings.void_days as i64 * 86400;
        if limit > 0 {
            let now = store::now();
            self.data.notes.retain(|n| n.deleted_at.is_none_or(|d| now - d < limit));
        }
    }

    fn toast(&mut self, s: &str) {
        self.toast = Some((s.to_string(), Instant::now()));
    }

    fn save(&mut self) {
        if self.persist {
            store::save_notes(&self.data);
            store::save_settings(&self.settings);
        }
        self.dirty = false;
        self.last_save = Instant::now();
    }

    // ------------------------------------------------------------ keyboard

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let cmd = Modifiers::COMMAND;
        let cs = Modifiers::COMMAND | Modifiers::SHIFT;
        let take = |m: Modifiers, k: Key| take_key(ctx, m, k);
        if take(cmd, Key::N) {
            self.new_note();
        }
        if take(cmd, Key::D) {
            self.delete_current();
        }
        if take(cmd, Key::F) {
            self.overlay = if self.overlay == Overlay::Search { Overlay::None } else { Overlay::Search };
            self.search_sel = 0;
        }
        if take(cmd, Key::P) {
            self.pinned = !self.pinned;
            self.settings.always_on_top = self.pinned;
            self.dirty = true;
            self.toast(if self.pinned { "Immer im Vordergrund" } else { "Nicht mehr angeheftet" });
        }
        if take(cmd, Key::Comma) {
            self.overlay = if self.overlay == Overlay::Settings { Overlay::None } else { Overlay::Settings };
        }
        if take(cmd, Key::OpenBracket) || take(cmd, Key::PageUp) || take(Modifiers::ALT, Key::ArrowLeft) {
            self.go(1);
        }
        if take(cmd, Key::CloseBracket) || take(cmd, Key::PageDown) || take(Modifiers::ALT, Key::ArrowRight) {
            self.go(-1);
        }
        if take(cs, Key::Num1) || take(cs, Key::Exclamationmark) {
            self.promote_current();
        }
        if take(cmd, Key::Num1) {
            self.view = View::Stack(0);
            self.focus_editor = true;
        }
        if take(cmd, Key::E) {
            self.export_current();
        }
        if take(Modifiers::NONE, Key::F1) || take(cmd, Key::H) || take(cmd, Key::Slash) {
            self.overlay = if self.overlay == Overlay::Help { Overlay::None } else { Overlay::Help };
        }
        let digits = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8, Key::Num9];
        for (i, k) in digits.iter().enumerate() {
            if take(Modifiers::ALT | Modifiers::SHIFT, *k) {
                self.toggle_slot_for_current(i as u8 + 1);
            }
            if take(Modifiers::ALT, *k) {
                self.view = View::Slot(i as u8 + 1);
                self.focus_editor = true;
                self.pending_cursor = Some(usize::MAX);
            }
        }
        if take(Modifiers::ALT, Key::Num0) {
            self.view = match self.view {
                View::Stack(_) => View::Slot(1),
                View::Slot(_) => View::Stack(0),
            };
            self.focus_editor = true;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            if self.overlay != Overlay::None {
                self.overlay = Overlay::None;
                self.focus_editor = true;
            } else if self.alert.is_some() {
                self.alert = None;
            } else if self.autopaste.is_some() {
                self.autopaste = None;
                self.toast(tr("AutoPaste gestoppt"));
            } else if self.timer.is_some() {
                self.timer = None;
                self.toast(tr("Timer gestoppt"));
            }
        }
    }

    fn export_current(&mut self) {
        let idx = self.current_index();
        let content = self.data.notes[idx].content.clone();
        let first: String = content
            .lines()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("Notiz")
            .chars()
            .filter(|c| !"/:\\?%*|\"<>!@#$^&()[]{};'`~".contains(*c))
            .take(40)
            .collect();
        let name = format!("{}.md", first.trim());
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name(name)
            .add_filter("Markdown", &["md"])
            .add_filter("Text", &["txt"])
            .save_file()
        {
            match std::fs::write(&path, content) {
                Ok(_) => self.toast(tr("Exportiert")),
                Err(e) => self.toast(&format!("Export fehlgeschlagen: {e}")),
            }
        }
    }

    // ------------------------------------------------------------ enter handling

    /// Called after a newline was typed. `nl_char` is the char index of the new '\n'.
    fn on_enter(&mut self, ctx: &egui::Context, idx: usize, nl_char: usize) {
        let text = self.data.notes[idx].content.clone();
        let chars: Vec<char> = text.chars().collect();
        if nl_char >= chars.len() {
            return;
        }
        let line_start = chars[..nl_char].iter().rposition(|c| *c == '\n').map(|p| p + 1).unwrap_or(0);
        let line: String = chars[line_start..nl_char].iter().collect();
        let prefix: String = chars[..line_start].iter().collect();
        let suffix: String = chars[nl_char + 1..].iter().collect();
        let line_no = prefix.matches('\n').count();
        let kw = if self.settings.disable_keywords { Keyword::None } else { style::keyword_of(&text).0 };

        // AutoPaste: "paste" on the first line + Enter
        if line_no == 0 && kw == Keyword::Paste {
            let delim = line
                .trim()
                .strip_prefix("paste(")
                .and_then(|r| r.strip_suffix(')'))
                .map(|s| s.to_string())
                .unwrap_or_else(|| "\n".into());
            let id = self.data.notes[idx].id;
            if self.clipboard.is_none() {
                self.clipboard = arboard::Clipboard::new().ok();
            }
            let current = self.clipboard.as_mut().and_then(|c| c.get_text().ok()).unwrap_or_default();
            self.autopaste = Some((id, current, delim));
            self.toast(tr("AutoPaste läuft – alles, was du kopierst, landet hier. ESC stoppt."));
            return;
        }

        // timer commands work on any line
        if let Some(res) = timer::parse(&line) {
            match res {
                Ok(timer::Command::Start(t)) => self.timer = Some(t),
                Ok(timer::Command::PauseResume) => {
                    if let Some(t) = &mut self.timer {
                        t.toggle_pause();
                    }
                }
                Ok(timer::Command::Restart) => {
                    if let Some(t) = &mut self.timer {
                        t.restart();
                    }
                }
                Ok(timer::Command::Stop) => self.timer = None,
                Err(e) => self.toast(&e),
            }
            return;
        }

        // slash commands
        if let Some((before, name, args)) = commands::detect(&line) {
            let mid = if before.is_empty() { String::new() } else { format!("{before}\n") };
            let rest_text = format!("{prefix}{mid}{suffix}");
            let rest_text = rest_text.trim_end_matches('\n').to_string();
            let date_format = self.settings.date_format.clone();
            let templates = self.settings.custom_templates.clone();
            let cx = commands::Ctx { line_before: &before, text: &rest_text, date_format: &date_format, templates: &templates };
            match commands::run(&name, &args, &cx) {
                Ok(Outcome::Insert(s)) => {
                    let new_line = if before.is_empty() { s } else { format!("{before} {s}") };
                    self.pending_cursor = Some(prefix.chars().count() + new_line.chars().count() + 1);
                    self.data.notes[idx].content = format!("{prefix}{new_line}\n{suffix}");
                }
                Ok(Outcome::ReplaceLine(s)) => {
                    self.pending_cursor = Some(prefix.chars().count() + s.chars().count() + 1);
                    self.data.notes[idx].content = format!("{prefix}{s}\n{suffix}");
                }
                Ok(Outcome::ReplaceAll(s)) => {
                    self.pending_cursor = Some(s.chars().count());
                    self.data.notes[idx].content = s;
                }
                Ok(Outcome::OpenUrl(u)) => {
                    let sep = if before.is_empty() { "" } else { "\n" };
                    self.pending_cursor = Some(prefix.chars().count() + before.chars().count() + sep.len());
                    self.data.notes[idx].content = format!("{prefix}{before}{sep}{suffix}");
                    ctx.open_url(egui::OpenUrl::new_tab(u));
                }
                Err(e) => {
                    self.data.notes[idx].content = format!("{prefix}{line}{suffix}");
                    self.pending_cursor = Some(nl_char);
                    self.toast(&e);
                }
            }
            return;
        }

        let trimmed = line.trim_start().to_string();
        let indent: String = line.chars().take_while(|c| *c == ' ' || *c == '\t').collect();
        let mut new_line = line.clone();
        let mut continuation = String::new();

        // "[] text" becomes a checkbox
        if trimmed.starts_with("[] ") || trimmed.starts_with("[ ] ") {
            new_line = format!("{indent}- [ ] {}", trimmed.split_once("] ").map(|x| x.1).unwrap_or(""));
        }
        // "/x" at the end checks an item
        if line_no > 0 && new_line.trim_end().ends_with("/x") {
            let body = new_line.trim_end().trim_end_matches("/x").trim_end().to_string();
            let body_trim = body.trim_start();
            let content = body_trim.strip_prefix("- [ ] ").or_else(|| body_trim.strip_prefix("- [x] ")).unwrap_or(body_trim);
            new_line = format!("{indent}- [x] {content}");
        }
        // list keyword: every line is an item
        let new_trim = new_line.trim_start().to_string();
        if kw == Keyword::List && line_no > 0 && !new_trim.is_empty() && !new_trim.starts_with('#') && style::checkbox_prefix(&new_line).is_none() {
            new_line = format!("{indent}- [ ] {new_trim}");
        }
        // continue lists
        if style::checkbox_prefix(&new_line).is_some() {
            if new_line.trim() == "- [ ]" {
                new_line = String::new();
            } else if kw != Keyword::List {
                continuation = format!("{indent}- [ ] ");
            }
        } else if (new_trim.starts_with("- ") || new_trim.starts_with("• ") || new_trim.starts_with("* ")) && kw != Keyword::List {
            let marker: String = new_trim.chars().take(2).collect();
            if new_trim.chars().count() <= 2 {
                new_line = String::new();
            } else {
                continuation = format!("{indent}{marker}");
            }
        } else if let Some(n) = numbered(&new_trim) {
            let body = new_trim.split_once(". ").map(|x| x.1).unwrap_or("");
            if body.trim().is_empty() {
                new_line = String::new();
            } else {
                continuation = format!("{indent}{}. ", n + 1);
            }
        } else if !indent.is_empty() && !new_trim.is_empty() {
            continuation = indent.clone();
        }
        if new_line != line || !continuation.is_empty() {
            self.pending_cursor = Some(prefix.chars().count() + new_line.chars().count() + 1 + continuation.chars().count());
            self.data.notes[idx].content = format!("{prefix}{new_line}\n{continuation}{suffix}");
        }
        if self.settings.checked_to_bottom && new_line.trim_start().starts_with("- [x]") && line != new_line {
            self.sort_checked(idx);
        }
    }

    fn sort_checked(&mut self, idx: usize) {
        let text = self.data.notes[idx].content.clone();
        let mut out: Vec<String> = vec![];
        let mut block: Vec<String> = vec![];
        fn flush(block: &mut Vec<String>, out: &mut Vec<String>) {
            let (un, ch): (Vec<String>, Vec<String>) =
                block.drain(..).partition(|l| !matches!(style::checkbox_prefix(l), Some((_, true))));
            out.extend(un);
            out.extend(ch);
        }
        for l in text.split('\n') {
            if style::checkbox_prefix(l).is_some() {
                block.push(l.to_string());
            } else {
                flush(&mut block, &mut out);
                out.push(l.to_string());
            }
        }
        flush(&mut block, &mut out);
        self.data.notes[idx].content = out.join("\n");
    }

    fn toggle_checkbox(&mut self, idx: usize, line_no: usize) {
        let text = self.data.notes[idx].content.clone();
        let mut lines: Vec<String> = text.split('\n').map(String::from).collect();
        if let Some(l) = lines.get_mut(line_no) {
            if let Some((_, checked)) = style::checkbox_prefix(l) {
                let indent: String = l.chars().take_while(|c| *c == ' ' || *c == '\t').collect();
                let body: String = l.chars().skip(indent.chars().count() + 6).collect();
                *l = format!("{indent}- [{}] {body}", if checked { " " } else { "x" });
            }
        }
        self.data.notes[idx].content = lines.join("\n");
        self.data.notes[idx].modified = store::now();
        if self.settings.checked_to_bottom {
            self.sort_checked(idx);
        }
        self.dirty = true;
    }

    // ------------------------------------------------------------ background work

    fn tick(&mut self, ctx: &egui::Context) {
        let mut ring: Option<String> = None;
        if let Some(t) = &mut self.timer {
            if let Some(ev) = t.tick() {
                match ev {
                    timer::Event::CountdownDone(title) => {
                        ring = Some(if title.is_empty() { tr("Dein Countdown ist abgelaufen.").to_string() } else { format!("„{title}“ ist abgelaufen.") });
                        self.timer = None;
                    }
                    timer::Event::PomodoroSwitch { to_break } => {
                        ring = Some(if to_break { tr("Zeit für eine Pause ☕").into() } else { tr("Zurück an die Arbeit 🍅").into() });
                    }
                }
            }
            ctx.request_repaint_after(Duration::from_millis(200));
        }
        if let Some(msg) = ring {
            self.ring(ctx, &msg);
        }
        if let Some((id, last, delim)) = self.autopaste.clone() {
            if self.last_clip_poll.elapsed() > Duration::from_millis(400) {
                self.last_clip_poll = Instant::now();
                if self.clipboard.is_none() {
                    self.clipboard = arboard::Clipboard::new().ok();
                }
                if let Some(txt) = self.clipboard.as_mut().and_then(|c| c.get_text().ok()) {
                    if txt != last && !txt.trim().is_empty() {
                        if let Some(n) = self.data.notes.iter_mut().find(|n| n.id == id) {
                            let only_keyword = !n.content.trim_end().contains('\n');
                            let sep = if only_keyword || delim == "\n" {
                                if n.content.ends_with('\n') { String::new() } else { "\n".into() }
                            } else {
                                delim.clone()
                            };
                            n.content.push_str(&sep);
                            n.content.push_str(txt.trim_end());
                            n.modified = store::now();
                            self.dirty = true;
                            self.pending_cursor = Some(usize::MAX);
                        }
                        self.autopaste = Some((id, txt, delim));
                    }
                }
            }
            ctx.request_repaint_after(Duration::from_millis(400));
        }
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
        if focused && !self.was_focused {
            let mins = self.settings.new_note_after_min;
            if mins > 0 && self.last_activity.elapsed() > Duration::from_secs(mins as u64 * 60) {
                self.new_note();
            }
        }
        if !focused && self.was_focused {
            self.last_activity = Instant::now();
        }
        self.was_focused = focused;
        if self.applied_pin != Some(self.pinned) && self.shot.is_none() {
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(if self.pinned {
                egui::WindowLevel::AlwaysOnTop
            } else {
                egui::WindowLevel::Normal
            }));
            self.applied_pin = Some(self.pinned);
        }
        if self.dirty && self.last_save.elapsed() > Duration::from_millis(800) {
            self.save();
        }
        if self.dirty {
            ctx.request_repaint_after(Duration::from_millis(900));
        }
        if let Some((_, t)) = &self.toast {
            if t.elapsed() > Duration::from_millis(2600) {
                self.toast = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(100));
            }
        }
    }

    fn ring(&mut self, ctx: &egui::Context, msg: &str) {
        if self.settings.timer_fullscreen_alert {
            self.alert = Some((msg.to_string(), Instant::now()));
        } else {
            self.toast(msg);
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(egui::UserAttentionType::Informational));
        if self.settings.timer_sound && self.shot.is_none() {
            beep();
        }
    }

    // ------------------------------------------------------------ drawing

    /// Borderless window: the top strip moves the window; the buttons appear only while the
    /// mouse is over the top part ("mouse over the top part … to click cool sci-fi buttons").
    fn top_bar(&mut self, ui: &mut egui::Ui, th: &Theme) {
        let ctx = ui.ctx().clone();
        let screen = ctx.content_rect();
        let strip = Rect::from_min_size(screen.min, Vec2::new(screen.width(), 30.0));
        let drag = ui.interact(strip, Id::new("drag-strip"), Sense::click_and_drag());
        if drag.drag_started() {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        let hovered = ctx.input(|i| i.pointer.hover_pos()).is_some_and(|p| strip.expand(2.0).contains(p)) && self.overlay == Overlay::None;
        if !hovered {
            // only the running timer stays visible
            let mut toggle_pause = false;
            let mut stop = false;
            if let Some(t) = &self.timer {
                let txt = format!("{}{}", t.display(), if t.paused() { " ⏸" } else { "" });
                egui::Area::new(Id::new("timer-label"))
                    .order(egui::Order::Foreground)
                    .anchor(Align2::RIGHT_TOP, Vec2::new(-10.0, 6.0))
                    .show(&ctx, |ui| {
                        let r = ui.add(
                            egui::Label::new(egui::RichText::new(txt).size(13.0).color(th.accent3()).family(FontFamily::Monospace))
                                .sense(Sense::click()),
                        );
                        let r = r.on_hover_text(tr("Klicken: Pause · Doppelklick: Stopp"));
                        if r.double_clicked() {
                            stop = true;
                        } else if r.clicked() {
                            toggle_pause = true;
                        }
                    });
            }
            if stop {
                self.timer = None;
            } else if toggle_pause {
                if let Some(t) = &mut self.timer {
                    t.toggle_pause();
                }
            }
            return;
        }
        let mut close = false;
        egui::Area::new(Id::new("toolbar"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(&ctx, |ui| {
                // the empty part of the bar moves the window
                let bar = Rect::from_min_size(screen.min, Vec2::new(screen.width(), 30.0));
                let drag = ui.interact(bar, Id::new("toolbar-drag"), Sense::click_and_drag());
                if drag.drag_started() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                ui.painter().rect_filled(bar, CornerRadius::ZERO, th.background());
                ui.scope_builder(egui::UiBuilder::new().max_rect(bar.shrink2(Vec2::new(8.0, 4.0))), |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        if icon_button(ui, Icon::Close, th, 1.0).on_hover_text(tr("Schließen")).clicked() {
                            close = true;
                        }
                        ui.add_space(4.0);
                        if icon_button(ui, Icon::Prev, th, 1.0).on_hover_text(tr("Vorherige Notiz (Alt+←)")).clicked() {
                            self.go(1);
                        }
                        if icon_button(ui, Icon::Next, th, 1.0).on_hover_text(tr("Nächste Notiz (Alt+→)")).clicked() {
                            self.go(-1);
                        }
                        if icon_button(ui, Icon::New, th, 1.0).on_hover_text(tr("Neue Notiz (Strg+N)")).clicked() {
                            self.new_note();
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if icon_button(ui, Icon::Settings, th, 1.0).on_hover_text(tr("Einstellungen (Strg+,)")).clicked() {
                                self.overlay = Overlay::Settings;
                                self.settings_tab = 0;
                            }
                            if icon_button(ui, Icon::Search, th, 1.0).on_hover_text(tr("Suchen (Strg+F)")).clicked() {
                                self.overlay = Overlay::Search;
                            }
                        });
                    });
                });
            });
        if close {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    #[allow(dead_code)]
    fn slot_bar(&mut self, ui: &mut egui::Ui, th: &Theme) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for s in 1..=SLOT_COUNT as u8 {
                let filled = self.slot_index(s).is_some_and(|i| !self.data.notes[i].content.trim().is_empty());
                let active = self.view == View::Slot(s);
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(22.0, 20.0), Sense::click());
                let (r, g, b) = PLANET_COLORS[s as usize - 1];
                let col = Color32::from_rgb(r, g, b);
                let p = ui.painter();
                if active {
                    p.rect_filled(rect.expand(1.0), CornerRadius::same(6), th.background_fade());
                }
                let radius = if s == 5 || s == 6 { 6.5 } else { 5.0 };
                if filled || active {
                    p.circle_filled(rect.center(), radius, col);
                } else {
                    p.circle_stroke(rect.center(), radius, Stroke::new(1.2, col.gamma_multiply(0.7)));
                }
                if s == 6 {
                    p.line_segment([rect.center() + Vec2::new(-9.0, 2.5), rect.center() + Vec2::new(9.0, -2.5)], Stroke::new(1.2, col));
                }
                if resp.hovered() {
                    p.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0, th.grid_bold()), StrokeKind::Inside);
                }
                let resp = resp.on_hover_text(format!(
                    "Platz {s}: {} (Alt+{s})\nRechtsklick: aktuelle Notiz hier einstecken / zurücklegen",
                    PLANETS[s as usize - 1]
                ));
                if resp.clicked() {
                    self.view = if active { View::Stack(0) } else { View::Slot(s) };
                    self.focus_editor = true;
                    self.pending_cursor = Some(usize::MAX);
                }
                if resp.secondary_clicked() {
                    self.toggle_slot_for_current(s);
                }
            }
            if matches!(self.view, View::Slot(_)) {
                ui.add_space(6.0);
                if ui.add(egui::Button::new(egui::RichText::new(tr("↩ Stapel")).size(12.0).color(th.type_subtle())).frame(false)).clicked() {
                    self.view = View::Stack(0);
                    self.focus_editor = true;
                }
            }
        });
    }

    fn bottom_bar(&mut self, ui: &mut egui::Ui, th: &Theme, kw: Keyword, text: &str) {
        let info: Option<(String, String)> = match kw {
            Keyword::Sum => {
                let (s, _, n) = calc::sum_avg(text);
                let v = calc::fmt_num((s * 1e6).round() / 1e6);
                Some((format!("{}: {v}   ·   {n} {}", tr("Summe"), tr("Zahlen")), v))
            }
            Keyword::Avg => {
                let (_, a, n) = calc::sum_avg(text);
                let v = calc::fmt_num((a * 1e4).round() / 1e4);
                Some((format!("{}: {v}   ·   {n} {}", tr("Durchschnitt"), tr("Zahlen")), v))
            }
            Keyword::Count => {
                let c = calc::count(text);
                Some((
                    format!(
                        "{} {} · {} {} · {} {} · {} {} · {} {} · {} {}",
                        c.items,
                        tr("Einträge"),
                        c.words,
                        tr("Wörter"),
                        c.chars,
                        tr("Zeichen"),
                        c.sentences,
                        tr("Sätze"),
                        tr("Lesbarkeit"),
                        calc::fmt_num((c.flesch * 10.0).round() / 10.0),
                        tr("Klasse"),
                        calc::fmt_num((c.grade * 10.0).round() / 10.0)
                    ),
                    c.items.to_string(),
                ))
            }
            Keyword::List => {
                let total = text.split('\n').filter(|l| style::checkbox_prefix(l).is_some()).count();
                let done = text.split('\n').filter(|l| matches!(style::checkbox_prefix(l), Some((_, true)))).count();
                if total > 0 {
                    Some((format!("{done} {} {total} {}", tr("von"), tr("erledigt")), format!("{done}/{total}")))
                } else {
                    None
                }
            }
            _ => None,
        };
        let progress = self.timer.as_ref().and_then(|t| t.progress());
        if info.is_none() && progress.is_none() {
            return;
        }
        let mut copied = false;
        egui::Panel::bottom("bottom")
            .frame(egui::Frame::new().fill(th.background_fade()).inner_margin(egui::Margin::symmetric(10, 6)))
            .show(ui, |ui| {
                if let Some(p) = progress {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 3.0), Sense::hover());
                    ui.painter().rect_filled(rect, CornerRadius::same(2), th.grid_clear());
                    let mut done = rect;
                    done.set_width(rect.width() * p);
                    ui.painter().rect_filled(done, CornerRadius::same(2), th.accent3());
                }
                if let Some((label, value)) = &info {
                    let r = ui.add(egui::Label::new(egui::RichText::new(label).size(13.0).color(th.accent1())).sense(Sense::click()).wrap());
                    if r.on_hover_text(tr("Klicken zum Kopieren")).clicked() {
                        ui.ctx().copy_text(value.clone());
                        copied = true;
                    }
                }
            });
        if copied {
            self.toast(tr("Kopiert"));
        }
    }

    fn editor(&mut self, ui: &mut egui::Ui, th: &Theme) {
        let idx = self.current_index();
        let (kw0, code_lang) = style::keyword_of(&self.data.notes[idx].content);
        let kw = if self.settings.disable_keywords { Keyword::None } else { kw0 };
        let math = if kw == Keyword::Math {
            calc::math_note(&self.data.notes[idx].content, &self.settings.primary_currency, &self.settings.secondary_currency)
        } else {
            vec![]
        };
        let var_lens: Vec<usize> = math.iter().map(|r| if let LineResult::Variable(n) = r { *n } else { 0 }).collect();
        let size = self.settings.font_size * if self.settings.double_font_size { 2.0 } else { 1.0 };
        let sctx = StyleCtx { theme: th, size, keyword: kw, code_lang, var_lens, detect_links: self.settings.detect_links };
        let mut layouter = |ui: &egui::Ui, buf: &dyn egui::TextBuffer, wrap: f32| {
            let job = style::layout_job(buf.as_str(), &sctx, wrap);
            ui.ctx().fonts_mut(|f| f.layout_job(job))
        };
        let before = self.data.notes[idx].content.clone();
        let read_only = self.data.notes[idx].read_only;
        let copy_requested = ui.ctx().input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy)));
        let placeholder = match self.view {
            View::Slot(s) => format!("{} {} · {} – {}", tr("Platz"), s, PLANETS[s as usize - 1], tr("diese Notiz bleibt hier.")),
            View::Stack(_) => tr("Einfach losschreiben …   ( / für Befehle · Strg+H für Hilfe )").to_string(),
        };
        let mut click_below = false;
        let out = egui::ScrollArea::vertical()
            .id_salt("editor-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let note = &mut self.data.notes[idx];
                let te = egui::TextEdit::multiline(&mut note.content)
                    .id(editor_id())
                    .frame(egui::Frame::NONE)
                    .desired_width(f32::INFINITY)
                    .desired_rows(4)
                    .lock_focus(true)
                    .interactive(!read_only)
                    .hint_text(egui::RichText::new(placeholder).color(th.type_light()))
                    .layouter(&mut layouter);
                let o = te.show(ui);
                let rest = ui.available_rect_before_wrap();
                if rest.height() > 1.0 {
                    let r = ui.allocate_rect(rest, Sense::click());
                    if r.clicked() {
                        click_below = true;
                    }
                }
                o
            })
            .inner;
        if click_below {
            ui.memory_mut(|m| m.request_focus(editor_id()));
            self.pending_cursor = Some(usize::MAX);
        }

        let changed = self.data.notes[idx].content != before;
        if changed {
            self.data.notes[idx].modified = store::now();
            self.dirty = true;
            self.last_activity = Instant::now();
            let new_len = self.data.notes[idx].content.chars().count();
            if let Some(cr) = out.cursor_range {
                let ci = cr.primary.index.0;
                if new_len == before.chars().count() + 1 && ci > 0 && self.data.notes[idx].content.chars().nth(ci - 1) == Some('\n') {
                    self.on_enter(ui.ctx(), idx, ci - 1);
                }
            }
        }
        if copy_requested && self.settings.copy_all_when_no_selection && out.response.has_focus() {
            let empty_sel = out.cursor_range.map(|r| r.primary.index == r.secondary.index).unwrap_or(true);
            if empty_sel {
                let mut text = self.data.notes[idx].content.clone();
                if self.settings.skip_keyword_on_copy && kw != Keyword::None {
                    text = text.split_once('\n').map(|x| x.1.to_string()).unwrap_or_default();
                }
                ui.ctx().copy_text(text);
                self.toast(tr("Ganze Notiz kopiert"));
            }
        }

        // ---- overlays painted on top of the text
        let galley = out.galley.clone();
        let origin = out.galley_pos;
        let text = self.data.notes[idx].content.clone();
        let clip = ui.clip_rect();
        let painter = ui.painter().with_clip_rect(clip);
        let mut line_start_char = 0usize;
        let mut toggle: Option<usize> = None;
        let mut copied_result = false;
        let text_unchanged = text == galley.job.text;
        if text_unchanged {
            for (li, line) in text.split('\n').enumerate() {
                let len = line.chars().count();
                if let Some((_, checked)) = style::checkbox_prefix(line) {
                    let indent = line.chars().take_while(|c| *c == ' ' || *c == '\t').count();
                    let a = galley.pos_from_cursor(CCursor::new(line_start_char + indent));
                    let s = (a.height() * 0.62).min(18.0);
                    let center = Pos2::new(origin.x + a.left() + s * 0.5 + 2.0, origin.y + a.center().y);
                    let rect = Rect::from_center_size(center, Vec2::splat(s));
                    let col = if checked { th.accent2() } else { th.type_light() };
                    if checked {
                        painter.rect_filled(rect, CornerRadius::same(3), col);
                        let p1 = rect.left_center() + Vec2::new(s * 0.2, 0.0);
                        let p2 = rect.center_bottom() + Vec2::new(-s * 0.05, -s * 0.22);
                        let p3 = rect.right_top() + Vec2::new(-s * 0.2, s * 0.22);
                        painter.line_segment([p1, p2], Stroke::new(1.8, th.background()));
                        painter.line_segment([p2, p3], Stroke::new(1.8, th.background()));
                    } else {
                        painter.rect_stroke(rect, CornerRadius::same(3), Stroke::new(1.4, col), StrokeKind::Inside);
                    }
                    if clip.contains(center) && !read_only {
                        let r = ui.interact(rect.expand(3.0), Id::new(("cb", idx, li)), Sense::click());
                        if r.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if r.clicked() {
                            toggle = Some(li);
                        }
                    }
                }
                if let Some(res) = math.get(li) {
                    let end = galley.pos_from_cursor(CCursor::new(line_start_char + len));
                    let pos = Pos2::new(origin.x + end.right() + 6.0, origin.y + end.center().y);
                    match res {
                        LineResult::Value(v) => {
                            let f = FontId::new(size, FontFamily::Monospace);
                            let r = painter.text(pos, Align2::LEFT_CENTER, v, f, th.accent3());
                            if clip.intersects(r) {
                                let resp = ui.interact(r, Id::new(("res", idx, li)), Sense::click());
                                if resp.hovered() {
                                    painter.rect_stroke(r.expand(2.0), CornerRadius::same(3), Stroke::new(1.0, th.grid_clear()), StrokeKind::Outside);
                                }
                                if resp.on_hover_text(tr("Klicken zum Kopieren")).clicked() {
                                    let plain: String = v.chars().filter(|c| c.is_ascii_digit() || *c == '.' || *c == '-').collect();
                                    ui.ctx().copy_text(if plain.is_empty() { v.clone() } else { plain });
                                    copied_result = true;
                                }
                            }
                        }
                        LineResult::Error(e) if e.contains("mehrfach") => {
                            painter.text(pos, Align2::LEFT_CENTER, "⚠ doppelt", FontId::new(size * 0.8, FontFamily::Proportional), th.accent5());
                        }
                        _ => {}
                    }
                }
                if self.settings.detect_links && ui.ctx().input(|i| i.modifiers.command) {
                    for (a, b) in style::find_urls(line) {
                        let ra = galley.pos_from_cursor(CCursor::new(line_start_char + a));
                        let rb = galley.pos_from_cursor(CCursor::new(line_start_char + b));
                        if (ra.center().y - rb.center().y).abs() < 1.0 {
                            let rect = Rect::from_min_max(
                                Pos2::new(origin.x + ra.left(), origin.y + ra.top()),
                                Pos2::new(origin.x + rb.left(), origin.y + rb.bottom()),
                            );
                            if clip.intersects(rect) {
                                let r = ui.interact(rect, Id::new(("url", idx, li, a)), Sense::click());
                                if r.hovered() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                }
                                if r.clicked() {
                                    let s: String = line.chars().skip(a).take(b - a).collect();
                                    let url = if s.starts_with("www.") { format!("https://{s}") } else { s };
                                    ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                                }
                            }
                        }
                    }
                }
                line_start_char += len + 1;
            }
        }
        if copied_result {
            self.toast(tr("Ergebnis kopiert"));
        }
        if let Some(li) = toggle {
            self.toggle_checkbox(idx, li);
        }

        // slash autocomplete
        if out.response.has_focus() && text_unchanged && self.pending_cursor.is_none() {
            if let Some(cr) = out.cursor_range {
                let chars: Vec<char> = text.chars().collect();
                let ci = cr.primary.index.0.min(chars.len());
                let ls = chars[..ci].iter().rposition(|c| *c == '\n').map(|p| p + 1).unwrap_or(0);
                let le = chars[ci..].iter().position(|c| *c == '\n').map(|p| p + ci).unwrap_or(chars.len());
                let line: String = chars[ls..le].iter().collect();
                if ci == le {
                    if let Some(prefix) = slash_prefix(&line) {
                        let at = galley.pos_from_cursor(CCursor::new(ci));
                        let anchor = Pos2::new(origin.x + at.left(), origin.y + at.bottom() + 4.0);
                        self.autocomplete(ui, th, &prefix, anchor, idx, ls, le);
                    }
                }
            }
        }

        if self.focus_editor && self.overlay == Overlay::None {
            ui.memory_mut(|m| m.request_focus(editor_id()));
            self.focus_editor = false;
            if self.pending_cursor.is_none() {
                self.pending_cursor = Some(usize::MAX);
            }
        }
        if let Some(pc) = self.pending_cursor.take() {
            let mut state = egui::TextEdit::load_state(ui.ctx(), editor_id()).unwrap_or_default();
            let n = self.data.notes[idx].content.chars().count();
            state.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(pc.min(n)))));
            state.store(ui.ctx(), editor_id());
            ui.ctx().request_repaint();
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn autocomplete(&mut self, ui: &mut egui::Ui, th: &Theme, prefix: &str, anchor: Pos2, idx: usize, ls: usize, le: usize) {
        let list = commands::matching(prefix);
        let keywords: Vec<(&str, &str)> = [
            ("math", tr("Rechnen: Zeilen mit = werden berechnet")),
            ("sum", tr("Alle Zahlen addieren")),
            ("avg", tr("Durchschnitt aller Zahlen")),
            ("count", tr("Einträge, Wörter, Zeichen zählen")),
            ("list", tr("Jede Zeile wird eine Checkbox")),
            ("code", tr("Syntax-Hervorhebung (code: py)")),
            ("paste", tr("AutoPaste: alles Kopierte sammeln")),
            ("timer", tr("Stoppuhr, Countdown, Pomodoro")),
        ]
        .into_iter()
        .collect();
        if list.is_empty() && !prefix.is_empty() {
            return;
        }
        let mut chosen: Option<String> = None;
        let max_h = (ui.ctx().content_rect().bottom() - anchor.y - 30.0).clamp(80.0, 260.0);
        egui::Area::new(Id::new("slash-popup"))
            .fixed_pos(anchor)
            .order(egui::Order::Foreground)
            .show(ui.ctx(), |ui| {
                egui::Frame::new()
                    .fill(th.background_fade())
                    .stroke(Stroke::new(1.0, th.grid_clear()))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(egui::Margin::same(6))
                    .show(ui, |ui| {
                        ui.set_max_width(320.0);
                        egui::ScrollArea::vertical().max_height(max_h).show(ui, |ui| {
                            if prefix.is_empty() {
                                ui.label(egui::RichText::new(tr("Schlüsselwörter (in die erste Zeile)")).size(11.0).color(th.type_light()));
                                for (k, h) in &keywords {
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new(*k).color(th.accent1()).family(FontFamily::Monospace));
                                        ui.label(egui::RichText::new(*h).size(12.0).color(th.type_subtle()));
                                    });
                                }
                                ui.separator();
                                ui.label(egui::RichText::new(tr("Befehle – Enter führt aus")).size(11.0).color(th.type_light()));
                            }
                            for c in list.iter().take(120) {
                                let r = ui.add(
                                    egui::Button::new(egui::RichText::new(format!("/{}", c.name)).color(th.accent1()).family(FontFamily::Monospace))
                                        .frame(false),
                                );
                                if r.on_hover_text(format!("{}\n{}: {}", commands::help_text(c), tr("Beispiel"), c.example)).clicked() {
                                    chosen = Some(c.name.to_string());
                                }
                                ui.label(egui::RichText::new(commands::help_text(c)).size(11.5).color(th.type_subtle()));
                                ui.add_space(2.0);
                            }
                        });
                        ui.label(egui::RichText::new(tr("Tab übernimmt den ersten Vorschlag")).size(10.5).color(th.type_light()));
                    });
            });
        if ui.ctx().input_mut(|i| i.consume_key(Modifiers::NONE, Key::Tab)) {
            chosen = list.first().map(|c| c.name.to_string());
        }
        if let Some(name) = chosen {
            let chars: Vec<char> = self.data.notes[idx].content.chars().collect();
            let le = le.min(chars.len());
            let line: String = chars[ls..le].iter().collect();
            if let Some(slash) = line.rfind('/') {
                let new_line = format!("{}/{}", &line[..slash], name);
                let before: String = chars[..ls].iter().collect();
                let after: String = chars[le..].iter().collect();
                self.pending_cursor = Some(ls + new_line.chars().count());
                self.data.notes[idx].content = format!("{before}{new_line}{after}");
                self.dirty = true;
                ui.memory_mut(|m| m.request_focus(editor_id()));
            }
        }
    }

    fn search_overlay(&mut self, ctx: &egui::Context, th: &Theme) {
        let mut open_note: Option<usize> = None;
        let q = self.search_query.to_lowercase();
        let archived = q.trim() == "archived" || q.trim() == "archiv";
        let results: Vec<usize> = self
            .data
            .notes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.deleted_at.is_none() && !n.content.trim().is_empty())
            .filter(|(_, n)| if archived { n.archived } else { !n.archived && (q.is_empty() || n.content.to_lowercase().contains(&q)) })
            .map(|(i, _)| i)
            .collect();
        let down = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown));
        let up = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowUp));
        if down {
            self.search_sel = (self.search_sel + 1).min(results.len().saturating_sub(1));
        }
        if up {
            self.search_sel = self.search_sel.saturating_sub(1);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            open_note = results.get(self.search_sel).copied();
        }
        let screen = ctx.content_rect();
        egui::Modal::new(Id::new("search"))
            .backdrop_color(Color32::from_black_alpha(90))
            .frame(
                egui::Frame::new()
                    .fill(th.background())
                    .stroke(Stroke::new(1.0, th.grid_clear()))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(egui::Margin::same(10)),
            )
            .show(ctx, |ui| {
                ui.set_width((screen.width() - 60.0).clamp(220.0, 560.0));
                let r = ui.add(
                    egui::TextEdit::singleline(&mut self.search_query)
                        .hint_text(tr("Notizen durchsuchen …  („archived“ zeigt das Archiv)"))
                        .desired_width(f32::INFINITY),
                );
                r.request_focus();
                if r.changed() {
                    self.search_sel = 0;
                }
                ui.add_space(6.0);
                egui::ScrollArea::vertical().max_height((screen.height() - 140.0).max(120.0)).show(ui, |ui| {
                    if results.is_empty() {
                        ui.label(egui::RichText::new(tr("Nichts gefunden")).color(th.type_light()));
                    }
                    for (k, &i) in results.iter().enumerate().take(300) {
                        let n = &self.data.notes[i];
                        let first: String = n.content.lines().find(|l| !l.trim().is_empty()).unwrap_or("").chars().take(60).collect();
                        let snippet: String = if q.is_empty() {
                            n.content.lines().skip(1).find(|l| !l.trim().is_empty()).unwrap_or("").chars().take(70).collect()
                        } else {
                            n.content.lines().find(|l| l.to_lowercase().contains(&q)).unwrap_or("").chars().take(70).collect()
                        };
                        let tag = n.slot.map(|s| format!("   ● {}", PLANETS[s as usize - 1])).unwrap_or_default();
                        let sel = k == self.search_sel;
                        let resp = egui::Frame::new()
                            .fill(if sel { th.background_fade() } else { Color32::TRANSPARENT })
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(egui::Margin::symmetric(8, 5))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(egui::RichText::new(format!("{first}{tag}")).color(th.type_main()));
                                if !snippet.is_empty() && snippet != first {
                                    ui.label(egui::RichText::new(snippet).size(12.0).color(th.type_light()));
                                }
                            })
                            .response
                            .interact(Sense::click());
                        if resp.clicked() {
                            open_note = Some(i);
                        }
                        if sel && (down || up) {
                            resp.scroll_to_me(None);
                        }
                    }
                });
            });
        if let Some(i) = open_note {
            if let Some(s) = self.data.notes[i].slot {
                self.view = View::Slot(s);
            } else if self.data.notes[i].archived {
                self.data.notes[i].archived = false;
                let note = self.data.notes.remove(i);
                let front = self.stack_indices().first().copied().unwrap_or(0);
                self.data.notes.insert(front, note);
                self.view = View::Stack(0);
                self.dirty = true;
            } else {
                let pos = self.stack_indices().iter().position(|&x| x == i).unwrap_or(0);
                self.view = View::Stack(pos);
            }
            self.overlay = Overlay::None;
            self.search_query.clear();
            self.focus_editor = true;
        }
    }

    fn help_overlay(&mut self, ctx: &egui::Context, th: &Theme) {
        let mut close = false;
        let screen = ctx.content_rect();
        egui::Modal::new(Id::new("help"))
            .frame(
                egui::Frame::new()
                    .fill(th.background())
                    .stroke(Stroke::new(1.0, th.grid_clear()))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(egui::Margin::same(14)),
            )
            .show(ctx, |ui| {
                ui.set_width((screen.width() - 60.0).clamp(220.0, 520.0));
                egui::ScrollArea::vertical().max_height((screen.height() - 110.0).max(120.0)).show(ui, |ui| {
                    let h = |ui: &mut egui::Ui, s: &str| {
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new(s).size(15.0).color(th.accent1()));
                    };
                    let row = |ui: &mut egui::Ui, k: &str, d: &str| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(egui::RichText::new(k).family(FontFamily::Monospace).color(th.type_subtle()));
                            ui.label(egui::RichText::new(d).color(th.type_main()));
                        });
                    };
                    h(ui, tr("Tastenkürzel"));
                    row(ui, tr("Strg+N"), tr("Neue Notiz"));
                    row(ui, tr("Alt+←  /  Alt+→"), tr("Vorherige / nächste Notiz (auch Strg+Ü / Strg++ oder wischen)"));
                    row(ui, tr("Strg+D"), tr("Notiz löschen (landet in der Leere)"));
                    row(ui, tr("Strg+F"), tr("Suchen"));
                    row(ui, tr("Strg+P"), tr("Immer im Vordergrund"));
                    row(ui, tr("Strg+1"), tr("Zur neuesten Notiz"));
                    row(ui, tr("Strg+Umschalt+1"), tr("Notiz nach vorne holen"));
                    row(ui, tr("Alt+1 … Alt+9"), tr("Gesteckte Notizen (Plätze)"));
                    row(ui, tr("Alt+Umschalt+1 … 9"), tr("Aktuelle Notiz in einen Platz stecken / zurücklegen"));
                    row(ui, tr("Strg+E"), tr("Notiz exportieren"));
                    row(ui, tr("Strg+,"), tr("Einstellungen"));
                    row(ui, tr("Strg+Umschalt+Leertaste"), tr("Anti Sun von überall zeigen / verstecken"));
                    h(ui, tr("Schlüsselwörter (erste Zeile)"));
                    row(ui, tr("math"), tr("Zeilen mit = am Ende werden berechnet · name: wert definiert Variablen · 89 miles to km = · $32 USD to JPY ="));
                    row(ui, tr("sum / avg"), tr("Addiert / mittelt alle Zahlen im Text"));
                    row(ui, tr("count"), tr("Zählt Einträge, Wörter, Zeichen, Sätze"));
                    row(ui, tr("list: Titel"), tr("Jede Zeile wird eine Checkbox · # Überschrift trennt · /x am Zeilenende hakt ab"));
                    row(ui, tr("code: py"), tr("Syntax-Hervorhebung"));
                    row(ui, tr("paste"), tr("Enter startet AutoPaste, ESC stoppt · paste(, ) trennt mit Komma"));
                    h(ui, tr("Timer (in jeder Zeile + Enter)"));
                    row(ui, tr("timer"), tr("Stoppuhr"));
                    row(ui, tr("timer 5 · timer 3:30"), tr("Countdown (5 Min. / 3 Min. 30 s)"));
                    row(ui, tr("timer 5:30 : Wäsche"), tr("Countdown mit Namen"));
                    row(ui, tr("timer pomo · timer 52 17"), tr("Pomodoro 25/5 oder eigene Zeiten"));
                    row(ui, tr("timer p / r / s"), tr("Pause · Neustart · Stopp (oder ESC)"));
                    row(ui, tr("timer breathe"), tr("Atemübung"));
                    h(ui, tr("Befehle"));
                    ui.label(egui::RichText::new(tr("Tippe / am Zeilenende für über 100 Befehle: Datum, Würfel, Sortieren, Filtern, JSON, Finanzen …")).color(th.type_main()));
                    h(ui, tr("Alle Befehle"));
                    let mut group = "";
                    for c in commands::COMMANDS {
                        if c.group != group {
                            group = c.group;
                            ui.add_space(4.0);
                            ui.label(egui::RichText::new(commands::group_name(group)).size(13.0).color(th.accent2()));
                        }
                        ui.horizontal_wrapped(|ui| {
                            ui.label(egui::RichText::new(c.example).family(FontFamily::Monospace).color(th.type_subtle()));
                            ui.label(egui::RichText::new(commands::help_text(c)).size(12.5).color(th.type_main()));
                        });
                    }
                });
                ui.add_space(8.0);
                if ui.button(tr("Schließen")).clicked() {
                    close = true;
                }
            });
        if close {
            self.overlay = Overlay::None;
            self.focus_editor = true;
        }
    }

    /// Settings open in their own window with a sidebar, like the Mac app's settings window
    /// (sections and order from the original: General, Appearance, Editor, Notes, Keywords,
    /// Shortcuts, Timer, Export, Extensions, Privacy, Updates – function near 0x1002f6100).
    fn settings_overlay(&mut self, ctx: &egui::Context, th: &Theme) {
        const SECTIONS: [&str; 11] =
            ["Allgemein", "Darstellung", "Editor", "Notizen", "Schlüsselwörter", "Tastenkürzel", "Timer", "Export", "Erweiterungen", "Privatsphäre", "Updates"];
        let names: Vec<(String, bool, bool)> = self.themes.iter().map(|t| (t.name.clone(), t.dark, t.custom)).collect();
        let mut import = false;
        let mut close = false;
        let mut replay_tutorial = false;
        let mut delete_tutorial = false;
        let th = th.clone();
        let vp = egui::ViewportId::from_hash_of("anti-sun-settings");
        let builder = egui::ViewportBuilder::default()
            .with_title("Einstellungen")
            .with_inner_size([620.0, 440.0])
            .with_min_inner_size([480.0, 320.0])
            .with_icon(Arc::new(crate::icon()));
        ctx.show_viewport_immediate(vp, builder, |ui, _class| {
            let ctx = ui.ctx().clone();
            if ctx.input(|i| i.viewport().close_requested()) {
                close = true;
            }
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                close = true;
            }
            let th = &th;
            egui::Panel::left("settings-sidebar")
                .exact_size(170.0)
                .resizable(false)
                .frame(egui::Frame::new().fill(th.background_fade()).inner_margin(egui::Margin::symmetric(8, 10)))
                .show(ui, |ui| {
                    for (i, name) in SECTIONS.iter().enumerate() {
                        let sel = self.settings_tab as usize == i;
                        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::click());
                        let p = ui.painter();
                        if sel {
                            p.rect_filled(rect, CornerRadius::same(6), th.accent1().gamma_multiply(0.85));
                        } else if resp.hovered() {
                            p.rect_filled(rect, CornerRadius::same(6), th.grid_superlight());
                        }
                        let col = if sel { th.background() } else { th.type_main() };
                        let icon_rect = Rect::from_center_size(Pos2::new(rect.left() + 15.0, rect.center().y), Vec2::splat(16.0));
                        section_icon(p, icon_rect, i, if sel { col } else { th.accent1() });
                        p.text(Pos2::new(rect.left() + 30.0, rect.center().y), Align2::LEFT_CENTER, tr(name), FontId::proportional(13.5), col);
                        if resp.clicked() {
                            self.settings_tab = i as u8;
                        }
                    }
                });
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(th.background()).inner_margin(egui::Margin::symmetric(20, 14)))
                .show(ui, |ui| {
                    let tab = (self.settings_tab as usize).min(SECTIONS.len() - 1);
                    ui.label(egui::RichText::new(tr(SECTIONS[tab])).size(20.0).color(th.type_main()));
                    ui.add_space(8.0);
                    let before = self.settings.clone();
                    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| match tab {
                        0 => {
                            let s = &mut self.settings;
                            ui.checkbox(&mut s.autostart, tr("Beim Windows-Start öffnen"));
                            ui.horizontal(|ui| {
                                if ui.button(tr("Tutorial nochmal zeigen")).clicked() {
                                    replay_tutorial = true;
                                }
                                if ui.button(tr("Tutorial-Seiten löschen")).clicked() {
                                    delete_tutorial = true;
                                }
                            });
                            ui.add_space(6.0);
                            egui::ComboBox::from_label(tr("Sprache"))
                                .selected_text(crate::i18n::LANGUAGES.iter().find(|(c, _)| *c == s.language).map(|x| x.1).unwrap_or("Deutsch"))
                                .show_ui(ui, |ui| {
                                    for (code, name) in crate::i18n::LANGUAGES {
                                        if ui.selectable_value(&mut s.language, code.to_string(), name).changed() {
                                            crate::i18n::set_language(code);
                                        }
                                    }
                                });
                            ui.checkbox(&mut s.always_on_top, tr("Immer im Vordergrund (Strg+P)"));
                            ui.checkbox(&mut s.restore_pin, tr("Anheften beim Start wiederherstellen"));
                            ui.checkbox(&mut s.start_with_new_note, tr("Mit neuer Notiz starten"));
                            ui.horizontal(|ui| {
                                ui.label(tr("Neue Notiz, wenn ich"));
                                ui.add(egui::DragValue::new(&mut s.new_note_after_min).range(0..=1440).suffix(" Min."));
                                ui.label(tr("weg war (0 = aus)"));
                            });
                        }
                        1 => {
                            let s = &mut self.settings;
                        let s = &mut self.settings;
                        ui.checkbox(&mut s.follow_system, tr("Hell/Dunkel wie Windows"));
                        let combo = |ui: &mut egui::Ui, label: &str, val: &mut String, filter: Option<bool>| {
                            egui::ComboBox::from_label(label).selected_text(val.clone()).width(170.0).show_ui(ui, |ui| {
                                for (n, dark, custom) in &names {
                                    if filter.is_none_or(|f| f == *dark) || *custom {
                                        let label = format!("{n}{}{}", if *dark { "  ☾" } else { "  ☀" }, if *custom { "  ★" } else { "" });
                                        ui.selectable_value(val, n.clone(), label);
                                    }
                                }
                            });
                        };
                        if s.follow_system {
                            combo(ui, tr("Helles Theme"), &mut s.light_theme, Some(false));
                            combo(ui, tr("Dunkles Theme"), &mut s.dark_theme, Some(true));
                        } else {
                            combo(ui, tr("Theme"), &mut s.theme, None);
                        }
                        ui.add_space(4.0);
                        ui.checkbox(&mut s.slotted_own_theme, tr("Eigenes Theme für gesteckte Notizen"));
                        if s.slotted_own_theme {
                            combo(ui, tr("Plätze hell"), &mut s.slotted_light_theme, None);
                            combo(ui, tr("Plätze dunkel"), &mut s.slotted_dark_theme, None);
                        }
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 3.0;
                            for c in th.c.iter() {
                                let (r, _) = ui.allocate_exact_size(Vec2::splat(13.0), Sense::hover());
                                ui.painter().rect_filled(r, CornerRadius::same(3), *c);
                            }
                        });
                        ui.add_space(6.0);
                        ui.add(egui::Slider::new(&mut s.font_size, 11.0..=28.0).text(tr("Schriftgröße")));
                        ui.checkbox(&mut s.double_font_size, tr("Doppelte Schriftgröße"));
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            if ui.button(tr("Theme importieren …")).clicked() {
                                import = true;
                            }
                            if ui.button(tr("Themes-Ordner öffnen")).clicked() {
                                open_folder(&store::themes_dir());
                            }
                            if ui.button(tr("Aktuelles Theme speichern …")).clicked() {
                                if let Some(p) = rfd::FileDialog::new().set_file_name(format!("{}.json", th.name)).save_file() {
                                    let _ = std::fs::write(p, theme::to_json(th));
                                }
                            }
                        });
                        ui.label(
                            egui::RichText::new(tr("Eigene Themes sind JSON-Dateien mit Farben wie \"background\": \"#202020\" (dieselben Namen wie im Antinote-Theme-Maker)."))
                                .size(12.0)
                                .color(th.type_light()),
                        );
                        if let Some(e) = &self.theme_error {
                            ui.label(egui::RichText::new(e).color(th.accent5()).size(12.0));
                        }
                    
                        }
                        2 => {
                            let s = &mut self.settings;
                            ui.checkbox(&mut s.copy_all_when_no_selection, tr("Strg+C ohne Auswahl kopiert die ganze Notiz"));
                            ui.checkbox(&mut s.skip_keyword_on_copy, tr("Schlüsselwort beim Kopieren der ganzen Notiz weglassen"));
                            ui.checkbox(&mut s.detect_links, tr("Links erkennen (Strg+Klick öffnet)"));
                            ui.checkbox(&mut s.checked_to_bottom, tr("Abgehakte Einträge nach unten schieben"));
                        }
                        3 => {
                            self.note_tab(ui, th, &ctx);
                            ui.separator();
                            ui.label(egui::RichText::new(tr("Die Leere (gelöschte Notizen)")).color(th.type_subtle()));
                            self.void_tab(ui, th);
                        }
                        4 => {
                            let s = &mut self.settings;
                            let mut on = !s.disable_keywords;
                            if ui.checkbox(&mut on, tr("Schlüsselwörter aktivieren (math, sum, avg, count, list, code, paste)")).changed() {
                                s.disable_keywords = !on;
                            }
                            ui.add_space(6.0);
                            let cur: Vec<&str> = calc::RATES.iter().map(|(c, _)| *c).collect();
                            egui::ComboBox::from_label(tr("Hauptwährung")).selected_text(s.primary_currency.clone()).show_ui(ui, |ui| {
                                for c in &cur {
                                    ui.selectable_value(&mut s.primary_currency, c.to_string(), *c);
                                }
                            });
                            egui::ComboBox::from_label(tr("Zweitwährung")).selected_text(s.secondary_currency.clone()).show_ui(ui, |ui| {
                                for c in &cur {
                                    ui.selectable_value(&mut s.secondary_currency, c.to_string(), *c);
                                }
                            });
                            ui.label(egui::RichText::new(tr("Kurse sind feste Näherungswerte (offline, ohne Konto).")).size(12.0).color(th.type_light()));
                        }
                        5 => {
                            ui.checkbox(&mut self.settings.global_hotkey, tr("Strg+Umschalt+Leertaste holt Anti Sun von überall (nach Neustart)"));
                            ui.add_space(6.0);
                            for (k, d) in [
                                ("Strg+N", "Neue Notiz"),
                                ("Alt+←  /  Alt+→", "Vorherige / nächste Notiz (auch Strg+Ü / Strg++)"),
                                ("Strg+D", "Notiz löschen"),
                                ("Strg+F", "Suchen"),
                                ("Strg+P", "Immer im Vordergrund"),
                                ("Strg+1", "Zur neuesten Notiz"),
                                ("Strg+Umschalt+1", "Notiz nach vorne holen"),
                                ("Alt+1 … Alt+9", "Gesteckte Notizen"),
                                ("Strg+E", "Exportieren"),
                                ("Strg+,", "Einstellungen"),
                                ("Strg+H  oder  F1", "Hilfe"),
                            ] {
                                ui.horizontal(|ui| {
                                    ui.add_sized([150.0, 18.0], egui::Label::new(egui::RichText::new(k).family(FontFamily::Monospace).color(th.type_subtle())));
                                    ui.label(d);
                                });
                            }
                        }
                        6 => {
                            let s = &mut self.settings;
                            ui.checkbox(&mut s.timer_sound, tr("Ton, wenn ein Countdown oder Pomodoro endet"));
                            ui.checkbox(&mut s.timer_fullscreen_alert, tr("Großen Hinweis zeigen, wenn ein Timer endet"));
                        }
                        7 => self.data_tab(ui, th),
                        8 => {
                            let s = &mut self.settings;
                            egui::ComboBox::from_label(tr("Datumsformat (/today …)")).selected_text(s.date_format.clone()).show_ui(ui, |ui| {
                                for (k, l) in [
                                    ("local_long_date", "16. Dezember 2026"),
                                    ("local_short_date", "16.12.26"),
                                    ("us_mdy", "December 16, 2026"),
                                    ("yyyy-mm-dd", "2026-12-16"),
                                ] {
                                    ui.selectable_value(&mut s.date_format, k.to_string(), l);
                                }
                            });
                            ui.add_space(6.0);
                            let mut groups: Vec<(&str, usize)> = vec![];
                            for c in commands::COMMANDS {
                                match groups.iter_mut().find(|(g, _)| *g == c.group) {
                                    Some(g) => g.1 += 1,
                                    None => groups.push((c.group, 1)),
                                }
                            }
                            for (g, n) in groups {
                                ui.label(format!("{g}  ·  {n} Befehle"));
                            }
                            ui.add_space(8.0);
                            ui.label(egui::RichText::new(tr("Eigene Vorlagen für /custom_template_1 … 10")).color(th.type_subtle()));
                            if s.custom_templates.len() < 10 {
                                s.custom_templates.resize(10, String::new());
                            }
                            for i in 0..10 {
                                ui.label(format!("Vorlage {}", i + 1));
                                ui.add(egui::TextEdit::multiline(&mut s.custom_templates[i]).desired_rows(2).desired_width(f32::INFINITY));
                            }
                        }
                        9 => {
                            ui.label(tr("Anti Sun arbeitet komplett offline."));
                            ui.label(tr("Deine Notizen bleiben auf diesem PC; nichts wird hochgeladen, es gibt keine KI-Funktionen und kein Konto."));
                            ui.label(egui::RichText::new(format!("Speicherort: {}", store::data_dir().display())).size(12.0).color(th.type_light()));
                        }
                        _ => {
                            ui.label(format!("Anti Sun {}", env!("CARGO_PKG_VERSION")));
                            ui.label(tr("Kostenlos und quelloffen. Neue Versionen baust du aus dem Quellcode (siehe README)."));
                        }
                    });
                    if self.settings.autostart != before.autostart {
                        set_autostart(self.settings.autostart);
                    }
                    if self.settings != before {
                        self.dirty = true;
                        self.pinned = self.settings.always_on_top;
                    }
                });
        });
        if import {
            self.import_theme();
        }
        if delete_tutorial {
            self.delete_tutorial();
        }
        if replay_tutorial {
            self.insert_tutorial();
            close = true;
        }
        if close {
            self.overlay = Overlay::None;
            self.focus_editor = true;
            self.save();
        }
    }

    fn note_tab(&mut self, ui: &mut egui::Ui, th: &Theme, ctx: &egui::Context) {
        ui.label(egui::RichText::new(tr("Aktionen für die aktuelle Notiz")).color(th.type_subtle()));
        let mut close = false;
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("Löschen  (Strg+D)")).clicked() {
                self.delete_current();
                close = true;
            }
            if ui.button(tr("Nach vorne holen  (Strg+Umschalt+1)")).clicked() {
                self.promote_current();
                close = true;
            }
            if ui.button(tr("Zur neuesten  (Strg+1)")).clicked() {
                self.view = View::Stack(0);
                close = true;
            }
            if ui.button(tr("Exportieren  (Strg+E)")).clicked() {
                self.export_current();
            }
            let pin = if self.pinned { "Nicht mehr im Vordergrund  (Strg+P)" } else { "Immer im Vordergrund  (Strg+P)" };
            if ui.button(pin).clicked() {
                self.pinned = !self.pinned;
                self.settings.always_on_top = self.pinned;
                self.dirty = true;
            }
            if ui.button(tr("Ausblenden")).clicked() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
                close = true;
            }
            if ui.button(tr("Hilfe  (F1)")).clicked() {
                self.overlay = Overlay::Help;
            }
        });
        if close {
            self.overlay = Overlay::None;
            self.focus_editor = true;
        }
    }

    fn void_tab(&mut self, ui: &mut egui::Ui, th: &Theme) {
        ui.horizontal(|ui| {
            ui.label(tr("Endgültig löschen nach"));
            ui.add(egui::DragValue::new(&mut self.settings.void_days).range(0..=365).suffix(" Tagen"));
            ui.label(tr("(0 = nie)"));
        });
        let deleted: Vec<usize> = self.data.notes.iter().enumerate().filter(|(_, n)| n.deleted_at.is_some()).map(|(i, _)| i).collect();
        ui.label(egui::RichText::new(format!("{} Notizen in der Leere", deleted.len())).color(th.type_subtle()));
        let mut restore = None;
        let mut erase = None;
        for &i in &deleted {
            let n = &self.data.notes[i];
            ui.horizontal(|ui| {
                if ui.small_button(tr("↩")).on_hover_text(tr("Zurückholen")).clicked() {
                    restore = Some(i);
                }
                if ui.small_button(tr("✕")).on_hover_text(tr("Endgültig löschen")).clicked() {
                    erase = Some(i);
                }
                let first: String = n.content.lines().find(|l| !l.trim().is_empty()).unwrap_or("").chars().take(50).collect();
                ui.label(egui::RichText::new(first).color(th.type_main()));
            });
        }
        if let Some(i) = restore {
            self.data.notes[i].deleted_at = None;
            if let Some(s) = self.data.notes[i].slot {
                if self.slot_index(s).is_some_and(|o| o != i) {
                    self.data.notes[i].slot = None;
                }
            }
            if self.data.notes[i].slot.is_none() {
                let n = self.data.notes.remove(i);
                let front = self.stack_indices().first().copied().unwrap_or(0);
                self.data.notes.insert(front, n);
            }
            self.dirty = true;
        }
        if let Some(i) = erase {
            self.data.notes.remove(i);
            self.dirty = true;
        }
        if !deleted.is_empty() {
            if self.confirm_empty_void {
                ui.horizontal(|ui| {
                    ui.label(tr("Wirklich alles endgültig löschen?"));
                    if ui.button(tr("Ja")).clicked() {
                        self.data.notes.retain(|n| n.deleted_at.is_none());
                        self.confirm_empty_void = false;
                        self.dirty = true;
                    }
                    if ui.button(tr("Nein")).clicked() {
                        self.confirm_empty_void = false;
                    }
                });
            } else if ui.button(tr("Leere leeren")).clicked() {
                self.confirm_empty_void = true;
            }
        }
    }

    fn data_tab(&mut self, ui: &mut egui::Ui, th: &Theme) {
        ui.label(egui::RichText::new(format!("Speicherort: {}", store::data_dir().display())).size(12.0).color(th.type_light()));
        ui.label(egui::RichText::new(tr("Jede Änderung wird sofort gespeichert; notes.backup.json hält den Stand davor.")).size(12.0).color(th.type_light()));
        let mut msg = None;
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("Ordner öffnen")).clicked() {
                open_folder(&store::data_dir());
            }
            if ui.button(tr("Alle Notizen exportieren …")).clicked() {
                if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                    let mut n = 0;
                    for note in self.data.notes.iter().filter(|n| n.deleted_at.is_none() && !n.content.trim().is_empty()) {
                        let first: String = note
                            .content
                            .lines()
                            .find(|l| !l.trim().is_empty())
                            .unwrap_or("Notiz")
                            .chars()
                            .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-')
                            .take(40)
                            .collect();
                        if std::fs::write(dir.join(format!("{:04} {}.md", n + 1, first.trim())), &note.content).is_ok() {
                            n += 1;
                        }
                    }
                    msg = Some(format!("{n} Notizen exportiert"));
                }
            }
            if ui.button(tr("Textdateien importieren …")).clicked() {
                if let Some(files) = rfd::FileDialog::new().add_filter("Text", &["txt", "md", "markdown"]).pick_files() {
                    let mut n = 0;
                    for f in files {
                        if let Ok(t) = std::fs::read_to_string(&f) {
                            let id = self.next_id();
                            let front = self.stack_indices().first().copied().unwrap_or(0);
                            self.data.notes.insert(front, Note::new(id, &t));
                            n += 1;
                        }
                    }
                    self.dirty = true;
                    msg = Some(format!("{n} Notizen importiert"));
                }
            }
        });
        if let Some(m) = msg {
            self.toast(&m);
        }
        ui.add_space(6.0);
        let idx = self.current_index();
        let note = &mut self.data.notes[idx];
        let mut archived = note.archived;
        if note.slot.is_none() && ui.checkbox(&mut archived, tr("Aktuelle Notiz archivieren (Suche: „archived“)")).changed() {
            note.archived = archived;
            self.dirty = true;
        }
        let mut ro = note.read_only;
        if ui.checkbox(&mut ro, tr("Aktuelle Notiz schreibgeschützt")).changed() {
            note.read_only = ro;
            self.dirty = true;
        }
    }

    fn import_theme(&mut self) {
        let Some(files) = rfd::FileDialog::new().add_filter("Theme", &["json"]).pick_files() else { return };
        let dir = store::themes_dir();
        let _ = std::fs::create_dir_all(&dir);
        let light = self.theme_named("Vancouver");
        let dark = self.theme_named("Nachtfahrt");
        let mut last = None;
        for f in files {
            let stem = f.file_stem().and_then(|s| s.to_str()).unwrap_or("Theme").to_string();
            match std::fs::read_to_string(&f).map_err(|e| e.to_string()).and_then(|t| theme::from_json(&t, &stem, &light, &dark)) {
                Ok(t) => {
                    let _ = std::fs::write(dir.join(format!("{stem}.json")), theme::to_json(&t));
                    last = Some(t);
                    self.theme_error = None;
                }
                Err(e) => self.theme_error = Some(format!("{stem}: {e}")),
            }
        }
        self.reload_themes();
        if let Some(t) = last {
            if self.settings.follow_system {
                if t.dark {
                    self.settings.dark_theme = t.name.clone();
                } else {
                    self.settings.light_theme = t.name.clone();
                }
            } else {
                self.settings.theme = t.name.clone();
            }
            self.dirty = true;
            self.toast(&format!("Theme „{}“ aktiviert", t.name));
        }
    }

    fn alert_overlay(&mut self, ctx: &egui::Context, th: &Theme) {
        let Some((msg, since)) = self.alert.clone() else { return };
        let mut close = false;
        egui::Modal::new(Id::new("alert"))
            .backdrop_color(th.accent3().gamma_multiply(0.35))
            .frame(egui::Frame::new().fill(th.background()).corner_radius(CornerRadius::same(12)).inner_margin(egui::Margin::same(20)))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    let pulse = ((since.elapsed().as_secs_f32() * 4.0).sin() * 0.5 + 0.5) * 0.5 + 0.5;
                    ui.label(egui::RichText::new(tr("⏰")).size(38.0).color(th.accent3().gamma_multiply(pulse)));
                    ui.label(egui::RichText::new(&msg).size(18.0).color(th.type_main()));
                    ui.add_space(10.0);
                    if ui.button(tr("OK")).clicked() {
                        close = true;
                    }
                });
            });
        ctx.request_repaint_after(Duration::from_millis(50));
        if close || ctx.input(|i| i.key_pressed(Key::Enter)) {
            self.alert = None;
        }
    }

    fn breathe_overlay(&self, ui: &egui::Ui, th: &Theme, area: Rect) {
        if let Some(t) = &self.timer {
            if t.kind == timer::Kind::Breathe {
                let (label, k) = t.breathe_phase();
                let label = tr(label);
                let c = area.center();
                let r = 30.0 + 60.0 * k;
                let p = ui.painter();
                p.circle_filled(c, r, th.accent1().gamma_multiply(0.18));
                p.circle_stroke(c, r, Stroke::new(2.0, th.accent1()));
                p.text(c, Align2::CENTER_CENTER, label, FontId::proportional(18.0), th.type_main());
                ui.ctx().request_repaint();
            }
        }
    }
}

/// Uses the Windows system UI font (the Mac original uses the system font too) with
/// egui's built-in fonts kept as fallback for symbols.
fn load_system_fonts(ctx: &egui::Context) {
    let mut defs = egui::FontDefinitions::default();
    let dir = std::path::PathBuf::from(std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into())).join("Fonts");
    let mut add = |name: &str, files: &[&str], fam: FontFamily| {
        for f in files {
            if let Ok(bytes) = std::fs::read(dir.join(f)) {
                defs.font_data.insert(name.to_string(), Arc::new(egui::FontData::from_owned(bytes)));
                defs.families.entry(fam.clone()).or_default().insert(0, name.to_string());
                return;
            }
        }
    };
    add("system-ui", &["SegUIVar.ttf", "segoeui.ttf"], FontFamily::Proportional);
    ctx.set_fonts(defs);
}

/// Matches a shortcut by the key's label *or* its position on the keyboard, so the Mac-style
/// shortcuts (Strg+[ , Strg+Umschalt+1 …) work on German and other layouts without AltGr or Fn.
/// AltGr (= Ctrl+Alt on Windows) never triggers a Ctrl shortcut.
fn take_key(ctx: &egui::Context, m: Modifiers, k: Key) -> bool {
    ctx.input_mut(|i| {
        let mut hit = false;
        i.events.retain(|e| {
            if hit {
                return true;
            }
            if let egui::Event::Key { key, physical_key, pressed: true, modifiers, .. } = e {
                let mods_ok = modifiers.command == m.command && modifiers.shift == m.shift && modifiers.alt == m.alt;
                if mods_ok && (*key == k || *physical_key == Some(k)) {
                    hit = true;
                    return false;
                }
            }
            true
        });
        hit
    })
}

fn numbered(t: &str) -> Option<u32> {
    let digits: String = t.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() || digits.len() > 4 {
        return None;
    }
    let rest = &t[digits.len()..];
    if rest.starts_with(". ") || rest == "." {
        digits.parse().ok()
    } else {
        None
    }
}

/// "/abc" at the end of the line -> Some("abc")
fn slash_prefix(line: &str) -> Option<String> {
    let slash = line.rfind('/')?;
    if slash > 0 && !line[..slash].ends_with(char::is_whitespace) {
        return None;
    }
    let after = &line[slash + 1..];
    if after.chars().all(|c| c.is_alphanumeric() || c == '_') {
        Some(after.to_lowercase())
    } else {
        None
    }
}

#[derive(Clone, Copy)]
enum Icon {
    Prev,
    Next,
    New,
    Delete,
    Front,
    Promote,
    Search,
    Settings,
    Pin,
    PinOn,
    Export,
    Help,
    Close,
    Minimize,
}

/// Small line-drawn toolbar icons (own drawings).
fn icon_button(ui: &mut egui::Ui, icon: Icon, th: &Theme, alpha: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(24.0, 22.0), Sense::click());
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(rect, CornerRadius::same(5), th.background_fade());
    }
    let col = if resp.hovered() { th.accent1() } else { th.type_subtle().gamma_multiply(alpha) };
    let st = Stroke::new(1.5, col);
    let c = rect.center();
    let v = |x: f32, y: f32| c + Vec2::new(x, y);
    match icon {
        Icon::Prev => {
            p.line_segment([v(3.0, -5.0), v(-3.0, 0.0)], st);
            p.line_segment([v(-3.0, 0.0), v(3.0, 5.0)], st);
        }
        Icon::Next => {
            p.line_segment([v(-3.0, -5.0), v(3.0, 0.0)], st);
            p.line_segment([v(3.0, 0.0), v(-3.0, 5.0)], st);
        }
        Icon::New => {
            p.line_segment([v(0.0, -6.0), v(0.0, 6.0)], st);
            p.line_segment([v(-6.0, 0.0), v(6.0, 0.0)], st);
        }
        Icon::Delete => {
            p.line_segment([v(-5.0, -4.0), v(5.0, -4.0)], st);
            p.line_segment([v(-2.0, -6.0), v(2.0, -6.0)], st);
            p.rect_stroke(Rect::from_min_max(v(-4.0, -3.0), v(4.0, 6.0)), CornerRadius::same(1), st, StrokeKind::Middle);
        }
        Icon::Front => {
            p.line_segment([v(-5.0, -6.0), v(5.0, -6.0)], st);
            p.line_segment([v(0.0, -3.0), v(0.0, 6.0)], st);
            p.line_segment([v(-4.0, 1.0), v(0.0, -3.0)], st);
            p.line_segment([v(4.0, 1.0), v(0.0, -3.0)], st);
        }
        Icon::Promote => {
            p.line_segment([v(-4.0, 0.0), v(0.0, -5.0)], st);
            p.line_segment([v(4.0, 0.0), v(0.0, -5.0)], st);
            p.line_segment([v(-4.0, 5.0), v(0.0, 0.0)], st);
            p.line_segment([v(4.0, 5.0), v(0.0, 0.0)], st);
        }
        Icon::Search => {
            p.circle_stroke(v(-1.5, -1.5), 4.5, st);
            p.line_segment([v(2.0, 2.0), v(6.0, 6.0)], st);
        }
        Icon::Settings => {
            p.circle_stroke(c, 2.5, st);
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::TAU / 8.0;
                let d = Vec2::new(a.cos(), a.sin());
                p.line_segment([c + d * 4.5, c + d * 6.5], st);
            }
        }
        Icon::Pin | Icon::PinOn => {
            let on = matches!(icon, Icon::PinOn);
            let s = if on { Stroke::new(1.8, th.accent1()) } else { st };
            if on {
                p.circle_filled(v(0.0, -3.0), 3.0, th.accent1());
            } else {
                p.circle_stroke(v(0.0, -3.0), 3.0, s);
            }
            p.line_segment([v(0.0, 0.0), v(0.0, 7.0)], s);
        }
        Icon::Export => {
            p.line_segment([v(0.0, -6.0), v(0.0, 3.0)], st);
            p.line_segment([v(-3.5, 0.0), v(0.0, 3.5)], st);
            p.line_segment([v(3.5, 0.0), v(0.0, 3.5)], st);
            p.line_segment([v(-6.0, 6.0), v(6.0, 6.0)], st);
        }
        Icon::Close => {
            p.line_segment([v(-4.5, -4.5), v(4.5, 4.5)], st);
            p.line_segment([v(-4.5, 4.5), v(4.5, -4.5)], st);
        }
        Icon::Minimize => {
            p.line_segment([v(-5.0, 1.0), v(5.0, 1.0)], st);
        }
        Icon::Help => {
            p.circle_stroke(c, 6.5, st);
            p.text(c, Align2::CENTER_CENTER, "?", FontId::proportional(11.0), col);
        }
    }
    resp
}

/// Line icons for the settings sidebar (own drawings, in the spirit of the original's symbols).
fn section_icon(p: &egui::Painter, r: Rect, i: usize, col: Color32) {
    let st = Stroke::new(1.4, col);
    let c = r.center();
    let v = |x: f32, y: f32| c + Vec2::new(x, y);
    match i {
        0 => {
            p.circle_stroke(c, 2.6, st);
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::TAU / 8.0;
                let d = Vec2::new(a.cos(), a.sin());
                p.line_segment([c + d * 4.5, c + d * 6.8], st);
            }
        }
        1 => {
            p.circle_stroke(c, 6.5, st);
            for (x, y) in [(-2.5, -2.5), (2.5, -2.5), (-3.0, 2.0)] {
                p.circle_filled(v(x, y), 1.4, col);
            }
        }
        2 => {
            p.line_segment([v(-5.0, 5.0), v(4.0, -4.0)], st);
            p.line_segment([v(-5.0, 5.0), v(-5.5, 6.0)], st);
            p.line_segment([v(2.5, -5.5), v(5.5, -2.5)], st);
        }
        3 => {
            p.rect_stroke(Rect::from_min_max(v(-4.0, -6.0), v(5.0, 5.0)), CornerRadius::same(2), st, StrokeKind::Middle);
            p.line_segment([v(-6.0, -3.0), v(-6.0, 7.0)], st);
            p.line_segment([v(-6.0, 7.0), v(3.0, 7.0)], st);
        }
        4 => {
            p.line_segment([v(-6.0, 6.0), v(3.0, -3.0)], st);
            for (x, y) in [(4.0, -6.0), (6.0, -1.0), (0.0, -6.5)] {
                p.circle_filled(v(x, y), 1.1, col);
            }
        }
        5 => {
            p.rect_stroke(Rect::from_center_size(c, Vec2::splat(13.0)), CornerRadius::same(3), st, StrokeKind::Middle);
            p.text(c, Align2::CENTER_CENTER, "^", FontId::proportional(10.0), col);
        }
        6 => {
            p.circle_stroke(v(0.0, 1.0), 6.0, st);
            p.line_segment([v(0.0, 1.0), v(0.0, -3.0)], st);
            p.line_segment([v(-2.0, -7.0), v(2.0, -7.0)], st);
        }
        7 => {
            p.line_segment([v(0.0, -6.0), v(0.0, 3.0)], st);
            p.line_segment([v(-3.5, -2.5), v(0.0, -6.0)], st);
            p.line_segment([v(3.5, -2.5), v(0.0, -6.0)], st);
            p.line_segment([v(-6.0, 6.0), v(6.0, 6.0)], st);
        }
        8 => {
            p.rect_stroke(Rect::from_min_max(v(-6.0, -3.0), v(4.0, 6.0)), CornerRadius::same(2), st, StrokeKind::Middle);
            p.circle_stroke(v(-1.0, -4.5), 2.0, st);
            p.circle_stroke(v(5.5, 1.5), 2.0, st);
        }
        9 => {
            p.circle_stroke(c, 2.2, st);
            p.line_segment([v(-7.0, 0.0), v(-3.0, -4.0)], st);
            p.line_segment([v(-3.0, -4.0), v(3.0, -4.0)], st);
            p.line_segment([v(3.0, -4.0), v(7.0, 0.0)], st);
            p.line_segment([v(-7.0, 0.0), v(-3.0, 4.0)], st);
            p.line_segment([v(-3.0, 4.0), v(3.0, 4.0)], st);
            p.line_segment([v(3.0, 4.0), v(7.0, 0.0)], st);
            p.line_segment([v(-6.0, 6.0), v(6.0, -6.0)], st);
        }
        _ => {
            p.circle_stroke(c, 6.0, st);
            p.line_segment([v(0.0, -3.5), v(0.0, 3.5)], st);
            p.line_segment([v(-3.0, 0.5), v(0.0, 3.5)], st);
            p.line_segment([v(3.0, 0.5), v(0.0, 3.5)], st);
        }
    }
}

fn open_folder(p: &std::path::Path) {
    let _ = std::fs::create_dir_all(p);
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("explorer").arg(p).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(p).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(p).spawn();
    }
}

/// Adds or removes Anti Sun in the current user's Windows startup list (HKCU ...\Run).
fn set_autostart(on: bool) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
        let mut cmd = std::process::Command::new("reg");
        if on {
            let Ok(exe) = std::env::current_exe() else { return };
            cmd.args(["add", key, "/v", "AntiSun", "/t", "REG_SZ", "/d", &format!("\"{}\"", exe.display()), "/f"]);
        } else {
            cmd.args(["delete", key, "/v", "AntiSun", "/f"]);
        }
        let _ = cmd.creation_flags(0x0800_0000).status();
    }
    #[cfg(not(windows))]
    let _ = on;
}

fn beep() {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", "[console]::beep(880,180);[console]::beep(1175,260)"])
            .creation_flags(0x0800_0000)
            .spawn();
    }
}

fn apply_visuals(ctx: &egui::Context, th: &Theme) {
    let mut v = if th.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = th.background();
    v.window_fill = th.background();
    v.extreme_bg_color = th.background_fade();
    v.faint_bg_color = th.background_fade();
    v.override_text_color = Some(th.type_main());
    v.selection.bg_fill = th.type_highlight().gamma_multiply(0.85);
    v.selection.stroke = Stroke::new(1.0, th.type_main());
    v.hyperlink_color = th.accent5();
    v.text_cursor.stroke = Stroke::new(2.0, th.accent1());
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, th.grid_clear());
    v.widgets.inactive.weak_bg_fill = th.background_fade();
    v.widgets.inactive.bg_fill = th.background_fade();
    v.widgets.hovered.weak_bg_fill = th.grid_superlight();
    v.widgets.active.weak_bg_fill = th.grid_clear();
    v.window_stroke = Stroke::new(1.0, th.grid_clear());
    ctx.set_visuals(v);
}

impl eframe::App for AntiSun {
    /// Runs even while the window is minimized, so the global shortcut can bring it back.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if crate::tray::take_quit() {
            println!("App wird beendet");
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if crate::tray::take_open() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        if !crate::tray::quitting() && ctx.input(|i| i.viewport().close_requested()) {
            println!("Close-Request abgefangen");
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
        if crate::hotkey::take_toggle() {
            let (focused, minimized) = ctx.input(|i| (i.viewport().focused.unwrap_or(false), i.viewport().minimized.unwrap_or(false)));
            if focused && !minimized {
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            } else {
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                self.focus_editor = true;
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let th = self.current_theme(&ctx);
        apply_visuals(&ctx, &th);
        self.tick(&ctx);
        self.shortcuts(&ctx);

        let sx = ctx.input(|i| i.smooth_scroll_delta.x);
        if sx.abs() > 0.5 && self.overlay == Overlay::None {
            self.swipe_acc += sx;
            if self.swipe_acc.abs() > 140.0 && self.swipe_cooldown.elapsed() > Duration::from_millis(450) {
                self.go(if self.swipe_acc > 0.0 { 1 } else { -1 });
                self.swipe_acc = 0.0;
                self.swipe_cooldown = Instant::now();
            }
        } else {
            self.swipe_acc *= 0.8;
        }

        self.top_bar(ui, &th);
        let idx = self.current_index();
        let text = self.data.notes[idx].content.clone();
        let kw = if self.settings.disable_keywords { Keyword::None } else { style::keyword_of(&text).0 };
        self.bottom_bar(ui, &th, kw, &text);
        let central = egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(th.background()).inner_margin(egui::Margin { left: 16, right: 12, top: 30, bottom: 8 }))
            .show(ui, |ui| {
                self.editor(ui, &th);
                ui.max_rect()
            });
        self.breathe_overlay(ui, &th, central.inner);

        match self.overlay {
            Overlay::Search => self.search_overlay(&ctx, &th),
            Overlay::Settings => self.settings_overlay(&ctx, &th),
            Overlay::Help => self.help_overlay(&ctx, &th),
            Overlay::None => {}
        }
        self.alert_overlay(&ctx, &th);

        if let Some((msg, _)) = &self.toast {
            let w = ctx.content_rect().width();
            egui::Area::new(Id::new("toast"))
                .order(egui::Order::Tooltip)
                .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -14.0))
                .interactable(false)
                .show(&ctx, |ui| {
                    ui.set_max_width(w - 40.0);
                    egui::Frame::new()
                        .fill(th.type_main().gamma_multiply(0.92))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(egui::Margin::symmetric(12, 7))
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new(msg).color(th.background()).size(13.0));
                        });
                });
        }

        if self.shot.is_none() {
            if let Some(r) = ctx.input(|i| i.viewport().inner_rect) {
                if r.width() > 100.0 && ((r.width() - self.settings.win_w).abs() > 2.0 || (r.height() - self.settings.win_h).abs() > 2.0) {
                    self.settings.win_w = r.width();
                    self.settings.win_h = r.height();
                    self.dirty = true;
                }
            }
        }

        if let Some(job) = &mut self.shot {
            job.frames += 1;
            ctx.request_repaint();
            if job.frames >= 120 && !job.requested {
                job.requested = true;
                let path = job.path.clone();
                let done = job.done.clone();
                ctx.request_screenshot(move |img| {
                    let [w, h] = img.size;
                    let mut buf = Vec::with_capacity(w * h * 4);
                    for p in &img.pixels {
                        buf.extend_from_slice(&p.to_srgba_unmultiplied());
                    }
                    if let Some(parent) = path.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    let _ = image::save_buffer(&path, &buf, w as u32, h as u32, image::ColorType::Rgba8);
                    done.store(true, Ordering::SeqCst);
                });
            }
            if job.done.load(Ordering::SeqCst) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            if job.frames > 900 {
                std::process::exit(1);
            }
        }
    }
}

impl Drop for AntiSun {
    fn drop(&mut self) {
        if self.persist {
            store::save_notes(&self.data);
            store::save_settings(&self.settings);
        }
    }
}

// ------------------------------------------------------------ first-run notes (own wording)

/// Tutorial pages in the same order as the original's first-start tutorial (welcome, math,
/// variables, conversions, sum, avg, count, list, timer, "/", breathe, shortcuts).
/// Wording is new; the welcome page sits in front, "[←]" pages lie behind it.
const TUTORIAL: [&str; 12] = [
    "Willkommen bei Anti Sun!\n\nAm besten benutzt du Anti Sun so: Notizen nie benennen, nie löschen, nie sortieren und dir keine Gedanken um sie machen.\n\nAlles ist vergänglich (Tippfehler auch).\n\n[←] Alt+← oder Strg+Ü zeigt die vorherige Notiz.",
    "math\n\nFunktionen schaltest du mit einem Schlüsselwort in der ersten Zeile ein.\n\nHier sorgt „math“ dafür, dass jede Zeile, die mit = endet, ausgerechnet wird.\n\n240 + (23 / 8) * 6 =\n\n4,25 € für Litschis + 21 € für Mondkuchen =\n\nDa geht noch mehr.\n\n[←] weiter",
    "math\n\nVariablen gehen auch: Name, Doppelpunkt, Zahl.\n\ngäste: 5\nkosten pro gast: 34 €\n\ngäste * kosten pro gast =\n\nVariablen dürfen selbst Rechnungen sein:\n\nstundenlohn: 23,75\ntagesverdienst: stundenlohn * 8 =\nmonatsgehalt: tagesverdienst * 20 =\n\nÄndere den Stundenlohn – alles rechnet sich neu.\n\n[←] weiter",
    "math\n\nUmrechnen klappt mit „to“:\n\n89 miles to km =\n32 oz to lbs =\n20 c to f =\n\n$32 USD to EUR =\n\n€23 =\n(rechnet von deiner Haupt- in die Zweitwährung, einstellbar unter Einstellungen → Schlüsselwörter)\n\n[←] weiter",
    "sum\n\nAddiert alle Zahlen im Text:\n\n2 € für Äpfel, 25 € für Bustickets, 6 € für Kaffee und 4,25 € für eine Brezel.\n\n[←] weiter",
    "avg\n\nDasselbe, nur als Durchschnitt:\n\n2 € für Äpfel, 25 € für Bustickets, 6 € für Kaffee und 4,25 € für eine Brezel.\n\n[←] weiter",
    "count\nTed\nSadie\nCarl\nAndrea\nConnie\n\nZählt die Einträge, Wörter und Zeichen.\n\n[←] weiter",
    "list: Einkauf\n- [ ] Jede Zeile wird automatisch ein Eintrag.\n\n# Mit Überschriften teilst du Listen auf\n- [ ] Abhaken fühlt sich gut an\n- [ ] klick die Box oder schreib /x ans Ende\n- [x] so wie hier\n\n[←] weiter",
    "Probier das: Schreib „timer 5“ in die leere Zeile unten und drück Enter.\n\n\n^^^ genau hier!\n\n„timer“ ist eine Stoppuhr\n„timer 5“ ist ein Countdown\n„timer 3:30“ ist ein Countdown\n„timer pomo“ ist ein Pomodoro\n„timer 52 17“ ist ein eigener Pomodoro\n\n„timer p“ pausiert / setzt fort\n„timer r“ startet neu\n„timer s“ oder Esc stoppt\n\n[←] noch 2!",
    "Und wenn ich was vergesse?\n\nTipp einfach „/“ in eine leere Zeile. <3\n\n\n^^^ hier probieren\n\n[←] noch 1!",
    "Einatmen.\n\nAusatmen.\n\nSchön.\n\n(„timer breathe“ macht das mit dir zusammen.)\n\n[←]",
    "Geschafft!\n\nStrg+F : Notizen suchen\nStrg+P : Anti Sun im Vordergrund halten\nStrg+D : Notiz löschen\nStrg+1 : zur neuesten Notiz\nStrg+Umschalt+1 : Notiz nach vorne holen\nAlt+← / Alt+→ : vorherige / nächste Notiz\nStrg+H : alle Tastenkürzel\n\nOder fahr mit der Maus an den oberen Rand für die Knöpfe.\n\nIn den Einstellungen (Strg+,) findest du Themes, Schlüsselwörter, Autostart und mehr.\n\nJetzt fang mit Strg+N deine erste Notiz an.\n\nBis zur Unendlichkeit und noch viel weiter!",
];

impl AntiSun {
    /// Puts the tutorial pages in front of the stack (welcome first).
    fn insert_tutorial(&mut self) {
        let now = store::now();
        for (k, p) in TUTORIAL.iter().enumerate() {
            let id = self.next_id();
            let mut n = Note::new(id, p);
            n.tutorial = true;
            n.created = now - k as i64;
            n.modified = n.created;
            self.data.notes.insert(k, n);
        }
        self.view = View::Stack(0);
        self.pending_cursor = Some(0);
        self.settings.seen_tutorial = true;
        self.dirty = true;
    }
}

impl AntiSun {
    fn delete_tutorial(&mut self) {
        self.data.notes.retain(|note| !note.tutorial && note.content != "# Merkur\n\nDas ist der erste von neun festen Plätzen. Diese Notiz bleibt hier.\n\nAlt+1 … Alt+9 springt zu den Plätzen." && !crate::tutorial::is_page(&note.content) && !TUTORIAL.iter().any(|page| *page == note.content));
        self.settings.seen_tutorial = true;
        self.dirty = true;
        self.view = if self.stack_indices().is_empty() && self.slot_index(1).is_some() {
            View::Slot(1)
        } else {
            View::Stack(0)
        };
        self.save();
    }
}

fn tutorial_notes() -> NoteFile {
    let mut f = NoteFile::default();
    let mut slot = Note::new(
        1,
        "# Merkur\n\nDas ist der erste von neun festen Plätzen. Diese Notiz bleibt hier.\n\nAlt+1 … Alt+9 springt zu den Plätzen.",
    );
    slot.slot = Some(1);
    f.notes.push(slot);
    f.next_id = 1;
    f
}

fn demo_notes() -> NoteFile {
    let mut f = NoteFile::default();
    // (guests, price per guest, invitations sent, order cake, shopping, milk, bread)
    let (g, p, inv, cake, shop, milk, bread) = match crate::i18n::lang() {
        1 => ("guests", "price per guest", "Invitations sent", "Order the cake", "Groceries", "Milk", "Bread"),
        2 => ("invitados", "precio", "Invitaciones enviadas", "Encargar la tarta", "Compras", "Leche", "Pan"),
        3 => ("invités", "prix par invité", "Invitations envoyées", "Commander le gâteau", "Courses", "Lait", "Pain"),
        _ => ("gäste", "preis pro gast", "Einladungen verschickt", "Kuchen bestellen", "Einkauf", "Milch", "Brot"),
    };
    f.notes.push(Note::new(
        1,
        &format!("math\n\n240 + (23 / 8) * 6 =\n\n{g}: 5\n{p}: $34\n{g} * {p} =\n\n89 miles to km =\n32 oz to lbs =\n\n- [x] {inv}\n- [ ] {cake}\n\nhttps://example.com"),
    ));
    f.notes.push(Note::new(2, &format!("list: {shop}\n- [ ] {milk}\n- [x] {bread}")));
    let mut s = Note::new(3, "# Merkur\nFeste Notiz");
    s.slot = Some(1);
    f.notes.push(s);
    f.next_id = 4;
    f
}
