//! Slash commands ("/today", "/roll(4d6)", "/uppercase_line" ...).
//! The command list mirrors the original's bundled (non-AI) extensions, see MECHANICS.md;
//! every command is implemented here from its description.

use crate::calc::{fmt_num, numbers_in};
use chrono::{Datelike, Duration, Local, NaiveDate, Weekday};
use rand::Rng;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Insert,
    ReplaceLine,
    ReplaceAll,
    OpenUrl,
}

pub struct Cmd {
    pub name: &'static str,
    pub group: &'static str,
    pub kind: Kind,
    pub help: &'static str,
    pub example: &'static str,
}

macro_rules! c {
    ($n:expr, $g:expr, $k:ident, $h:expr, $e:expr) => {
        Cmd { name: $n, group: $g, kind: Kind::$k, help: $h, example: $e }
    };
}

pub fn help_text(cmd: &Cmd) -> &'static str { cmd.help }
pub fn group_name(group: &str) -> &str { group }

pub const COMMANDS: &[Cmd] = &[
    c!("today", "Datum", Insert, "Heutiges Datum einfügen, optional +/- Tage", "/today(3)"),
    c!("tomorrow", "Datum", Insert, "Morgiges Datum einfügen", "/tomorrow"),
    c!("yesterday", "Datum", Insert, "Gestriges Datum einfügen", "/yesterday"),
    c!("business_day", "Datum", Insert, "Datum in N Werktagen (ohne Wochenende)", "/business_day(5)"),
    c!("roll", "Zufall", Insert, "Würfeln: 20, d20 oder 4d6 (Standard d6)", "/roll(4d6)"),
    c!("random_number", "Zufall", Insert, "Zufallszahl zwischen zwei Werten", "/random_number(1, 100)"),
    c!("random_letters", "Zufall", Insert, "Zufällige Buchstaben", "/random_letters(8)"),
    c!("random_quote", "Zufall", Insert, "Zufälliges Zitat", "/random_quote"),
    c!("random_wiki", "Zufall", OpenUrl, "Zufällige Wikipedia-Seite öffnen", "/random_wiki"),
    c!("uppercase_line", "Zeile", ReplaceLine, "Zeile in GROSSBUCHSTABEN", "text /uppercase_line"),
    c!("lowercase_line", "Zeile", ReplaceLine, "Zeile in kleinbuchstaben", "text /lowercase_line"),
    c!("sentence_case_line", "Zeile", ReplaceLine, "Zeile in Satzschreibung", "text /sentence_case_line"),
    c!("title_case_line", "Zeile", ReplaceLine, "Zeile In Titelschreibung", "text /title_case_line"),
    c!("camel_case", "Zeile", ReplaceLine, "Zeile in camelCase", "text /camel_case"),
    c!("snake_case", "Zeile", ReplaceLine, "Zeile in snake_case", "text /snake_case"),
    c!("kebab_case", "Zeile", ReplaceLine, "Zeile in kebab-case", "text /kebab_case"),
    c!("remove_quotes_line", "Zeile", ReplaceLine, "Anführungszeichen um die Zeile entfernen", "\"text\" /remove_quotes_line"),
    c!("remove_all_whitespace", "Zeile", ReplaceLine, "Alle Leerzeichen der Zeile entfernen", "a b c /remove_all_whitespace"),
    c!("trim_whitespace", "Zeile", ReplaceLine, "Leerzeichen am Anfang/Ende entfernen", "  text  /trim_whitespace"),
    c!("replace", "Text", ReplaceAll, "Suchen und ersetzen in der ganzen Notiz", "/replace(alt, neu)"),
    c!("append", "Text", ReplaceAll, "Text ans Ende anhängen", "/append(Ende)"),
    c!("prepend", "Text", ReplaceAll, "Text an den Anfang setzen", "/prepend(Anfang)"),
    c!("uppercase", "Text", ReplaceAll, "Ganze Notiz in GROSSBUCHSTABEN", "/uppercase"),
    c!("lowercase", "Text", ReplaceAll, "Ganze Notiz in kleinbuchstaben", "/lowercase"),
    c!("sentence_case", "Text", ReplaceAll, "Ganze Notiz in Satzschreibung", "/sentence_case"),
    c!("title_case", "Text", ReplaceAll, "Ganze Notiz In Titelschreibung", "/title_case"),
    c!("capitalize_first", "Text", ReplaceAll, "Ersten Buchstaben großschreiben", "/capitalize_first"),
    c!("remove_quotes", "Text", ReplaceAll, "Anführungszeichen um die Notiz entfernen", "/remove_quotes"),
    c!("sort_lines_alpha", "Sortieren", ReplaceAll, "Zeilen alphabetisch (umgekehrt, erste Zeile überspringen)", "/sort_lines_alpha(false, false)"),
    c!("sort_lines_number", "Sortieren", ReplaceAll, "Nach der ersten Zahl jeder Zeile sortieren", "/sort_lines_number"),
    c!("sort_lines_number_last", "Sortieren", ReplaceAll, "Nach der letzten Zahl jeder Zeile sortieren", "/sort_lines_number_last"),
    c!("sort_lines_reverse", "Sortieren", ReplaceAll, "Reihenfolge der Zeilen umdrehen", "/sort_lines_reverse"),
    c!("commas_to_list", "Listen", ReplaceAll, "Kommagetrennte Einträge zu Zeilen", "/commas_to_list"),
    c!("commas_to", "Listen", ReplaceAll, "Kommas durch eigenes Trennzeichen ersetzen", "/commas_to( | )"),
    c!("lines_to_commas", "Listen", ReplaceAll, "Zeilen zu kommagetrennter Liste", "/lines_to_commas"),
    c!("lines_to", "Listen", ReplaceAll, "Zeilen mit eigenem Trennzeichen verbinden", "/lines_to(; )"),
    c!("remove_lines_with", "Filtern", ReplaceAll, "Zeilen mit diesem Text entfernen", "/remove_lines_with(foo)"),
    c!("remove_lines_without", "Filtern", ReplaceAll, "Zeilen ohne diesen Text entfernen", "/remove_lines_without(foo)"),
    c!("remove_lines_empty", "Filtern", ReplaceAll, "Leere Zeilen entfernen", "/remove_lines_empty"),
    c!("keep_lines_with", "Filtern", ReplaceAll, "Nur Zeilen mit diesem Text behalten", "/keep_lines_with(foo)"),
    c!("keep_lines_without", "Filtern", ReplaceAll, "Nur Zeilen ohne diesen Text behalten", "/keep_lines_without(foo)"),
    c!("trim_each_whitespace", "Filtern", ReplaceAll, "Leerzeichen jeder Zeile trimmen", "/trim_each_whitespace"),
    c!("remove_each_after", "Filtern", ReplaceAll, "Alles nach dem Trennzeichen entfernen", "/remove_each_after(-)"),
    c!("remove_each_before", "Filtern", ReplaceAll, "Alles vor dem Trennzeichen entfernen", "/remove_each_before(-)"),
    c!("keep_between", "Filtern", ReplaceAll, "Nur Text zwischen zwei Zeichen behalten", "/keep_between([, ])"),
    c!("remove_between", "Filtern", ReplaceAll, "Text zwischen zwei Zeichen entfernen", "/remove_between((, ))"),
    c!("dedupe_lines", "Filtern", ReplaceAll, "Doppelte Zeilen entfernen (first/last)", "/dedupe_lines(first)"),
    c!("get_dupes", "Filtern", Insert, "Doppelte Zeilen gruppiert anzeigen", "/get_dupes"),
    c!("checked_to_bottom", "Checklisten", ReplaceAll, "Abgehakte Einträge nach unten", "/checked_to_bottom"),
    c!("remove_checked", "Checklisten", ReplaceAll, "Abgehakte Einträge entfernen", "/remove_checked"),
    c!("regex_remove", "Regex", ReplaceAll, "Alles entfernen, was zum Muster passt", "/regex_remove(\\d+)"),
    c!("regex_keep", "Regex", ReplaceAll, "Nur Treffer des Musters behalten", "/regex_keep(\\w+@\\w+\\.\\w+)"),
    c!("regex_insert", "Regex", Insert, "Treffer mit Trennzeichen einfügen", "/regex_insert(\\d+, , )"),
    c!("todo", "Vorlagen", Insert, "Tages-To-do-Vorlage", "/todo"),
    c!("bullet", "Vorlagen", Insert, "Bullet-Journal-Vorlage", "/bullet"),
    c!("sorry", "Vorlagen", Insert, "Entschuldigungs-Vorlage", "/sorry"),
    c!("reflect", "Vorlagen", Insert, "Tagesreflexion-Vorlage", "/reflect"),
    c!("standup", "Vorlagen", Insert, "Standup-Vorlage", "/standup"),
    c!("one_on_one", "Vorlagen", Insert, "1:1-Gesprächs-Vorlage", "/one_on_one"),
    c!("custom_template_1", "Vorlagen", Insert, "Eigene Vorlage 1 (Einstellungen)", "/custom_template_1"),
    c!("custom_template_2", "Vorlagen", Insert, "Eigene Vorlage 2", "/custom_template_2"),
    c!("custom_template_3", "Vorlagen", Insert, "Eigene Vorlage 3", "/custom_template_3"),
    c!("custom_template_4", "Vorlagen", Insert, "Eigene Vorlage 4", "/custom_template_4"),
    c!("custom_template_5", "Vorlagen", Insert, "Eigene Vorlage 5", "/custom_template_5"),
    c!("custom_template_6", "Vorlagen", Insert, "Eigene Vorlage 6", "/custom_template_6"),
    c!("custom_template_7", "Vorlagen", Insert, "Eigene Vorlage 7", "/custom_template_7"),
    c!("custom_template_8", "Vorlagen", Insert, "Eigene Vorlage 8", "/custom_template_8"),
    c!("custom_template_9", "Vorlagen", Insert, "Eigene Vorlage 9", "/custom_template_9"),
    c!("custom_template_10", "Vorlagen", Insert, "Eigene Vorlage 10", "/custom_template_10"),
    c!("csv_to_json", "JSON", ReplaceAll, "CSV zu JSON (erste Zeile = Schlüssel)", "/csv_to_json"),
    c!("json_sort", "JSON", ReplaceAll, "Objekte nach Schlüssel sortieren", "/json_sort(name, false)"),
    c!("json_sort_array", "JSON", ReplaceAll, "Einfaches Array sortieren", "/json_sort_array(false)"),
    c!("json_filter", "JSON", ReplaceAll, "Nur Objekte mit key=value behalten", "/json_filter(status, aktiv)"),
    c!("json_filter_out", "JSON", ReplaceAll, "Objekte mit key=value entfernen", "/json_filter_out(status, alt)"),
    c!("json_add_key", "JSON", ReplaceAll, "Schlüssel zu allen Objekten hinzufügen", "/json_add_key(neu, wert)"),
    c!("json_remove_key", "JSON", ReplaceAll, "Schlüssel aus allen Objekten entfernen", "/json_remove_key(alt)"),
    c!("json_set_key", "JSON", ReplaceAll, "Schlüssel in allen Objekten setzen", "/json_set_key(status, fertig)"),
    c!("json_append_key", "JSON", ReplaceAll, "Wert hinten an Schlüssel anhängen", "/json_append_key(name, _x)"),
    c!("json_prepend_key", "JSON", ReplaceAll, "Wert vorne an Schlüssel setzen", "/json_prepend_key(name, x_)"),
    c!("json_get_dupes", "JSON", Insert, "Doppelte Objekte/Werte finden", "/json_get_dupes(id)"),
    c!("json_dedupe", "JSON", ReplaceAll, "Exakte Duplikate entfernen", "/json_dedupe"),
    c!("json_get", "JSON", Insert, "Wert per Pfad holen (user.name)", "/json_get(user.name)"),
    c!("json_set", "JSON", ReplaceAll, "Wert per Pfad setzen", "/json_set(user.name, Luna)"),
    c!("json_format", "JSON", ReplaceAll, "JSON formatieren (pretty/compact/minified)", "/json_format(pretty)"),
    c!("loan", "Finanzen", Insert, "Kredit: Betrag, Zins %, Jahre", "/loan(20000, 5, 4)"),
    c!("mortgage", "Finanzen", Insert, "Hypothek: Preis, Anzahlung %, Zins %, Jahre", "/mortgage(400000, 20, 4, 25)"),
    c!("investment", "Finanzen", Insert, "Anlage: Start, monatlich, Rendite %, Jahre, Steuer %, Inflation %", "/investment(1000, 200, 7, 20)"),
    c!("fire_amount", "Finanzen", Insert, "Jährliches Einkommen aus Vermögen (Entnahmerate %)", "/fire_amount(800000, 4)"),
    c!("fire_plan", "Finanzen", Insert, "Weg zur finanziellen Freiheit: Ausgaben/Jahr, Vermögen, Sparrate/Jahr, Rendite %", "/fire_plan(40000, 50000, 20000, 7)"),
    c!("pv", "Finanzen", Insert, "Barwert: Zukunftswert, Zins %, Jahre", "/pv(10000, 5, 10)"),
    c!("fv_simple", "Finanzen", Insert, "Zukunftswert: Betrag, Zins %, Jahre", "/fv_simple(10000, 5, 10)"),
    c!("fv", "Finanzen", Insert, "FV wie Excel: Zins pro Periode %, Perioden, Zahlung, Barwert", "/fv(0.5, 120, -100, 0)"),
    c!("pmt", "Finanzen", Insert, "PMT wie Excel: Zins pro Periode %, Perioden, Barwert", "/pmt(0.4167, 360, 300000)"),
    c!("npv", "Finanzen", ReplaceLine, "NPV der Zahlen in der Zeile: Zins %", "-1000 300 400 500 /npv(8)"),
    c!("irr", "Finanzen", ReplaceLine, "IRR der Zahlen in der Zeile", "-1000 300 400 500 /irr"),
    c!("tax", "Finanzen", Insert, "Steuer: Einkommen, Steuersatz %", "/tax(50000, 30)"),
    c!("growth", "Business", Insert, "Prozentuales Wachstum zwischen den Zahlen der Notiz", "/growth"),
    c!("forecast", "Business", Insert, "Lineare Prognose aus den Zahlen der Notiz", "/forecast(3)"),
    c!("cac", "Business", Insert, "Kundengewinnungskosten-Vorlage", "/cac"),
    c!("ab_test", "Business", Insert, "A/B-Test-Signifikanz: Besucher A, Conversions A, Besucher B, Conversions B", "/ab_test(1000, 50, 1000, 70)"),
    c!("sample_size", "Business", Insert, "Stichprobengröße: Basisrate %, minimaler Effekt %", "/sample_size(5, 20)"),
    c!("retention_churn", "Business", Insert, "Retention/Churn-Vorlage", "/retention_churn"),
    c!("ltv", "Business", Insert, "Customer-Lifetime-Value-Vorlage", "/ltv"),
    c!("arpu", "Business", Insert, "Umsatz pro Nutzer-Vorlage", "/arpu"),
    c!("arppu", "Business", Insert, "Umsatz pro zahlendem Nutzer-Vorlage", "/arppu"),
    c!("runway", "Business", Insert, "Cash-Runway-Vorlage", "/runway"),
    c!("saas_pricing", "Business", Insert, "SaaS-Preis-Vorlage", "/saas_pricing"),
];

pub fn find(name: &str) -> Option<&'static Cmd> {
    COMMANDS.iter().find(|c| c.name.eq_ignore_ascii_case(name))
}

pub fn matching(prefix: &str) -> Vec<&'static Cmd> {
    let p = prefix.to_lowercase();
    let mut v: Vec<&Cmd> = COMMANDS.iter().filter(|c| c.name.starts_with(&p)).collect();
    if !p.is_empty() {
        for c in COMMANDS.iter() {
            if !c.name.starts_with(&p) && c.name.contains(&p) {
                v.push(c);
            }
        }
    }
    v
}

pub enum Outcome {
    Insert(String),
    ReplaceLine(String),
    ReplaceAll(String),
    OpenUrl(String),
}

pub struct Ctx<'a> {
    pub line_before: &'a str,
    pub text: &'a str,
    pub date_format: &'a str,
    pub templates: &'a [String],
}

/// Finds "/name" or "/name(args)" at the end of a line.
/// Returns (text before the command, command name, args).
pub fn detect(line: &str) -> Option<(String, String, Vec<String>)> {
    let t = line.trim_end();
    let mut search = t.len();
    while let Some(slash) = t[..search].rfind('/') {
        if slash == 0 || t[..slash].ends_with(char::is_whitespace) {
            let after = &t[slash + 1..];
            let name: String = after.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            if !name.is_empty() && find(&name).is_some() {
                let rest = &after[name.len()..];
                if rest.is_empty() {
                    return Some((t[..slash].trim_end().to_string(), name.to_lowercase(), vec![]));
                }
                if rest.starts_with('(') && rest.ends_with(')') {
                    let inner = &rest[1..rest.len() - 1];
                    let lname = name.to_lowercase();
                    // delimiter commands keep their argument exactly, spaces included
                    let args = if matches!(lname.as_str(), "commas_to" | "lines_to") && !inner.is_empty() {
                        vec![strip_wrapping_quotes(inner)]
                    } else {
                        split_args(inner)
                    };
                    return Some((t[..slash].trim_end().to_string(), lname, args));
                }
            }
        }
        if slash == 0 {
            break;
        }
        search = slash;
    }
    None
}

fn strip_wrapping_quotes(s: &str) -> String {
    let t = s.trim();
    if t.len() >= 2 && ((t.starts_with('"') && t.ends_with('"')) || (t.starts_with('\'') && t.ends_with('\''))) {
        t[1..t.len() - 1].to_string()
    } else {
        s.to_string()
    }
}

/// Splits on commas outside quotes. Quoted args keep their inner spaces;
/// an argument that is only spaces is kept as-is (used as a delimiter).
pub fn split_args(s: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    let mut q: Option<char> = None;
    for ch in s.chars() {
        match q {
            Some(c) if ch == c => {
                q = None;
                cur.push(ch);
            }
            Some(_) => cur.push(ch),
            None if ch == '"' || ch == '\'' => {
                q = Some(ch);
                cur.push(ch);
            }
            None if ch == ',' => out.push(std::mem::take(&mut cur)),
            None => cur.push(ch),
        }
    }
    out.push(cur);
    let out: Vec<String> = out
        .into_iter()
        .map(|a| {
            let t = a.trim();
            if t.len() >= 2 && ((t.starts_with('"') && t.ends_with('"')) || (t.starts_with('\'') && t.ends_with('\''))) {
                t[1..t.len() - 1].to_string()
            } else if t.is_empty() && !a.is_empty() {
                a
            } else {
                t.to_string()
            }
        })
        .collect();
    if out.len() == 1 && out[0].is_empty() {
        vec![]
    } else {
        out
    }
}

fn arg<'a>(a: &'a [String], i: usize, d: &'a str) -> &'a str {
    a.get(i).map(|s| s.as_str()).filter(|s| !s.trim().is_empty()).unwrap_or(d)
}
fn num(a: &[String], i: usize, d: f64) -> f64 {
    a.get(i).and_then(|s| crate::calc::eval_expr(s).ok()).unwrap_or(d)
}
fn flag(a: &[String], i: usize) -> bool {
    matches!(a.get(i).map(|s| s.trim().to_lowercase()).as_deref(), Some("true" | "yes" | "1" | "ja" | "reverse" | "desc"))
}

pub fn format_date(d: NaiveDate, fmt: &str) -> String {
    const MONTHS: [&str; 12] =
        ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"];
    const MONTHS_EN: [&str; 12] =
        ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    match fmt {
        "local_short_date" => d.format("%d.%m.%y").to_string(),
        "us_mdy" => format!("{} {}, {}", MONTHS_EN[d.month0() as usize], d.day(), d.year()),
        "yyyy-mm-dd" => d.format("%Y-%m-%d").to_string(),
        _ => format!("{}. {} {}", d.day(), MONTHS[d.month0() as usize], d.year()),
    }
}

fn title_case(s: &str) -> String {
    s.split(' ')
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn sentence_case(s: &str) -> String {
    let mut out = String::new();
    let mut cap = true;
    for ch in s.chars() {
        if cap && ch.is_alphabetic() {
            out.extend(ch.to_uppercase());
            cap = false;
        } else {
            out.extend(ch.to_lowercase());
        }
        if ".!?\n".contains(ch) {
            cap = true;
        }
    }
    out
}

fn words(s: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    let chars: Vec<char> = s.chars().collect();
    for (i, &ch) in chars.iter().enumerate() {
        if ch.is_alphanumeric() {
            if ch.is_uppercase() && !cur.is_empty() && i > 0 && chars[i - 1].is_lowercase() {
                out.push(std::mem::take(&mut cur));
            }
            cur.extend(ch.to_lowercase());
        } else if !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn strip_quotes(s: &str) -> String {
    let t = s.trim();
    for (a, b) in [('"', '"'), ('\'', '\''), ('“', '”'), ('„', '“'), ('«', '»'), ('`', '`')] {
        if t.chars().count() >= 2 && t.starts_with(a) && t.ends_with(b) {
            return t[a.len_utf8()..t.len() - b.len_utf8()].to_string();
        }
    }
    t.to_string()
}

fn lines(t: &str) -> Vec<String> {
    t.split('\n').map(String::from).collect()
}

fn is_checked(l: &str) -> bool {
    let t = l.trim_start();
    t.starts_with("- [x]") || t.starts_with("- [X]") || t.starts_with("[x]")
}

fn money(v: f64) -> String {
    let s = fmt_num((v * 100.0).round() / 100.0);
    if s.contains('.') && s.split('.').nth(1).map(|f| f.len()) == Some(1) {
        format!("{s}0")
    } else {
        s
    }
}

fn r2(v: f64) -> String {
    fmt_num((v * 100.0).round() / 100.0)
}

fn payment(principal: f64, rate_pct_year: f64, years: f64) -> f64 {
    let r = rate_pct_year / 100.0 / 12.0;
    let n = years * 12.0;
    if r == 0.0 {
        principal / n
    } else {
        principal * r / (1.0 - (1.0 + r).powf(-n))
    }
}

fn parse_json(t: &str) -> Result<serde_json::Value, String> {
    serde_json::from_str(t.trim()).map_err(|e| format!("Kein gültiges JSON: {e}"))
}
fn pretty(v: &serde_json::Value) -> String {
    serde_json::to_string_pretty(v).unwrap_or_default()
}
fn json_str(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}
fn json_val(s: &str) -> serde_json::Value {
    serde_json::from_str(s).unwrap_or_else(|_| serde_json::Value::String(s.to_string()))
}

fn count_dupes(keys: impl Iterator<Item = String>) -> Vec<String> {
    let mut counts: Vec<(String, usize)> = vec![];
    for k in keys {
        if k.is_empty() {
            continue;
        }
        match counts.iter_mut().find(|(x, _)| *x == k) {
            Some(e) => e.1 += 1,
            None => counts.push((k, 1)),
        }
    }
    counts.into_iter().filter(|(_, n)| *n > 1).map(|(k, n)| format!("{k} (×{n})")).collect()
}

const QUOTES: &[&str] = &[
    "Der beste Zeitpunkt, einen Baum zu pflanzen, war vor zwanzig Jahren. Der zweitbeste ist jetzt. – Sprichwort",
    "Einfachheit ist die höchste Stufe der Vollendung. – Leonardo da Vinci",
    "Phantasie ist wichtiger als Wissen. – Albert Einstein",
    "Der Weg ist das Ziel. – Konfuzius",
    "Auch aus Steinen, die einem in den Weg gelegt werden, kann man Schönes bauen. – Johann Wolfgang von Goethe",
    "Es ist nicht wenig Zeit, die wir haben, sondern es ist viel Zeit, die wir nicht nutzen. – Seneca",
    "Man muss das Unmögliche versuchen, um das Mögliche zu erreichen. – Hermann Hesse",
    "Das Glück deines Lebens hängt von der Beschaffenheit deiner Gedanken ab. – Marc Aurel",
];

pub fn run(name: &str, a: &[String], cx: &Ctx) -> Result<Outcome, String> {
    use Outcome::*;
    let today = Local::now().date_naive();
    let all = cx.text;
    let ls = || lines(all);
    let join = |v: Vec<String>| v.join("\n");
    let line = cx.line_before;
    Ok(match name {
        "today" => Insert(format_date(today + Duration::days(num(a, 0, 0.0) as i64), cx.date_format)),
        "tomorrow" => Insert(format_date(today + Duration::days(1 + num(a, 0, 0.0) as i64), cx.date_format)),
        "yesterday" => Insert(format_date(today - Duration::days(1 + num(a, 0, 0.0) as i64), cx.date_format)),
        "business_day" => {
            let n = num(a, 0, 1.0) as i64;
            let mut d = today;
            let mut left = n.abs();
            let step = if n >= 0 { 1 } else { -1 };
            while left > 0 {
                d += Duration::days(step);
                if !matches!(d.weekday(), Weekday::Sat | Weekday::Sun) {
                    left -= 1;
                }
            }
            Insert(format_date(d, cx.date_format))
        }
        "roll" => {
            let spec = arg(a, 0, "d6").to_lowercase().replace(' ', "");
            let (count, sides) = if let Some(p) = spec.find('d') {
                let c = if p == 0 { 1 } else { spec[..p].parse::<u32>().map_err(|_| "Würfelangabe?")? };
                (c, spec[p + 1..].parse::<u32>().map_err(|_| "Würfelangabe?")?)
            } else {
                (1, spec.parse::<u32>().map_err(|_| "Würfelangabe?")?)
            };
            if sides < 2 || count < 1 || count > 100 {
                return Err("Würfel: 2+ Seiten, 1–100 Würfel".into());
            }
            let mut rng = rand::rng();
            let rolls: Vec<u32> = (0..count).map(|_| rng.random_range(1..=sides)).collect();
            if count == 1 {
                Insert(format!("🎲 D{sides}: {}", rolls[0]))
            } else {
                let total: u32 = rolls.iter().sum();
                let parts: Vec<String> = rolls.iter().map(|r| r.to_string()).collect();
                Insert(format!("🎲 {count}D{sides}: {} = {total}", parts.join(" + ")))
            }
        }
        "random_number" => {
            let lo = num(a, 0, 1.0);
            let hi = num(a, 1, 100.0);
            let (lo, hi) = if lo <= hi { (lo, hi) } else { (hi, lo) };
            let mut rng = rand::rng();
            if lo.fract() == 0.0 && hi.fract() == 0.0 {
                Insert(rng.random_range(lo as i64..=hi as i64).to_string())
            } else {
                Insert(r2(rng.random_range(lo..=hi)))
            }
        }
        "random_letters" => {
            let n = num(a, 0, 1.0).clamp(1.0, 1000.0) as usize;
            let mut rng = rand::rng();
            Insert((0..n).map(|_| (b'A' + rng.random_range(0..26u8)) as char).collect())
        }
        "random_quote" => Insert(QUOTES[rand::rng().random_range(0..QUOTES.len())].to_string()),
        "random_wiki" => OpenUrl("https://de.wikipedia.org/wiki/Spezial:Zuf%C3%A4llige_Seite".into()),
        "uppercase_line" => ReplaceLine(line.to_uppercase()),
        "lowercase_line" => ReplaceLine(line.to_lowercase()),
        "sentence_case_line" => ReplaceLine(sentence_case(line)),
        "title_case_line" => ReplaceLine(title_case(line)),
        "camel_case" => {
            let w = words(line);
            ReplaceLine(w.iter().enumerate().map(|(i, s)| if i == 0 { s.clone() } else { title_case(s) }).collect::<String>())
        }
        "snake_case" => ReplaceLine(words(line).join("_")),
        "kebab_case" => ReplaceLine(words(line).join("-")),
        "remove_quotes_line" => ReplaceLine(strip_quotes(line)),
        "remove_all_whitespace" => ReplaceLine(line.chars().filter(|c| !c.is_whitespace()).collect()),
        "trim_whitespace" => ReplaceLine(line.trim().to_string()),
        "replace" => {
            let f = a.first().filter(|s| !s.is_empty()).ok_or("Was soll ersetzt werden? /replace(alt, neu)")?;
            ReplaceAll(all.replace(f.as_str(), a.get(1).map(|s| s.as_str()).unwrap_or("")))
        }
        "append" => ReplaceAll(format!("{}\n{}", all.trim_end_matches('\n'), a.join(","))),
        "prepend" => ReplaceAll(format!("{}{}", a.join(","), all)),
        "uppercase" => ReplaceAll(all.to_uppercase()),
        "lowercase" => ReplaceAll(all.to_lowercase()),
        "sentence_case" => ReplaceAll(sentence_case(all)),
        "title_case" => ReplaceAll(join(ls().iter().map(|l| title_case(l)).collect())),
        "capitalize_first" => {
            let mut out = String::new();
            let mut done = false;
            for ch in all.chars() {
                if !done && ch.is_alphabetic() {
                    out.extend(ch.to_uppercase());
                    done = true;
                } else {
                    out.push(ch);
                }
            }
            ReplaceAll(out)
        }
        "remove_quotes" => ReplaceAll(strip_quotes(all)),
        "sort_lines_alpha" => {
            let mut v = ls();
            let head = if flag(a, 1) && !v.is_empty() { Some(v.remove(0)) } else { None };
            v.retain(|l| !l.trim().is_empty());
            v.sort_by_key(|l| l.to_lowercase());
            if flag(a, 0) {
                v.reverse();
            }
            if let Some(h) = head {
                v.insert(0, h);
            }
            ReplaceAll(join(v))
        }
        "sort_lines_number" | "sort_lines_number_last" => {
            let mut v = ls();
            v.retain(|l| !l.trim().is_empty());
            let first = name == "sort_lines_number";
            let key = |l: &String| {
                let n = numbers_in(l);
                if first { n.first().copied() } else { n.last().copied() }.unwrap_or(f64::INFINITY)
            };
            v.sort_by(|x, y| key(x).partial_cmp(&key(y)).unwrap_or(std::cmp::Ordering::Equal));
            if flag(a, 0) {
                v.reverse();
            }
            ReplaceAll(join(v))
        }
        "sort_lines_reverse" => {
            let mut v = ls();
            while v.last().is_some_and(|l| l.trim().is_empty()) {
                v.pop();
            }
            v.reverse();
            ReplaceAll(join(v))
        }
        "commas_to_list" => ReplaceAll(join(all.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect())),
        "commas_to" => {
            let d = a.first().cloned().unwrap_or_else(|| " ".into());
            ReplaceAll(all.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(&d))
        }
        "lines_to_commas" => ReplaceAll(ls().iter().map(|s| s.trim()).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ")),
        "lines_to" => {
            let d = a.first().cloned().unwrap_or_else(|| ", ".into());
            ReplaceAll(ls().iter().map(|s| s.trim()).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(&d))
        }
        "remove_lines_with" | "remove_lines_without" | "keep_lines_with" | "keep_lines_without" => {
            let t = a.first().filter(|s| !s.is_empty()).ok_or("Text fehlt, z.B. /remove_lines_with(foo)")?.to_lowercase();
            let keep_match = name == "keep_lines_with" || name == "remove_lines_without";
            ReplaceAll(join(ls().into_iter().filter(|l| l.to_lowercase().contains(&t) == keep_match).collect()))
        }
        "remove_lines_empty" => ReplaceAll(join(ls().into_iter().filter(|l| !l.trim().is_empty()).collect())),
        "trim_each_whitespace" => ReplaceAll(join(ls().iter().map(|l| l.trim().to_string()).collect())),
        "remove_each_after" | "remove_each_before" => {
            let d = a.first().filter(|s| !s.is_empty()).ok_or("Trennzeichen fehlt")?.clone();
            let after = name == "remove_each_after";
            ReplaceAll(join(
                ls().iter()
                    .map(|l| match l.find(&d) {
                        Some(p) if after => l[..p].to_string(),
                        Some(p) => l[p + d.len()..].to_string(),
                        None => l.clone(),
                    })
                    .collect(),
            ))
        }
        "keep_between" | "remove_between" => {
            let s = a.first().filter(|s| !s.is_empty()).ok_or("Start-Zeichen fehlt")?.clone();
            let e = a.get(1).filter(|x| !x.is_empty()).cloned().unwrap_or_else(|| s.clone());
            let keep = name == "keep_between";
            ReplaceAll(join(ls().iter().map(|l| between(l, &s, &e, keep)).collect()))
        }
        "dedupe_lines" => {
            let last = arg(a, 0, "first").eq_ignore_ascii_case("last");
            let mut v = ls();
            if last {
                v.reverse();
            }
            let mut seen = std::collections::HashSet::new();
            let mut out: Vec<String> = v.into_iter().filter(|l| l.trim().is_empty() || seen.insert(l.trim().to_string())).collect();
            if last {
                out.reverse();
            }
            ReplaceAll(join(out))
        }
        "get_dupes" => {
            let d = count_dupes(ls().into_iter().map(|l| l.trim().to_string()));
            Insert(if d.is_empty() { "Keine doppelten Zeilen.".into() } else { format!("Doppelt:\n{}", d.join("\n")) })
        }
        "checked_to_bottom" => {
            let (mut un, ch): (Vec<String>, Vec<String>) = ls().into_iter().partition(|l| !is_checked(l));
            while un.last().is_some_and(|l| l.trim().is_empty()) {
                un.pop();
            }
            un.extend(ch);
            ReplaceAll(join(un))
        }
        "remove_checked" => ReplaceAll(join(ls().into_iter().filter(|l| !is_checked(l)).collect())),
        "regex_remove" | "regex_keep" | "regex_insert" => {
            let p = a.first().filter(|s| !s.is_empty()).ok_or("Muster fehlt")?;
            let re = regex::Regex::new(p).map_err(|e| format!("Ungültiges Muster: {e}"))?;
            let found: Vec<&str> = re.find_iter(all).map(|m| m.as_str()).collect();
            match name {
                "regex_remove" => ReplaceAll(re.replace_all(all, "").to_string()),
                "regex_keep" => ReplaceAll(found.join("\n")),
                _ => Insert(found.join(a.get(1).map(|s| s.as_str()).unwrap_or("\n"))),
            }
        }
        "todo" => Insert(format!("list: To-do {}\n# Muss heute\n\n# Sollte heute\n\n# Wäre schön\n", format_date(today, cx.date_format))),
        "bullet" => Insert(format!("# {}\n• Aufgabe\n○ Termin\n– Notiz\n\n# Gedanken\n", format_date(today, cx.date_format))),
        "sorry" => Insert("Es tut mir leid, dass …\nIch verstehe, dass es dich … hat.\nNächstes Mal werde ich …\nKann ich etwas tun, um es wiedergutzumachen?".into()),
        "reflect" => Insert(format!(
            "# Rückblick {}\nWas lief gut?\n\nWas war schwierig?\n\nWofür bin ich dankbar?\n\nWas mache ich morgen anders?\n",
            format_date(today, cx.date_format)
        )),
        "standup" => Insert("# Standup\nGestern:\n- \nHeute:\n- \nBlocker:\n- ".into()),
        "one_on_one" => Insert("# 1:1\nWie geht's?\n\nUpdates:\n- \nThemen:\n- \nFeedback:\n- \nNächste Schritte:\n- ".into()),
        n if n.starts_with("custom_template_") => {
            let i: usize = n.trim_start_matches("custom_template_").parse().unwrap_or(1);
            let t = cx.templates.get(i.saturating_sub(1)).cloned().unwrap_or_default();
            if t.trim().is_empty() {
                return Err(format!("Eigene Vorlage {i} ist leer – in den Einstellungen festlegen."));
            }
            Insert(t)
        }
        "csv_to_json" => {
            let rows: Vec<Vec<String>> = ls().iter().filter(|l| !l.trim().is_empty()).map(|l| split_args(l)).collect();
            let (head, body) = rows.split_first().ok_or("CSV leer")?;
            let arr: Vec<serde_json::Value> = body
                .iter()
                .map(|r| {
                    let mut m = serde_json::Map::new();
                    for (i, k) in head.iter().enumerate() {
                        let v = r.get(i).cloned().unwrap_or_default();
                        let jv = v.parse::<f64>().map(|n| serde_json::json!(n)).unwrap_or(serde_json::Value::String(v));
                        m.insert(k.clone(), jv);
                    }
                    serde_json::Value::Object(m)
                })
                .collect();
            ReplaceAll(pretty(&serde_json::Value::Array(arr)))
        }
        "json_sort" | "json_sort_array" => {
            let mut v = parse_json(all)?;
            let (key, rev) = if name == "json_sort" { (Some(arg(a, 0, "").to_string()), flag(a, 1)) } else { (None, flag(a, 0)) };
            let arr = v.as_array_mut().ok_or("Erwartet wird ein JSON-Array")?;
            let kf = |x: &serde_json::Value| -> serde_json::Value {
                match &key {
                    Some(k) => x.get(k).cloned().unwrap_or(serde_json::Value::Null),
                    None => x.clone(),
                }
            };
            arr.sort_by(|x, y| {
                let (a1, b1) = (kf(x), kf(y));
                match (a1.as_f64(), b1.as_f64()) {
                    (Some(p), Some(q)) => p.partial_cmp(&q).unwrap_or(std::cmp::Ordering::Equal),
                    _ => json_str(&a1).to_lowercase().cmp(&json_str(&b1).to_lowercase()),
                }
            });
            if rev {
                arr.reverse();
            }
            ReplaceAll(pretty(&v))
        }
        "json_filter" | "json_filter_out" => {
            let mut v = parse_json(all)?;
            let k = arg(a, 0, "").to_string();
            let val = arg(a, 1, "").to_string();
            let keep = name == "json_filter";
            v.as_array_mut()
                .ok_or("Erwartet wird ein JSON-Array")?
                .retain(|o| (o.get(&k).map(json_str).as_deref() == Some(val.as_str())) == keep);
            ReplaceAll(pretty(&v))
        }
        "json_add_key" | "json_set_key" | "json_append_key" | "json_prepend_key" | "json_remove_key" => {
            let mut v = parse_json(all)?;
            let k = arg(a, 0, "").to_string();
            let val = a.get(1).cloned().unwrap_or_default();
            for o in v.as_array_mut().ok_or("Erwartet wird ein JSON-Array")?.iter_mut() {
                if let Some(m) = o.as_object_mut() {
                    match name {
                        "json_add_key" => {
                            m.entry(k.clone()).or_insert_with(|| json_val(&val));
                        }
                        "json_set_key" => {
                            m.insert(k.clone(), json_val(&val));
                        }
                        "json_remove_key" => {
                            m.remove(&k);
                        }
                        "json_append_key" => {
                            let cur = m.get(&k).map(json_str).unwrap_or_default();
                            m.insert(k.clone(), serde_json::Value::String(cur + &val));
                        }
                        _ => {
                            let cur = m.get(&k).map(json_str).unwrap_or_default();
                            m.insert(k.clone(), serde_json::Value::String(val.clone() + &cur));
                        }
                    }
                }
            }
            ReplaceAll(pretty(&v))
        }
        "json_dedupe" => {
            let mut v = parse_json(all)?;
            let mut seen = std::collections::HashSet::new();
            v.as_array_mut().ok_or("Erwartet wird ein JSON-Array")?.retain(|o| seen.insert(o.to_string()));
            ReplaceAll(pretty(&v))
        }
        "json_get_dupes" => {
            let v = parse_json(all)?;
            let k = a.first().cloned().filter(|s| !s.is_empty());
            let arr = v.as_array().ok_or("Erwartet wird ein JSON-Array")?;
            let d = count_dupes(arr.iter().map(|o| match &k {
                Some(k) => o.get(k).map(json_str).unwrap_or_default(),
                None => o.to_string(),
            }));
            Insert(if d.is_empty() { "Keine Duplikate.".into() } else { d.join("\n") })
        }
        "json_get" => {
            let v = parse_json(all)?;
            let mut cur = &v;
            for part in arg(a, 0, "").split('.').filter(|p| !p.is_empty()) {
                cur = match part.parse::<usize>() {
                    Ok(i) if cur.is_array() => cur.get(i),
                    _ => cur.get(part),
                }
                .ok_or_else(|| format!("Pfad nicht gefunden: {part}"))?;
            }
            Insert(if cur.is_string() { json_str(cur) } else { pretty(cur) })
        }
        "json_set" => {
            let mut v = parse_json(all)?;
            let path: Vec<String> = arg(a, 0, "").split('.').filter(|p| !p.is_empty()).map(String::from).collect();
            if path.is_empty() {
                return Err("Pfad fehlt".into());
            }
            let val = json_val(&a.get(1).cloned().unwrap_or_default());
            set_path(&mut v, &path, val)?;
            ReplaceAll(pretty(&v))
        }
        "json_format" => {
            let v = parse_json(all)?;
            ReplaceAll(match arg(a, 0, "pretty").to_lowercase().as_str() {
                "compact" | "minified" | "minify" => v.to_string(),
                _ => pretty(&v),
            })
        }
        "loan" => {
            let (p, r, y) = (num(a, 0, 10000.0), num(a, 1, 5.0), num(a, 2, 5.0));
            let m = payment(p, r, y);
            let total = m * y * 12.0;
            let mut s = format!(
                "Kredit {} zu {}% über {} Jahre\nMonatliche Rate: {}\nGesamtzahlung: {}\nZinsen gesamt: {}\n\nJahr | Zinsen | Tilgung | Restschuld",
                money(p), fmt_num(r), fmt_num(y), money(m), money(total), money(total - p)
            );
            let mut bal = p;
            let mr = r / 100.0 / 12.0;
            for yr in 1..=(y.ceil() as i32) {
                let (mut int, mut prin) = (0.0, 0.0);
                for _ in 0..12 {
                    if bal <= 0.0 {
                        break;
                    }
                    let i = bal * mr;
                    let pr = (m - i).min(bal);
                    int += i;
                    prin += pr;
                    bal -= pr;
                }
                s += &format!("\n{yr} | {} | {} | {}", money(int), money(prin), money(bal.max(0.0)));
            }
            Insert(s)
        }
        "mortgage" => {
            let (price, down, r, y) = (num(a, 0, 400000.0), num(a, 1, 20.0), num(a, 2, 4.0), num(a, 3, 25.0));
            let p = price * (1.0 - down / 100.0);
            let m = payment(p, r, y);
            Insert(format!(
                "Hypothek\nKaufpreis: {}\nAnzahlung ({}%): {}\nDarlehen: {}\nMonatliche Rate: {}\nZinsen gesamt: {}\nGesamtkosten: {}",
                money(price), fmt_num(down), money(price - p), money(p), money(m), money(m * y * 12.0 - p), money(m * y * 12.0 + price - p)
            ))
        }
        "investment" => {
            let (init, monthly, r, y) = (num(a, 0, 1000.0), num(a, 1, 100.0), num(a, 2, 7.0), num(a, 3, 10.0));
            let (tax, infl) = (num(a, 4, 0.0), num(a, 5, 0.0));
            let mr = r / 100.0 / 12.0;
            let mut bal = init;
            let mut table = String::from("Jahr | Eingezahlt | Wert");
            for yr in 1..=(y as i32) {
                for _ in 0..12 {
                    bal = bal * (1.0 + mr) + monthly;
                }
                table += &format!("\n{yr} | {} | {}", money(init + monthly * 12.0 * yr as f64), money(bal));
            }
            let contrib = init + monthly * 12.0 * y;
            let gain = bal - contrib;
            let after_tax = bal - gain.max(0.0) * tax / 100.0;
            let real = after_tax / (1.0 + infl / 100.0).powf(y);
            Insert(format!(
                "Anlage über {} Jahre bei {}%\nEingezahlt: {}\nEndwert: {}\nGewinn: {}\nNach Steuern ({}%): {}\nInflationsbereinigt ({}%): {}\n\n{table}",
                fmt_num(y), fmt_num(r), money(contrib), money(bal), money(gain), fmt_num(tax), money(after_tax), fmt_num(infl), money(real)
            ))
        }
        "fire_amount" => {
            let (pf, swr) = (num(a, 0, 1000000.0), num(a, 1, 4.0));
            let y = pf * swr / 100.0;
            Insert(format!("Vermögen {} bei {}% Entnahme:\nPro Jahr: {}\nPro Monat: {}", money(pf), fmt_num(swr), money(y), money(y / 12.0)))
        }
        "fire_plan" => {
            let (exp, cur, save, r) = (num(a, 0, 40000.0), num(a, 1, 0.0), num(a, 2, 20000.0), num(a, 3, 7.0));
            let swr = num(a, 4, 4.0);
            let target = exp / (swr / 100.0);
            let mut bal = cur;
            let mut years = 0;
            while bal < target && years < 100 {
                bal = bal * (1.0 + r / 100.0) + save;
                years += 1;
            }
            let ys = if years >= 100 { "100+".to_string() } else { years.to_string() };
            Insert(format!("FIRE-Plan\nZiel ({}%-Regel): {}\nJahre bis zum Ziel: {ys}\nVermögen dann: {}", fmt_num(swr), money(target), money(bal)))
        }
        "pv" => {
            let (fv, r, y) = (num(a, 0, 10000.0), num(a, 1, 5.0), num(a, 2, 10.0));
            Insert(format!("Barwert: {}", money(fv / (1.0 + r / 100.0).powf(y))))
        }
        "fv_simple" => {
            let (pv, r, y) = (num(a, 0, 10000.0), num(a, 1, 5.0), num(a, 2, 10.0));
            Insert(format!("Zukunftswert: {}", money(pv * (1.0 + r / 100.0).powf(y))))
        }
        "fv" => {
            let (r, n, pmt, pv) = (num(a, 0, 0.5) / 100.0, num(a, 1, 12.0), num(a, 2, 0.0), num(a, 3, 0.0));
            let f = if r == 0.0 { -(pv + pmt * n) } else { -(pv * (1.0 + r).powf(n) + pmt * ((1.0 + r).powf(n) - 1.0) / r) };
            Insert(format!("FV: {}", money(f)))
        }
        "pmt" => {
            let (r, n, pv) = (num(a, 0, 0.5) / 100.0, num(a, 1, 12.0), num(a, 2, 1000.0));
            let p = if r == 0.0 { -pv / n } else { -pv * r / (1.0 - (1.0 + r).powf(-n)) };
            Insert(format!("PMT: {}", money(p)))
        }
        "npv" => {
            let r = num(a, 0, 10.0) / 100.0;
            let cf = numbers_in(line);
            let v: f64 = cf.iter().enumerate().map(|(i, c)| c / (1.0 + r).powi(i as i32 + 1)).sum();
            ReplaceLine(format!("{line} → NPV: {}", money(v)))
        }
        "irr" => {
            let cf = numbers_in(line);
            if cf.len() < 2 {
                return Err("Mindestens zwei Zahlungen in der Zeile nötig".into());
            }
            let npv = |r: f64| cf.iter().enumerate().map(|(i, c)| c / (1.0 + r).powi(i as i32)).sum::<f64>();
            let (mut lo, mut hi) = (-0.99, 10.0);
            if npv(lo).signum() == npv(hi).signum() {
                return Err("IRR nicht bestimmbar".into());
            }
            for _ in 0..200 {
                let mid = (lo + hi) / 2.0;
                if npv(lo).signum() == npv(mid).signum() {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            ReplaceLine(format!("{line} → IRR: {}%", r2((lo + hi) / 2.0 * 100.0)))
        }
        "tax" => {
            let (inc, r) = (num(a, 0, 50000.0), num(a, 1, 30.0));
            Insert(format!("Einkommen: {}\nSteuer ({}%): {}\nNetto: {}", money(inc), fmt_num(r), money(inc * r / 100.0), money(inc * (1.0 - r / 100.0))))
        }
        "growth" => {
            let n = numbers_in(all);
            if n.len() < 2 {
                return Err("Mindestens zwei Zahlen in der Notiz nötig".into());
            }
            let mut s = String::from("Wachstum:");
            for w in n.windows(2) {
                let g = if w[0] == 0.0 { f64::NAN } else { (w[1] - w[0]) / w[0].abs() * 100.0 };
                s += &format!("\n{} → {}: {}{}%", fmt_num(w[0]), fmt_num(w[1]), if g >= 0.0 { "+" } else { "" }, r2(g));
            }
            let total = (n[n.len() - 1] - n[0]) / n[0].abs() * 100.0;
            let cagr = ((n[n.len() - 1] / n[0]).powf(1.0 / (n.len() - 1) as f64) - 1.0) * 100.0;
            s += &format!("\nGesamt: {}%\nØ pro Periode (CAGR): {}%", r2(total), r2(cagr));
            Insert(s)
        }
        "forecast" => {
            let n = numbers_in(all);
            if n.len() < 2 {
                return Err("Mindestens zwei Zahlen in der Notiz nötig".into());
            }
            let periods = num(a, 0, 3.0).max(1.0) as usize;
            let k = n.len() as f64;
            let mx = (k - 1.0) / 2.0;
            let my = n.iter().sum::<f64>() / k;
            let (mut sxy, mut sxx) = (0.0, 0.0);
            for (i, y) in n.iter().enumerate() {
                sxy += (i as f64 - mx) * (y - my);
                sxx += (i as f64 - mx).powi(2);
            }
            let slope = sxy / sxx;
            let icpt = my - slope * mx;
            let resid: f64 = n.iter().enumerate().map(|(i, y)| (y - (icpt + slope * i as f64)).powi(2)).sum();
            let sd = (resid / (k - 2.0).max(1.0)).sqrt();
            let mut s = format!("Prognose (Trend {}{} pro Periode):", if slope >= 0.0 { "+" } else { "" }, r2(slope));
            for p in 0..periods {
                let x = k + p as f64;
                s += &format!("\nPeriode {}: {} (± {})", p + 1 + n.len(), r2(icpt + slope * x), r2(sd));
            }
            Insert(s)
        }
        "ab_test" => {
            let (na, ca, nb, cb) = (num(a, 0, 1000.0), num(a, 1, 50.0), num(a, 2, 1000.0), num(a, 3, 60.0));
            let (pa, pb) = (ca / na, cb / nb);
            let p = (ca + cb) / (na + nb);
            let se = (p * (1.0 - p) * (1.0 / na + 1.0 / nb)).sqrt();
            let z = if se == 0.0 { 0.0 } else { (pb - pa) / se };
            let pval = 2.0 * (1.0 - normal_cdf(z.abs()));
            let lift = if pa == 0.0 { 0.0 } else { (pb - pa) / pa * 100.0 };
            Insert(format!(
                "A/B-Test\nA: {}% ({} / {})\nB: {}% ({} / {})\nLift: {}%\nz = {}\np = {}\n{}",
                r2(pa * 100.0), fmt_num(ca), fmt_num(na), r2(pb * 100.0), fmt_num(cb), fmt_num(nb), r2(lift),
                fmt_num((z * 1000.0).round() / 1000.0),
                fmt_num((pval * 10000.0).round() / 10000.0),
                if pval < 0.05 { "Signifikant (95%)" } else { "Nicht signifikant (95%)" }
            ))
        }
        "sample_size" => {
            let (base, mde) = (num(a, 0, 5.0) / 100.0, num(a, 1, 20.0) / 100.0);
            let p2 = base * (1.0 + mde);
            let (za, zb) = (1.959964, 0.841621);
            let pbar = (base + p2) / 2.0;
            let n = (za * (2.0 * pbar * (1.0 - pbar)).sqrt() + zb * (base * (1.0 - base) + p2 * (1.0 - p2)).sqrt()).powi(2) / (p2 - base).powi(2);
            Insert(format!(
                "Stichprobengröße (95% Konfidenz, 80% Power)\nBasisrate: {}%\nMinimaler Effekt: {}% relativ\nPro Variante: {}\nGesamt: {}",
                fmt_num(base * 100.0), fmt_num(mde * 100.0), fmt_num(n.ceil()), fmt_num(n.ceil() * 2.0)
            ))
        }
        "cac" => Insert("math\nmarketingkosten: 5000\nvertriebskosten: 3000\nneue kunden: 40\nCAC: (marketingkosten + vertriebskosten) / neue kunden =".into()),
        "ltv" => Insert("math\numsatz pro monat: 30\nbruttomarge: 0.8\nchurn pro monat: 0.05\nLTV: umsatz pro monat * bruttomarge / churn pro monat =".into()),
        "arpu" => Insert("math\numsatz: 12000\nnutzer: 800\nARPU: umsatz / nutzer =".into()),
        "arppu" => Insert("math\numsatz: 12000\nzahlende nutzer: 150\nARPPU: umsatz / zahlende nutzer =".into()),
        "runway" => Insert("math\nkontostand: 250000\nausgaben pro monat: 30000\neinnahmen pro monat: 10000\nrunway monate: kontostand / (ausgaben pro monat - einnahmen pro monat) =".into()),
        "retention_churn" => Insert("math\nkunden am anfang: 1000\nneue kunden: 120\nkunden am ende: 1030\nverlorene: kunden am anfang + neue kunden - kunden am ende =\nchurn rate: verlorene / kunden am anfang * 100 =\nretention rate: 100 - churn rate =".into()),
        "saas_pricing" => Insert("math\nkosten pro nutzer: 4\nzielmarge: 0.75\nmindestpreis: kosten pro nutzer / (1 - zielmarge) =\nbasic: mindestpreis =\npro: mindestpreis * 2.5 =\nteam: mindestpreis * 6 =".into()),
        _ => return Err(format!("Unbekannter Befehl: /{name}")),
    })
}

fn between(l: &str, s: &str, e: &str, keep: bool) -> String {
    let mut parts = vec![];
    let mut out = String::new();
    let mut rest = l;
    while let Some(p) = rest.find(s) {
        let after = &rest[p + s.len()..];
        if let Some(q) = after.find(e) {
            parts.push(after[..q].to_string());
            out.push_str(&rest[..p]);
            rest = &after[q + e.len()..];
        } else {
            break;
        }
    }
    out.push_str(rest);
    if keep {
        if parts.is_empty() { l.to_string() } else { parts.join(" ") }
    } else {
        out
    }
}

fn set_path(v: &mut serde_json::Value, path: &[String], val: serde_json::Value) -> Result<(), String> {
    let (head, tail) = path.split_first().ok_or("Pfad fehlt")?;
    if let Some(arr) = v.as_array_mut() {
        let i: usize = head.parse().map_err(|_| "Index erwartet")?;
        let slot = arr.get_mut(i).ok_or("Index außerhalb")?;
        if tail.is_empty() {
            *slot = val;
            return Ok(());
        }
        return set_path(slot, tail, val);
    }
    if !v.is_object() {
        *v = serde_json::json!({});
    }
    let m = v.as_object_mut().unwrap();
    if tail.is_empty() {
        m.insert(head.clone(), val);
        return Ok(());
    }
    let child = m.entry(head.clone()).or_insert_with(|| serde_json::json!({}));
    set_path(child, tail, val)
}

fn normal_cdf(x: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.2316419 * x.abs());
    let d = 0.3989423 * (-x * x / 2.0).exp();
    let p = d * t * (0.3193815 + t * (-0.3565638 + t * (1.781478 + t * (-1.821256 + t * 1.330274))));
    if x >= 0.0 { 1.0 - p } else { p }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cx<'a>(line: &'a str, text: &'a str) -> Ctx<'a> {
        Ctx { line_before: line, text, date_format: "yyyy-mm-dd", templates: &[] }
    }
    #[test]
    fn detect_and_run() {
        let (before, name, args) = detect("hello world /uppercase_line").unwrap();
        assert_eq!((before.as_str(), name.as_str(), args.len()), ("hello world", "uppercase_line", 0));
        match run(&name, &args, &cx(&before, "")).unwrap() {
            Outcome::ReplaceLine(s) => assert_eq!(s, "HELLO WORLD"),
            _ => panic!(),
        }
        let (_, name, args) = detect("/roll(4d6)").unwrap();
        assert_eq!(name, "roll");
        assert_eq!(args, vec!["4d6".to_string()]);
        let (_, _, args) = detect("/lines_to(; )").unwrap();
        assert_eq!(args, vec!["; ".to_string()]);
        assert!(detect("a/b").is_none());
        match run("sort_lines_alpha", &[], &cx("", "b\na\nc")).unwrap() {
            Outcome::ReplaceAll(s) => assert_eq!(s, "a\nb\nc"),
            _ => panic!(),
        }
        match run("remove_checked", &[], &cx("", "- [x] a\n- [ ] b")).unwrap() {
            Outcome::ReplaceAll(s) => assert_eq!(s, "- [ ] b"),
            _ => panic!(),
        }
    }
    #[test]
    fn timer_grammar() {
        use crate::timer::{parse, Command, Kind};
        match parse("timer 3:30").unwrap().unwrap() {
            Command::Start(t) => assert_eq!(t.kind, Kind::Countdown { total: std::time::Duration::from_secs(210) }),
            _ => panic!(),
        }
        assert!(matches!(parse("timer p"), Some(Ok(Command::PauseResume))));
        assert!(matches!(parse("timer 1 2 3"), Some(Err(_))));
        assert!(parse("timers are fun").is_none());
    }
}
