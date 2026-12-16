//! Notes, settings and saving them to disk (%APPDATA%\AntiSun).

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const SLOT_COUNT: usize = 9; // "first of nine slotted notes" (tutorial string)

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Note {
    pub id: u64,
    pub content: String,
    pub created: i64,
    pub modified: i64,
    /// 1..=9 when the note lives in a slot, otherwise None (ephemeral stack).
    #[serde(default)]
    pub slot: Option<u8>,
    /// Set when the note was sent to The Void (trash).
    #[serde(default)]
    pub deleted_at: Option<i64>,
    #[serde(default)]
    pub archived: bool,
    #[serde(default)]
    pub read_only: bool,
    /// part of the built-in tutorial (can be removed in the settings)
    #[serde(default)]
    pub tutorial: bool,
}

impl Note {
    pub fn new(id: u64, content: &str) -> Self {
        let now = now();
        Note { id, content: content.into(), created: now, modified: now, slot: None, deleted_at: None, archived: false, read_only: false, tutorial: false }
    }
    pub fn first_line(&self) -> &str {
        self.content.lines().next().unwrap_or("")
    }
}

pub fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub follow_system: bool,
    pub theme: String,
    pub light_theme: String,
    pub dark_theme: String,
    pub slotted_own_theme: bool,
    pub slotted_light_theme: String,
    pub slotted_dark_theme: String,
    pub font_size: f32,
    pub double_font_size: bool,
    pub always_on_top: bool,
    pub restore_pin: bool,
    pub always_show_slot_bar: bool,
    pub start_with_new_note: bool,
    pub new_note_after_min: u32,
    pub void_days: u32,
    pub primary_currency: String,
    pub secondary_currency: String,
    pub disable_keywords: bool,
    pub skip_keyword_on_copy: bool,
    pub copy_all_when_no_selection: bool,
    pub checked_to_bottom: bool,
    pub detect_links: bool,
    pub timer_sound: bool,
    pub timer_fullscreen_alert: bool,
    pub global_hotkey: bool,
    pub autostart: bool,
    pub date_format: String,
    pub custom_templates: Vec<String>,
    pub seen_tutorial: bool,
    pub language: String,
    pub win_w: f32,
    pub win_h: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            follow_system: true,
            theme: "Nachtfahrt".into(),
            light_theme: "Vancouver".into(),
            dark_theme: "Nachtfahrt".into(),
            slotted_own_theme: false,
            slotted_light_theme: "Vancouver".into(),
            slotted_dark_theme: "Nachtfahrt".into(),
            font_size: 14.0,
            double_font_size: false,
            always_on_top: false,
            restore_pin: true,
            always_show_slot_bar: false,
            start_with_new_note: false,
            new_note_after_min: 0,
            void_days: 30,
            primary_currency: "EUR".into(),
            secondary_currency: "USD".into(),
            disable_keywords: false,
            skip_keyword_on_copy: false,
            copy_all_when_no_selection: true,
            checked_to_bottom: false,
            detect_links: true,
            timer_sound: true,
            timer_fullscreen_alert: true,
            global_hotkey: true,
            autostart: false,
            date_format: "local_long_date".into(),
            custom_templates: vec![String::new(); 10],
            seen_tutorial: false,
            language: crate::i18n::system_language(),
            win_w: 340.0,
            win_h: 420.0,
        }
    }
}

#[derive(Serialize, Deserialize, Default)]
pub struct NoteFile {
    pub next_id: u64,
    /// Ephemeral stack order: index 0 is the front (newest) note.
    pub notes: Vec<Note>,
}

pub fn data_dir() -> PathBuf {
    let base = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("AntiSun")
}

pub fn themes_dir() -> PathBuf {
    data_dir().join("Themes")
}

fn read_json<T: for<'a> Deserialize<'a> + Default>(path: &PathBuf) -> T {
    std::fs::read_to_string(path).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn write_json<T: Serialize>(path: &PathBuf, v: &T) {
    if let Some(p) = path.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    if let Ok(s) = serde_json::to_string_pretty(v) {
        // write to a temp file first so a crash never leaves a half-written file
        let tmp = path.with_extension("tmp");
        if std::fs::write(&tmp, s).is_ok() {
            let _ = std::fs::rename(&tmp, path);
        }
    }
}

static VAULT: std::sync::OnceLock<Result<crate::crypto::Vault, String>> = std::sync::OnceLock::new();
/// Set when the notes could not be opened; then nothing is ever written over them.
static BLOCK_SAVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn vault() -> Result<&'static crate::crypto::Vault, String> {
    VAULT.get_or_init(|| crate::crypto::Vault::open(&data_dir().join("key.bin"))).as_ref().map_err(|e| e.clone())
}

/// Notes are stored encrypted in notes.enc. An older plain notes.json is read once,
/// saved encrypted and then removed.
pub fn load_notes() -> Result<NoteFile, String> {
    let enc = data_dir().join("notes.enc");
    let plain = data_dir().join("notes.json");
    if enc.exists() {
        let res = std::fs::read(&enc)
            .map_err(|e| e.to_string())
            .and_then(|d| vault()?.decrypt(&d))
            .and_then(|b| serde_json::from_slice::<NoteFile>(&b).map_err(|e| e.to_string()));
        if res.is_err() {
            BLOCK_SAVE.store(true, std::sync::atomic::Ordering::SeqCst);
        }
        return res;
    }
    let f: NoteFile = read_json(&plain);
    if plain.exists() && vault().is_ok() {
        save_notes(&f);
        if enc.exists() {
            let _ = std::fs::remove_file(&plain);
            let _ = std::fs::remove_file(data_dir().join("notes.backup.json"));
        }
    }
    Ok(f)
}

pub fn save_notes(f: &NoteFile) {
    if BLOCK_SAVE.load(std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    let Ok(v) = vault() else { return };
    let Ok(json) = serde_json::to_vec(f) else { return };
    let Ok(data) = v.encrypt(&json) else { return };
    let dir = data_dir();
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("notes.enc");
    if path.exists() {
        let _ = std::fs::copy(&path, dir.join("notes.backup.enc"));
    }
    let tmp = dir.join("notes.enc.tmp");
    if std::fs::write(&tmp, data).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
    }
}

pub fn load_settings() -> Settings {
    read_json(&data_dir().join("settings.json"))
}

pub fn save_settings(s: &Settings) {
    write_json(&data_dir().join("settings.json"), s);
}
