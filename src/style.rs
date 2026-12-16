//! Turns note text into coloured, formatted text for the editor.

use crate::theme::Theme;
use eframe::egui::{
    text::{LayoutJob, TextFormat},
    Color32, FontFamily, FontId, Stroke,
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Keyword {
    None,
    Math,
    Sum,
    Avg,
    Count,
    List,
    Code,
    Paste,
    Timer,
}

/// Keywords are read from the first line ("Activate features by typing a keyword in the first line").
pub fn keyword_of(text: &str) -> (Keyword, String) {
    let first = text.split('\n').next().unwrap_or("").trim();
    let lower = first.to_lowercase();
    let word: String = lower.chars().take_while(|c| c.is_alphanumeric()).collect();
    let rest = first[word.len().min(first.len())..].trim_start_matches(':').trim().to_string();
    let ok_tail = |kw: &str| lower == kw || lower.starts_with(&format!("{kw}:")) || lower.starts_with(&format!("{kw} "));
    let k = match word.as_str() {
        "math" | "calc" | "convert" if ok_tail(&word) => Keyword::Math,
        "sum" if ok_tail("sum") => Keyword::Sum,
        "avg" | "average" if ok_tail(&word) => Keyword::Avg,
        "count" if ok_tail("count") => Keyword::Count,
        "list" if ok_tail("list") => Keyword::List,
        "code" if ok_tail("code") => Keyword::Code,
        "paste" if lower == "paste" || lower.starts_with("paste(") => Keyword::Paste,
        _ => Keyword::None,
    };
    (k, rest)
}

pub struct StyleCtx<'a> {
    pub theme: &'a Theme,
    pub size: f32,
    pub keyword: Keyword,
    pub code_lang: String,
    /// per line: number of leading chars that name a defined variable (math)
    pub var_lens: Vec<usize>,
    pub detect_links: bool,
}

pub fn checkbox_prefix(line: &str) -> Option<(usize, bool)> {
    // returns (prefix length in chars, checked)
    let indent = line.chars().take_while(|c| *c == ' ' || *c == '\t').count();
    let t: String = line.chars().skip(indent).collect();
    if t.starts_with("- [ ] ") || t == "- [ ]" {
        Some((indent + 6.min(t.chars().count()), false))
    } else if t.starts_with("- [x] ") || t.starts_with("- [X] ") || t == "- [x]" || t == "- [X]" {
        Some((indent + 6.min(t.chars().count()), true))
    } else {
        None
    }
}

pub fn find_urls(line: &str) -> Vec<(usize, usize)> {
    // char ranges of http(s)/www links
    let mut out = vec![];
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let rest: String = chars[i..].iter().take(8).collect();
        let starts = rest.starts_with("https://") || rest.starts_with("http://") || rest.starts_with("www.");
        let boundary = i == 0 || chars[i - 1].is_whitespace() || "([<\"'".contains(chars[i - 1]);
        if starts && boundary {
            let st = i;
            while i < chars.len() && !chars[i].is_whitespace() && !"\"'<>".contains(chars[i]) {
                i += 1;
            }
            let mut end = i;
            while end > st && ".,;:!?)".contains(chars[end - 1]) {
                end -= 1;
            }
            out.push((st, end));
        } else {
            i += 1;
        }
    }
    out
}

const CODE_KEYWORDS: &[&str] = &[
    "fn", "let", "mut", "pub", "use", "struct", "enum", "impl", "trait", "match", "if", "else", "for", "while", "loop", "return",
    "break", "continue", "in", "def", "class", "import", "from", "as", "with", "try", "except", "finally", "raise", "lambda", "yield",
    "function", "const", "var", "new", "this", "self", "Self", "async", "await", "export", "default", "switch", "case", "public",
    "private", "protected", "static", "void", "int", "float", "double", "bool", "boolean", "string", "char", "true", "false", "null",
    "None", "True", "False", "nil", "func", "package", "interface", "type", "extends", "implements", "select", "where", "and", "or",
    "not", "elif", "do", "then", "end", "local", "echo", "SELECT", "FROM", "WHERE", "INSERT", "UPDATE", "DELETE", "JOIN",
];

fn push(job: &mut LayoutJob, s: &str, f: TextFormat) {
    if !s.is_empty() {
        job.append(s, 0.0, f);
    }
}

pub fn layout_job(text: &str, cx: &StyleCtx, wrap: f32) -> LayoutJob {
    let t = cx.theme;
    // default note font of the original is Menlo (monospace); egui's Hack is Menlo's close sibling
    let font = FontId::new(cx.size, FontFamily::Monospace);
    let mono = FontId::new(cx.size, FontFamily::Monospace);
    let base = TextFormat { font_id: font.clone(), color: t.type_main(), ..Default::default() };
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap;
    let lines: Vec<&str> = text.split('\n').collect();
    let mut in_fence = false;
    for (li, line) in lines.iter().enumerate() {
        let nl = if li + 1 < lines.len() { "\n" } else { "" };
        // keyword line
        if li == 0 && cx.keyword != Keyword::None {
            let kw_len = line.find([':', ' ']).unwrap_or(line.len());
            push(&mut job, &line[..kw_len], TextFormat { color: t.accent1(), ..base.clone() });
            push(&mut job, &line[kw_len..], TextFormat { color: t.type_subtle(), ..base.clone() });
            push(&mut job, nl, base.clone());
            continue;
        }
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            push(&mut job, line, TextFormat { font_id: mono.clone(), color: t.type_light(), ..base.clone() });
            push(&mut job, nl, base.clone());
            continue;
        }
        if in_fence || cx.keyword == Keyword::Code {
            code_line(&mut job, line, &mono, t);
            push(&mut job, nl, base.clone());
            continue;
        }
        // headers
        let hashes = trimmed.chars().take_while(|c| *c == '#').count();
        if hashes > 0 && hashes <= 6 && trimmed.chars().nth(hashes) == Some(' ') {
            let scale = match hashes {
                1 => 1.35,
                2 => 1.2,
                _ => 1.1,
            };
            let hf = TextFormat { font_id: FontId::new(cx.size * scale, FontFamily::Monospace), color: t.type_subtle(), ..base.clone() };
            let split = line.len() - trimmed.len() + hashes + 1;
            push(&mut job, &line[..split], TextFormat { color: t.type_light(), ..hf.clone() });
            inline(&mut job, &line[split..], &hf, cx);
            push(&mut job, nl, base.clone());
            continue;
        }
        // checklist items
        if let Some((plen, checked)) = checkbox_prefix(line) {
            let byte = line.char_indices().nth(plen).map(|(b, _)| b).unwrap_or(line.len());
            // the prefix is hidden; a real checkbox is painted on top of it
            push(&mut job, &line[..byte], TextFormat { color: Color32::TRANSPARENT, font_id: FontId::new(cx.size * 0.55, FontFamily::Monospace), valign: eframe::egui::Align::Center, ..base.clone() });
            let f = if checked {
                TextFormat { color: t.type_light(), strikethrough: Stroke::new(1.0, t.type_light()), ..base.clone() }
            } else {
                base.clone()
            };
            inline(&mut job, &line[byte..], &f, cx);
            push(&mut job, nl, base.clone());
            continue;
        }
        // math variable names
        if cx.keyword == Keyword::Math {
            let vl = cx.var_lens.get(li).copied().unwrap_or(0);
            if vl > 0 {
                let byte = line.char_indices().nth(vl).map(|(b, _)| b).unwrap_or(line.len());
                let lead = line.len() - line.trim_start().len();
                push(&mut job, &line[..lead], base.clone());
                push(&mut job, &line[lead..byte.max(lead)], TextFormat { color: t.accent2(), ..base.clone() });
                push(&mut job, &line[byte.max(lead)..], base.clone());
                push(&mut job, nl, base.clone());
                continue;
            }
        }
        // bullets
        if trimmed.starts_with("- ") || trimmed.starts_with("• ") || trimmed.starts_with("* ") {
            let lead = line.len() - trimmed.len();
            let bl = lead + trimmed.chars().next().map(|c| c.len_utf8()).unwrap_or(1);
            push(&mut job, &line[..bl], TextFormat { color: t.accent1(), ..base.clone() });
            inline(&mut job, &line[bl..], &base, cx);
            push(&mut job, nl, base.clone());
            continue;
        }
        inline(&mut job, line, &base, cx);
        push(&mut job, nl, base.clone());
    }
    job
}

/// **bold**, `code` and links inside a line.
fn inline(job: &mut LayoutJob, s: &str, f: &TextFormat, cx: &StyleCtx) {
    let t = cx.theme;
    let urls = if cx.detect_links { find_urls(s) } else { vec![] };
    let chars: Vec<(usize, char)> = s.char_indices().collect();
    let byte_at = |ci: usize| chars.get(ci).map(|(b, _)| *b).unwrap_or(s.len());
    let mut i = 0; // char index
    let mut run_start = 0;
    let mut bold = false;
    let mut code = false;
    let fmt = |bold: bool, code: bool| -> TextFormat {
        if code {
            TextFormat {
                font_id: FontId::new(f.font_id.size * 0.92, FontFamily::Monospace),
                color: t.accent4(),
                background: t.background_fade(),
                ..f.clone()
            }
        } else if bold {
            TextFormat { color: t.type_subtle_plus(), ..f.clone() }
        } else {
            f.clone()
        }
    };
    while i < chars.len() {
        if let Some(&(us, ue)) = urls.iter().find(|(a, _)| *a == i) {
            push(job, &s[byte_at(run_start)..byte_at(i)], fmt(bold, code));
            push(
                job,
                &s[byte_at(us)..byte_at(ue)],
                TextFormat { color: t.accent5(), underline: Stroke::new(1.0, t.accent5()), ..f.clone() },
            );
            i = ue;
            run_start = i;
            continue;
        }
        let c = chars[i].1;
        let next = chars.get(i + 1).map(|x| x.1);
        if !code && c == '*' && next == Some('*') {
            push(job, &s[byte_at(run_start)..byte_at(i)], fmt(bold, code));
            push(job, "**", TextFormat { color: t.type_superlight(), ..f.clone() });
            bold = !bold;
            i += 2;
            run_start = i;
            continue;
        }
        if c == '`' {
            push(job, &s[byte_at(run_start)..byte_at(i)], fmt(bold, code));
            push(job, "`", TextFormat { color: t.type_superlight(), ..f.clone() });
            code = !code;
            i += 1;
            run_start = i;
            continue;
        }
        i += 1;
    }
    push(job, &s[byte_at(run_start)..], fmt(bold, code));
}

fn code_line(job: &mut LayoutJob, line: &str, mono: &FontId, t: &Theme) {
    let base = TextFormat { font_id: mono.clone(), color: t.type_main(), ..Default::default() };
    let trimmed = line.trim_start();
    if trimmed.starts_with("//") || trimmed.starts_with('#') || trimmed.starts_with("--") {
        push(job, line, TextFormat { color: t.type_light(), ..base });
        return;
    }
    let chars: Vec<(usize, char)> = line.char_indices().collect();
    let byte_at = |ci: usize| chars.get(ci).map(|(b, _)| *b).unwrap_or(line.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i].1;
        let st = i;
        if c == '"' || c == '\'' || c == '`' {
            i += 1;
            while i < chars.len() && chars[i].1 != c {
                if chars[i].1 == '\\' {
                    i += 1;
                }
                i += 1;
            }
            i = (i + 1).min(chars.len());
            push(job, &line[byte_at(st)..byte_at(i)], TextFormat { color: t.accent3(), ..base.clone() });
        } else if c.is_ascii_digit() {
            while i < chars.len() && (chars[i].1.is_ascii_alphanumeric() || chars[i].1 == '.') {
                i += 1;
            }
            push(job, &line[byte_at(st)..byte_at(i)], TextFormat { color: t.accent4(), ..base.clone() });
        } else if c.is_alphabetic() || c == '_' {
            while i < chars.len() && (chars[i].1.is_alphanumeric() || chars[i].1 == '_') {
                i += 1;
            }
            let w = &line[byte_at(st)..byte_at(i)];
            let is_call = chars.get(i).map(|x| x.1) == Some('(');
            let color = if CODE_KEYWORDS.contains(&w) {
                t.accent2()
            } else if is_call {
                t.accent1()
            } else if w.chars().next().is_some_and(|c| c.is_uppercase()) {
                t.accent5()
            } else {
                t.type_main()
            };
            push(job, w, TextFormat { color, ..base.clone() });
        } else if c == '/' && chars.get(i + 1).map(|x| x.1) == Some('/') {
            push(job, &line[byte_at(st)..], TextFormat { color: t.type_light(), ..base.clone() });
            return;
        } else {
            i += 1;
            push(job, &line[byte_at(st)..byte_at(i)], TextFormat { color: t.type_subtle(), ..base.clone() });
        }
    }
}
