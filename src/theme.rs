//! Colour themes. Every theme has the same 24 colour slots as the original
//! (background, backgroundFade, typeMain ... gridBold), see MECHANICS.md.

use eframe::egui::Color32;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[path = "theme_data.rs"]
mod theme_data;

pub const FIELDS: [&str; 24] = [
    "background",
    "backgroundFade",
    "typeMain",
    "typeSubtle",
    "typeSubtlePlus",
    "typeHighlight",
    "typeLight",
    "typeSuperlight",
    "typeHyperLight",
    "typeReverse",
    "accent1Main",
    "accent1Secondary",
    "accent1Tertiary",
    "accent2Main",
    "accent2Secondary",
    "accent3Main",
    "accent3Secondary",
    "accent4Main",
    "accent4Secondary",
    "accent5Main",
    "accent5Secondary",
    "gridSuperlight",
    "gridClear",
    "gridBold",
];

/// Display names. Pop-culture names of the original are replaced by neutral ones;
/// the second value is the slot order in the original list.
fn display_name(original: &str) -> &'static str {
    match original {
        "Vancouver" => "Vancouver",
        "Tokyo Drift" => "Nachtfahrt",
        "Gundam Wing" => "Mecha",
        "Vendetta" => "Rotmaske",
        "Totoro" => "Waldgeist",
        "Mononoke" => "Urwald",
        "Agrabah" => "Wüstennacht",
        "Knight" => "Ritter",
        "Shadow Moses" => "Schneebasis",
        "Piccolo" => "Grünling",
        "Tartan" => "Tartan",
        "Muad'Dib" => "Düne",
        "Sanrio" => "Bonbon",
        _ => "Theme",
    }
}

#[derive(Clone, Debug)]
pub struct Theme {
    pub name: String,
    pub dark: bool,
    pub custom: bool,
    pub c: [Color32; 24],
}

#[allow(dead_code)]
impl Theme {
    pub fn background(&self) -> Color32 { self.c[0] }
    pub fn background_fade(&self) -> Color32 { self.c[1] }
    pub fn type_main(&self) -> Color32 { self.c[2] }
    pub fn type_subtle(&self) -> Color32 { self.c[3] }
    pub fn type_subtle_plus(&self) -> Color32 { self.c[4] }
    pub fn type_highlight(&self) -> Color32 { self.c[5] }
    pub fn type_light(&self) -> Color32 { self.c[6] }
    pub fn type_superlight(&self) -> Color32 { self.c[7] }
    pub fn type_hyperlight(&self) -> Color32 { self.c[8] }
    pub fn type_reverse(&self) -> Color32 { self.c[9] }
    pub fn accent1(&self) -> Color32 { self.c[10] }
    pub fn accent1b(&self) -> Color32 { self.c[11] }
    pub fn accent1c(&self) -> Color32 { self.c[12] }
    pub fn accent2(&self) -> Color32 { self.c[13] }
    pub fn accent2b(&self) -> Color32 { self.c[14] }
    pub fn accent3(&self) -> Color32 { self.c[15] }
    pub fn accent3b(&self) -> Color32 { self.c[16] }
    pub fn accent4(&self) -> Color32 { self.c[17] }
    pub fn accent4b(&self) -> Color32 { self.c[18] }
    pub fn accent5(&self) -> Color32 { self.c[19] }
    pub fn accent5b(&self) -> Color32 { self.c[20] }
    pub fn grid_superlight(&self) -> Color32 { self.c[21] }
    pub fn grid_clear(&self) -> Color32 { self.c[22] }
    pub fn grid_bold(&self) -> Color32 { self.c[23] }
}

pub fn parse_hex(s: &str) -> Option<Color32> {
    let h = s.trim().trim_start_matches('#');
    let v = |i: usize| u8::from_str_radix(h.get(i..i + 2)?, 16).ok();
    match h.len() {
        6 => Some(Color32::from_rgb(v(0)?, v(2)?, v(4)?)),
        8 => Some(Color32::from_rgba_unmultiplied(v(0)?, v(2)?, v(4)?, v(6)?)),
        3 => {
            let d = |i: usize| u8::from_str_radix(&h[i..i + 1].repeat(2), 16).ok();
            Some(Color32::from_rgb(d(0)?, d(1)?, d(2)?))
        }
        _ => None,
    }
}

pub fn to_hex(c: Color32) -> String {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    if a == 255 {
        format!("#{r:02X}{g:02X}{b:02X}")
    } else {
        format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
    }
}

pub fn builtin() -> Vec<Theme> {
    theme_data::BUILTIN
        .iter()
        .map(|(name, dark, _src, cols)| {
            let mut c = [Color32::BLACK; 24];
            for (i, h) in cols.iter().enumerate() {
                c[i] = parse_hex(h).unwrap_or(Color32::GRAY);
            }
            Theme { name: display_name(name).to_string(), dark: *dark, custom: false, c }
        })
        .collect()
}

/// Theme file format (JSON): {"name": "...", "isDarkTheme": true, "background": "#RRGGBB", ...}
/// Keys are the 24 slot names. Missing slots are filled from a base theme.
/// Also accepts the slots inside a "colors" object.
#[derive(Serialize, Deserialize, Default)]
pub struct ThemeFile {
    #[serde(default)]
    pub name: String,
    #[serde(default, rename = "isDarkTheme", alias = "isDark", alias = "dark")]
    pub is_dark: Option<bool>,
    #[serde(flatten)]
    pub rest: BTreeMap<String, serde_json::Value>,
}

pub fn from_json(text: &str, fallback_name: &str, base_light: &Theme, base_dark: &Theme) -> Result<Theme, String> {
    let f: ThemeFile = serde_json::from_str(text).map_err(|e| format!("Theme-Datei unlesbar: {e}"))?;
    let mut map: BTreeMap<String, String> = BTreeMap::new();
    let mut collect = |m: &BTreeMap<String, serde_json::Value>| {
        for (k, v) in m {
            if let Some(s) = v.as_str() {
                map.insert(k.to_lowercase(), s.to_string());
            }
        }
    };
    collect(&f.rest);
    if let Some(serde_json::Value::Object(o)) = f.rest.get("colors") {
        let m: BTreeMap<String, serde_json::Value> = o.clone().into_iter().collect();
        collect(&m);
    }
    let bg = map.get("background").and_then(|s| parse_hex(s));
    let dark = f.is_dark.unwrap_or_else(|| {
        bg.map(|c| {
            let [r, g, b, _] = c.to_array();
            (r as u32 * 299 + g as u32 * 587 + b as u32 * 114) / 1000 < 128
        })
        .unwrap_or(false)
    });
    let base = if dark { base_dark } else { base_light };
    let mut c = base.c;
    let mut found = 0;
    for (i, key) in FIELDS.iter().enumerate() {
        if let Some(col) = map.get(&key.to_lowercase()).and_then(|s| parse_hex(s)) {
            c[i] = col;
            found += 1;
        }
    }
    if found == 0 {
        return Err("Keine Farben gefunden (erwartet z.B. \"background\": \"#202020\")".into());
    }
    let name = if f.name.trim().is_empty() { fallback_name.to_string() } else { f.name.trim().to_string() };
    Ok(Theme { name, dark, custom: true, c })
}

pub fn to_json(t: &Theme) -> String {
    let mut m = serde_json::Map::new();
    m.insert("name".into(), t.name.clone().into());
    m.insert("isDarkTheme".into(), t.dark.into());
    for (i, k) in FIELDS.iter().enumerate() {
        m.insert((*k).into(), to_hex(t.c[i]).into());
    }
    serde_json::to_string_pretty(&serde_json::Value::Object(m)).unwrap_or_default()
}
