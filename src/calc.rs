//! The "math", "sum", "avg" and "count" keywords.
//! Rules come from the original's help texts and parser regexes (see MECHANICS.md);
//! the evaluator itself is written from scratch.

use std::collections::HashMap;

// ---------------------------------------------------------------- numbers

/// Reads a number that may use "," or "." as decimal mark and "," as thousands mark.
/// "4,25" -> 4.25, "1,000" -> 1000, "23,75" -> 23.75, "1,234.5" -> 1234.5
fn parse_number_str(s: &str) -> Option<f64> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    let has_dot = s.contains('.');
    let commas: Vec<&str> = s.split(',').collect();
    let cleaned = if commas.len() > 1 {
        if has_dot {
            s.replace(',', "")
        } else if commas.len() == 2 && commas[1].len() != 3 {
            s.replace(',', ".")
        } else {
            s.replace(',', "")
        }
    } else {
        s.to_string()
    };
    cleaned.parse::<f64>().ok()
}

/// Every number in a text (used by "sum" and "avg"). Numbers glued to letters are skipped.
pub fn numbers_in(text: &str) -> Vec<f64> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = vec![];
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let starts = c.is_ascii_digit() || (c == '.' && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit()));
        if starts {
            let prev = if i > 0 { Some(chars[i - 1]) } else { None };
            if prev.is_some_and(|p| p.is_alphabetic() || p == '_') {
                while i < chars.len() && (chars[i].is_alphanumeric()) {
                    i += 1;
                }
                continue;
            }
            let neg = prev == Some('-') && (i < 2 || !chars[i - 2].is_alphanumeric());
            let neg = neg || (prev.is_some_and(|p| "$€£¥".contains(p)) && i >= 2 && chars[i - 2] == '-');
            let start = i;
            while i < chars.len() {
                let d = chars[i];
                if d.is_ascii_digit() {
                    i += 1;
                } else if (d == '.' || d == ',') && chars.get(i + 1).is_some_and(|n| n.is_ascii_digit()) {
                    i += 1;
                } else {
                    break;
                }
            }
            let raw: String = chars[start..i].iter().collect();
            if chars.get(i).is_some_and(|n| n.is_alphabetic()) && !is_unit_suffix(&chars[i..]) {
                // e.g. "3rd" or "4k" - glued text, skip
                while i < chars.len() && chars[i].is_alphanumeric() {
                    i += 1;
                }
                continue;
            }
            if let Some(v) = parse_number_str(&raw) {
                out.push(if neg { -v } else { v });
            }
        } else {
            i += 1;
        }
    }
    out
}

fn is_unit_suffix(rest: &[char]) -> bool {
    let w: String = rest.iter().take_while(|c| c.is_alphabetic()).collect();
    matches!(w.to_lowercase().as_str(), "k" | "m" | "kg" | "g" | "km" | "cm" | "mm" | "h" | "min" | "s" | "x")
}

pub fn fmt_num(v: f64) -> String {
    if !v.is_finite() {
        return "∞".into();
    }
    let rounded = (v * 1e10).round() / 1e10;
    let abs = rounded.abs();
    let mut s = if abs != 0.0 && (abs >= 1e15 || abs < 1e-6) {
        format!("{rounded:e}")
    } else if rounded.fract() == 0.0 {
        format!("{rounded:.0}")
    } else {
        let s = format!("{rounded:.6}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    };
    // thousands separators on the integer part
    if !s.contains('e') {
        let (int, frac) = match s.find('.') {
            Some(p) => (s[..p].to_string(), s[p..].to_string()),
            None => (s.clone(), String::new()),
        };
        let neg = int.starts_with('-');
        let digits = int.trim_start_matches('-');
        if digits.len() > 3 {
            let mut g = String::new();
            for (i, ch) in digits.chars().enumerate() {
                if i > 0 && (digits.len() - i) % 3 == 0 {
                    g.push(',');
                }
                g.push(ch);
            }
            s = format!("{}{}{}", if neg { "-" } else { "" }, g, frac);
        }
    }
    s
}

pub fn fmt_money(v: f64, code: &str) -> String {
    let sym = match code {
        "USD" | "CAD" | "AUD" | "NZD" | "MXN" => "$",
        "EUR" => "€",
        "GBP" => "£",
        "JPY" | "CNY" => "¥",
        _ => "",
    };
    let digits = if code == "BTC" || code == "ETH" { 6 } else { 2 };
    let r = format!("{:.*}", digits, v);
    let n: f64 = r.parse().unwrap_or(v);
    let body = fmt_num(n);
    let body = if digits == 2 && body.contains('.') && body.split('.').nth(1).map(|f| f.len()) == Some(1) {
        format!("{body}0")
    } else {
        body
    };
    if sym.is_empty() {
        format!("{body} {code}")
    } else {
        format!("{sym}{body} {code}")
    }
}

// ---------------------------------------------------------------- expression parser

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(f64),
    Op(char),
    LParen,
    RParen,
    Func(String),
    Percent,
}

fn tokenize(src: &str) -> Result<Vec<Tok>, String> {
    let chars: Vec<char> = src.chars().collect();
    let mut toks = vec![];
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() || "$€£¥".contains(c) {
            i += 1;
        } else if c.is_ascii_digit() || (c == '.' && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit())) {
            let st = i;
            while i < chars.len() {
                let d = chars[i];
                if d.is_ascii_digit() || ((d == '.' || d == ',') && chars.get(i + 1).is_some_and(|n| n.is_ascii_digit())) {
                    i += 1;
                } else {
                    break;
                }
            }
            let raw: String = chars[st..i].iter().collect();
            let mut v = parse_number_str(&raw).ok_or("Zahl?")?;
            // k / m suffix (1.5k)
            if let Some(&s) = chars.get(i) {
                let next_alpha = chars.get(i + 1).is_some_and(|n| n.is_alphabetic());
                if !next_alpha && (s == 'k' || s == 'K') {
                    v *= 1e3;
                    i += 1;
                }
            }
            toks.push(Tok::Num(v));
        } else if c.is_alphabetic() || c == '_' {
            let st = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let w: String = chars[st..i].iter().collect::<String>().to_lowercase();
            match w.as_str() {
                "pi" => toks.push(Tok::Num(std::f64::consts::PI)),
                "e" if toks.last().is_none_or(|t| matches!(t, Tok::Op(_) | Tok::LParen)) => {
                    toks.push(Tok::Num(std::f64::consts::E))
                }
                "x" | "times" | "mal" => toks.push(Tok::Op('*')),
                "plus" => toks.push(Tok::Op('+')),
                "minus" => toks.push(Tok::Op('-')),
                "of" | "von" => toks.push(Tok::Op('*')),
                "sqrt" | "sin" | "cos" | "tan" | "asin" | "acos" | "atan" | "log" | "ln" | "abs" | "round" | "floor"
                | "ceil" | "exp" => toks.push(Tok::Func(w)),
                _ => {} // free text like "for apples" is ignored
            }
        } else if "+-*/^×÷−".contains(c) {
            let op = match c {
                '×' => '*',
                '÷' => '/',
                '−' => '-',
                o => o,
            };
            toks.push(Tok::Op(op));
            i += 1;
        } else if c == '%' {
            toks.push(Tok::Percent);
            i += 1;
        } else if c == '(' {
            toks.push(Tok::LParen);
            i += 1;
        } else if c == ')' {
            toks.push(Tok::RParen);
            i += 1;
        } else {
            i += 1;
        }
    }
    // implicit multiplication: "2(3)" or "(2)(3)" or number followed by number (ignored text in between) -> add
    let mut out: Vec<Tok> = vec![];
    for t in toks {
        if let Some(prev) = out.last() {
            let prev_val = matches!(prev, Tok::Num(_) | Tok::RParen | Tok::Percent);
            match &t {
                Tok::LParen | Tok::Func(_) if prev_val => out.push(Tok::Op('*')),
                Tok::Num(_) if prev_val => out.push(Tok::Op('+')),
                _ => {}
            }
        }
        out.push(t);
    }
    Ok(out)
}

struct Parser {
    t: Vec<Tok>,
    p: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.t.get(self.p)
    }
    fn next(&mut self) -> Option<Tok> {
        let t = self.t.get(self.p).cloned();
        self.p += 1;
        t
    }
    fn expr(&mut self) -> Result<f64, String> {
        let mut v = self.term()?;
        while let Some(Tok::Op(o)) = self.peek().cloned() {
            if o != '+' && o != '-' {
                break;
            }
            self.p += 1;
            let mut r = self.term()?;
            // "a + 10%" means a plus 10 % of a
            if let Some(Tok::Percent) = self.peek() {
                self.p += 1;
                r = v * r / 100.0;
            }
            v = if o == '+' { v + r } else { v - r };
        }
        Ok(v)
    }
    fn term(&mut self) -> Result<f64, String> {
        let mut v = self.power()?;
        while let Some(Tok::Op(o)) = self.peek().cloned() {
            if o != '*' && o != '/' {
                break;
            }
            self.p += 1;
            let r = self.power()?;
            v = if o == '*' { v * r } else { v / r };
        }
        Ok(v)
    }
    fn power(&mut self) -> Result<f64, String> {
        let b = self.unary()?;
        if let Some(Tok::Op('^')) = self.peek() {
            self.p += 1;
            let e = self.power()?;
            return Ok(b.powf(e));
        }
        Ok(b)
    }
    fn unary(&mut self) -> Result<f64, String> {
        match self.peek() {
            Some(Tok::Op('-')) => {
                self.p += 1;
                Ok(-self.unary()?)
            }
            Some(Tok::Op('+')) => {
                self.p += 1;
                self.unary()
            }
            _ => self.postfix(),
        }
    }
    fn postfix(&mut self) -> Result<f64, String> {
        let v = self.atom()?;
        // standalone percent (not after + / -): 20% -> 0.2
        if let Some(Tok::Percent) = self.peek() {
            // handled by expr() when it follows + or -; here only when followed by "of"/"*" or end
            let after = self.t.get(self.p + 1);
            if !matches!(after, None | Some(Tok::RParen)) || self.p + 1 >= self.t.len() {
                if !self.prev_is_additive() {
                    self.p += 1;
                    return Ok(v / 100.0);
                }
            }
        }
        Ok(v)
    }
    fn prev_is_additive(&self) -> bool {
        // look back past the atom to see whether an additive operator precedes it
        let mut i = self.p;
        while i > 0 {
            i -= 1;
            match &self.t[i] {
                Tok::Num(_) | Tok::RParen | Tok::LParen | Tok::Func(_) => continue,
                Tok::Op(o) => return *o == '+' || *o == '-',
                Tok::Percent => return false,
            }
        }
        false
    }
    fn atom(&mut self) -> Result<f64, String> {
        match self.next() {
            Some(Tok::Num(v)) => Ok(v),
            Some(Tok::LParen) => {
                let v = self.expr()?;
                if let Some(Tok::RParen) = self.peek() {
                    self.p += 1;
                }
                Ok(v)
            }
            Some(Tok::Func(f)) => {
                let a = self.unary()?;
                Ok(match f.as_str() {
                    "sqrt" => a.sqrt(),
                    "sin" => a.to_radians().sin(),
                    "cos" => a.to_radians().cos(),
                    "tan" => a.to_radians().tan(),
                    "asin" => a.asin().to_degrees(),
                    "acos" => a.acos().to_degrees(),
                    "atan" => a.atan().to_degrees(),
                    "log" => a.log10(),
                    "ln" => a.ln(),
                    "abs" => a.abs(),
                    "round" => a.round(),
                    "floor" => a.floor(),
                    "ceil" => a.ceil(),
                    "exp" => a.exp(),
                    _ => a,
                })
            }
            _ => Err("?".into()),
        }
    }
}

pub fn eval_expr(src: &str) -> Result<f64, String> {
    let toks = tokenize(src)?;
    if !toks.iter().any(|t| matches!(t, Tok::Num(_))) {
        return Err("keine Zahl".into());
    }
    let mut p = Parser { t: toks, p: 0 };
    let v = p.expr()?;
    Ok(v)
}

// ---------------------------------------------------------------- units

struct Unit {
    names: &'static [&'static str],
    dim: &'static str,
    factor: f64, // to base unit
}

const UNITS: &[Unit] = &[
    // length, base metre
    Unit { names: &["mm", "millimeter", "millimeters", "millimetre"], dim: "len", factor: 0.001 },
    Unit { names: &["cm", "centimeter", "centimeters", "zentimeter"], dim: "len", factor: 0.01 },
    Unit { names: &["dm"], dim: "len", factor: 0.1 },
    Unit { names: &["m", "meter", "meters", "metre", "metres"], dim: "len", factor: 1.0 },
    Unit { names: &["km", "kilometer", "kilometers", "kilometre"], dim: "len", factor: 1000.0 },
    Unit { names: &["in", "inch", "inches", "zoll", "\""], dim: "len", factor: 0.0254 },
    Unit { names: &["ft", "foot", "feet", "fuß", "'"], dim: "len", factor: 0.3048 },
    Unit { names: &["yd", "yard", "yards"], dim: "len", factor: 0.9144 },
    Unit { names: &["mi", "mile", "miles", "meile", "meilen"], dim: "len", factor: 1609.344 },
    Unit { names: &["nmi", "nautical"], dim: "len", factor: 1852.0 },
    // mass, base gram
    Unit { names: &["mg", "milligram", "milligrams"], dim: "mass", factor: 0.001 },
    Unit { names: &["g", "gram", "grams", "gramm"], dim: "mass", factor: 1.0 },
    Unit { names: &["kg", "kilogram", "kilograms", "kilo", "kilos"], dim: "mass", factor: 1000.0 },
    Unit { names: &["t", "ton", "tons", "tonne", "tonnes"], dim: "mass", factor: 1e6 },
    Unit { names: &["oz", "ounce", "ounces", "unze"], dim: "mass", factor: 28.349523125 },
    Unit { names: &["lb", "lbs", "pound", "pounds", "pfund"], dim: "mass", factor: 453.59237 },
    Unit { names: &["st", "stone", "stones"], dim: "mass", factor: 6350.29318 },
    // volume, base litre
    Unit { names: &["ml", "milliliter", "milliliters", "millilitre"], dim: "vol", factor: 0.001 },
    Unit { names: &["cl"], dim: "vol", factor: 0.01 },
    Unit { names: &["dl"], dim: "vol", factor: 0.1 },
    Unit { names: &["l", "liter", "liters", "litre", "litres"], dim: "vol", factor: 1.0 },
    Unit { names: &["tsp", "teaspoon", "teaspoons", "tl"], dim: "vol", factor: 0.00492892 },
    Unit { names: &["tbsp", "tablespoon", "tablespoons", "el"], dim: "vol", factor: 0.0147868 },
    Unit { names: &["cup", "cups", "tasse", "tassen"], dim: "vol", factor: 0.236588 },
    Unit { names: &["floz", "fl_oz"], dim: "vol", factor: 0.0295735 },
    Unit { names: &["pt", "pint", "pints"], dim: "vol", factor: 0.473176 },
    Unit { names: &["qt", "quart", "quarts"], dim: "vol", factor: 0.946353 },
    Unit { names: &["gal", "gallon", "gallons"], dim: "vol", factor: 3.78541 },
    // time, base second
    Unit { names: &["ms", "millisecond", "milliseconds"], dim: "time", factor: 0.001 },
    Unit { names: &["s", "sec", "secs", "second", "seconds", "sekunde", "sekunden"], dim: "time", factor: 1.0 },
    Unit { names: &["min", "mins", "minute", "minutes", "minuten"], dim: "time", factor: 60.0 },
    Unit { names: &["h", "hr", "hrs", "hour", "hours", "stunde", "stunden"], dim: "time", factor: 3600.0 },
    Unit { names: &["d", "day", "days", "tag", "tage"], dim: "time", factor: 86400.0 },
    Unit { names: &["wk", "week", "weeks", "woche", "wochen"], dim: "time", factor: 604800.0 },
    Unit { names: &["month", "months", "monat", "monate"], dim: "time", factor: 2629746.0 },
    Unit { names: &["yr", "year", "years", "jahr", "jahre"], dim: "time", factor: 31556952.0 },
    // data, base byte
    Unit { names: &["b", "byte", "bytes"], dim: "data", factor: 1.0 },
    Unit { names: &["kb", "kilobyte", "kilobytes"], dim: "data", factor: 1e3 },
    Unit { names: &["mb", "megabyte", "megabytes"], dim: "data", factor: 1e6 },
    Unit { names: &["gb", "gigabyte", "gigabytes"], dim: "data", factor: 1e9 },
    Unit { names: &["tb", "terabyte", "terabytes"], dim: "data", factor: 1e12 },
    Unit { names: &["kib"], dim: "data", factor: 1024.0 },
    Unit { names: &["mib"], dim: "data", factor: 1048576.0 },
    Unit { names: &["gib"], dim: "data", factor: 1073741824.0 },
    // speed, base m/s
    Unit { names: &["m/s", "mps"], dim: "speed", factor: 1.0 },
    Unit { names: &["km/h", "kmh", "kph"], dim: "speed", factor: 1.0 / 3.6 },
    Unit { names: &["mph"], dim: "speed", factor: 0.44704 },
    Unit { names: &["kn", "knot", "knots", "knoten"], dim: "speed", factor: 0.514444 },
    // area, base m²
    Unit { names: &["m2", "m²", "sqm"], dim: "area", factor: 1.0 },
    Unit { names: &["km2", "km²"], dim: "area", factor: 1e6 },
    Unit { names: &["cm2", "cm²"], dim: "area", factor: 1e-4 },
    Unit { names: &["ft2", "ft²", "sqft"], dim: "area", factor: 0.092903 },
    Unit { names: &["ha", "hectare", "hectares", "hektar"], dim: "area", factor: 1e4 },
    Unit { names: &["acre", "acres"], dim: "area", factor: 4046.86 },
];

fn find_unit(name: &str) -> Option<&'static Unit> {
    let n = name.trim().to_lowercase();
    UNITS.iter().find(|u| u.names.contains(&n.as_str()))
}

fn temp_unit(name: &str) -> Option<char> {
    match name.trim().trim_start_matches('°').to_lowercase().as_str() {
        "c" | "celsius" => Some('c'),
        "f" | "fahrenheit" => Some('f'),
        "k" | "kelvin" => Some('k'),
        _ => None,
    }
}

/// Exchange rates against 1 USD. Offline table (the original fetches live rates).
pub const RATES: &[(&str, f64)] = &[
    ("USD", 1.0),
    ("EUR", 0.92),
    ("GBP", 0.79),
    ("CAD", 1.38),
    ("AUD", 1.53),
    ("NZD", 1.68),
    ("JPY", 152.0),
    ("CNY", 7.20),
    ("CHF", 0.88),
    ("SEK", 10.6),
    ("NOK", 10.9),
    ("DKK", 6.86),
    ("PLN", 3.98),
    ("CZK", 23.1),
    ("HUF", 365.0),
    ("TRY", 34.5),
    ("INR", 84.5),
    ("KRW", 1390.0),
    ("MXN", 18.3),
    ("BRL", 5.6),
    ("ZAR", 18.0),
    ("HKD", 7.78),
    ("SGD", 1.34),
    ("BTC", 1.0 / 95000.0),
    ("ETH", 1.0 / 3500.0),
];

fn rate(code: &str) -> Option<f64> {
    let c = code.trim().to_uppercase();
    RATES.iter().find(|(k, _)| *k == c).map(|(_, r)| *r)
}

fn convert_currency(v: f64, from: &str, to: &str) -> Option<f64> {
    Some(v / rate(from)? * rate(to)?)
}

/// "89 miles to km", "32 oz in lbs", "$32 USD to JPY", "20 c to f", "4' 2\" to cm"
fn try_conversion(expr: &str, ctx: &MathCtx) -> Option<String> {
    let lower = expr.to_lowercase();
    let (lhs, target) = split_to(&lower)?;
    let target = target.trim();
    // currency
    if let Some(tr) = rate(target) {
        let _ = tr;
        let (num_part, from) = split_value_unit_currency(lhs.trim())?;
        let v = ctx.eval(&num_part).ok()?;
        let res = convert_currency(v, &from, target)?;
        return Some(fmt_money(res, &target.to_uppercase()));
    }
    // temperature
    if let Some(tt) = temp_unit(target) {
        let l = lhs.trim();
        let pos = l.rfind(|c: char| c.is_ascii_digit() || c == ')')?;
        let (num, unit) = l.split_at(pos + 1);
        let from = temp_unit(unit)?;
        let v = ctx.eval(num).ok()?;
        let c = match from {
            'c' => v,
            'f' => (v - 32.0) * 5.0 / 9.0,
            _ => v - 273.15,
        };
        let r = match tt {
            'c' => c,
            'f' => c * 9.0 / 5.0 + 32.0,
            _ => c + 273.15,
        };
        let sym = match tt {
            'c' => "°C",
            'f' => "°F",
            _ => "K",
        };
        return Some(format!("{} {}", fmt_num((r * 100.0).round() / 100.0), sym));
    }
    let tu = find_unit(target)?;
    // sum of "<number><unit>" parts, e.g. 4' 2"
    let mut total = 0.0;
    let mut any = false;
    for (num, unit) in value_unit_pairs(lhs.trim()) {
        let u = find_unit(&unit)?;
        if u.dim != tu.dim {
            return None;
        }
        let v = ctx.eval(&num).ok()?;
        total += v * u.factor;
        any = true;
    }
    if !any {
        return None;
    }
    let r = total / tu.factor;
    Some(format!("{} {}", fmt_num((r * 10000.0).round() / 10000.0), target))
}

fn split_to(s: &str) -> Option<(&str, &str)> {
    for sep in [" to ", " in ", " into ", " nach ", " as ", " → ", " -> "] {
        if let Some(p) = s.rfind(sep) {
            return Some((&s[..p], &s[p + sep.len()..]));
        }
    }
    None
}

fn split_value_unit_currency(s: &str) -> Option<(String, String)> {
    // "$32 usd" | "32 eur" | "€5" | "£5"
    let s = s.trim();
    let mut parts: Vec<&str> = s.split_whitespace().collect();
    if let Some(last) = parts.last() {
        if rate(last).is_some() && parts.len() > 1 {
            let code = last.to_uppercase();
            parts.pop();
            return Some((parts.join(" "), code));
        }
    }
    let code = if s.contains('€') {
        "EUR"
    } else if s.contains('£') {
        "GBP"
    } else if s.contains('¥') {
        "JPY"
    } else if s.contains('$') {
        "USD"
    } else {
        return None;
    };
    Some((s.to_string(), code.to_string()))
}

fn value_unit_pairs(s: &str) -> Vec<(String, String)> {
    let mut out = vec![];
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit() || chars[i] == '.' || chars[i] == '(' {
            let st = i;
            let mut depth = 0;
            while i < chars.len() {
                let c = chars[i];
                if c == '(' {
                    depth += 1;
                } else if c == ')' {
                    depth -= 1;
                } else if depth == 0 && !(c.is_ascii_digit() || ".,+-*/^ ".contains(c)) {
                    break;
                }
                i += 1;
            }
            let num: String = chars[st..i].iter().collect();
            let ust = i;
            while i < chars.len() && !chars[i].is_ascii_digit() && chars[i] != ' ' {
                i += 1;
                if chars[i - 1] == '"' || chars[i - 1] == '\'' {
                    break;
                }
            }
            let unit: String = chars[ust..i].iter().collect();
            if !unit.trim().is_empty() {
                out.push((num.trim().to_string(), unit.trim().to_string()));
            } else if let Some((_, u)) = out.last().cloned() {
                let _ = u;
                out.push((num.trim().to_string(), String::new()));
            }
        } else {
            i += 1;
        }
    }
    out.retain(|(_, u)| !u.is_empty());
    out
}

// ---------------------------------------------------------------- math notes

pub struct MathCtx {
    pub vars: Vec<(String, f64)>,
    /// lower-case names of variables defined with a currency sign
    pub money_vars: Vec<(String, char)>,
    pub primary: String,
    pub secondary: String,
}

impl MathCtx {
    /// Replaces variable names (longest first, case-insensitive, whole words) by their values.
    fn substitute(&self, expr: &str) -> String {
        let mut s = expr.to_string();
        let mut vars = self.vars.clone();
        vars.sort_by(|a, b| b.0.len().cmp(&a.0.len()));
        for (name, val) in vars {
            let lower = s.to_lowercase();
            let n = name.to_lowercase();
            let mut out = String::new();
            let mut last = 0;
            let mut search = 0;
            while let Some(pos) = lower[search..].find(&n) {
                let a = search + pos;
                let b = a + n.len();
                let before_ok = a == 0 || !lower[..a].chars().last().is_some_and(|c| c.is_alphanumeric());
                let after_ok = b >= lower.len() || !lower[b..].chars().next().is_some_and(|c| c.is_alphanumeric());
                if before_ok && after_ok {
                    out.push_str(&s[last..a]);
                    out.push_str(&format!("({val})"));
                    last = b;
                }
                search = b;
            }
            out.push_str(&s[last..]);
            s = out;
        }
        s
    }
    /// Currency sign of a money variable used in the expression, if any.
    fn money_symbol(&self, expr: &str) -> Option<char> {
        let l = expr.to_lowercase();
        self.money_vars.iter().find(|(n, _)| l.contains(n.as_str())).map(|(_, c)| *c)
    }
    pub fn eval(&self, expr: &str) -> Result<f64, String> {
        eval_expr(&self.substitute(expr))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum LineResult {
    None,
    Value(String),
    Error(String),
    /// the line defines a variable (name highlighted)
    Variable(usize),
}

/// Computes the result for every line of a math note (line 0 is the keyword line).
pub fn math_note(text: &str, primary: &str, secondary: &str) -> Vec<LineResult> {
    let mut ctx = MathCtx { vars: vec![], money_vars: vec![], primary: primary.into(), secondary: secondary.into() };
    let mut defined: HashMap<String, usize> = HashMap::new();
    let mut out = vec![];
    for (li, line) in text.split('\n').enumerate() {
        if li == 0 {
            out.push(LineResult::None);
            continue;
        }
        let t = line.trim();
        let ends_eq = t.ends_with('=') && !t.ends_with("==");
        let body = if ends_eq { t[..t.len() - 1].trim() } else { t };
        // variable definition "name: value"
        if let Some(cp) = body.find(':') {
            let name = body[..cp].trim();
            let val = body[cp + 1..].trim();
            let name_ok = !name.is_empty()
                && name.chars().next().is_some_and(|c| c.is_alphabetic())
                && name.chars().all(|c| c.is_alphanumeric() || c == ' ' || c == '_')
                && !val.is_empty();
            if name_ok {
                match ctx.eval(val).or_else(|_| conversion_value(val, &ctx)) {
                    Ok(v) => {
                        let key = name.to_lowercase();
                        if defined.contains_key(&key) {
                            out.push(LineResult::Error("Variablen können nicht mehrfach definiert werden".into()));
                            continue;
                        }
                        defined.insert(key, li);
                        ctx.vars.push((name.to_string(), v));
                        if let Some(sym) = val.chars().find(|c| "$€£".contains(*c)).or_else(|| ctx.money_symbol(val)) {
                            ctx.money_vars.push((name.to_lowercase(), sym));
                        }
                        if ends_eq {
                            out.push(LineResult::Value(fmt_num(v)));
                        } else {
                            out.push(LineResult::Variable(name.chars().count()));
                        }
                        continue;
                    }
                    Err(_) => {}
                }
            }
        }
        if !ends_eq {
            out.push(LineResult::None);
            continue;
        }
        out.push(compute(body, &ctx));
    }
    out
}

fn conversion_value(val: &str, ctx: &MathCtx) -> Result<f64, String> {
    try_conversion(val, ctx)
        .and_then(|s| parse_number_str(s.split_whitespace().next()?.trim_start_matches(['$', '€', '£', '¥'])))
        .ok_or_else(|| "?".into())
}

fn compute(body: &str, ctx: &MathCtx) -> LineResult {
    if body.is_empty() {
        return LineResult::None;
    }
    let sub = ctx.substitute(body);
    if let Some(r) = try_conversion(&sub, ctx) {
        return LineResult::Value(r);
    }
    // "$23 =" converts primary -> secondary; "$5 BTC =" converts any currency -> primary
    let trimmed = sub.trim();
    let words: Vec<&str> = trimmed.split_whitespace().collect();
    if trimmed.starts_with(['$', '€', '£', '¥']) {
        if words.len() == 2 && rate(words[1]).is_some() {
            if let Ok(v) = eval_expr(words[0]) {
                if let Some(r) = convert_currency(v, words[1], &ctx.primary) {
                    return LineResult::Value(fmt_money(r, &ctx.primary));
                }
            }
        }
        if words.len() == 1 {
            if let Ok(v) = eval_expr(words[0]) {
                if let Some(r) = convert_currency(v, &ctx.primary, &ctx.secondary) {
                    return LineResult::Value(fmt_money(r, &ctx.secondary));
                }
            }
        }
    }
    match eval_expr(&sub) {
        Ok(v) => {
            let sym_in_body = body.chars().find(|c| "$€£".contains(*c));
            let money_sym = sym_in_body.or_else(|| ctx.money_symbol(body));
            if let Some(sym) = money_sym {
                let r = format!("{:.2}", v);
                let n: f64 = r.parse().unwrap_or(v);
                let s = fmt_num(n);
                let s = if s.contains('.') && s.split('.').nth(1).map(|f| f.len()) == Some(1) { format!("{s}0") } else { s };
                LineResult::Value(format!("{sym}{s}"))
            } else {
                LineResult::Value(fmt_num(v))
            }
        }
        Err(e) => LineResult::Error(e),
    }
}

// ---------------------------------------------------------------- sum / avg / count

pub fn sum_avg(text: &str) -> (f64, f64, usize) {
    let body: String = text.split('\n').skip(1).collect::<Vec<_>>().join("\n");
    let nums = numbers_in(&body);
    let sum: f64 = nums.iter().sum();
    let avg = if nums.is_empty() { 0.0 } else { sum / nums.len() as f64 };
    (sum, avg, nums.len())
}

pub struct CountInfo {
    pub items: usize,
    pub words: usize,
    pub chars: usize,
    pub sentences: usize,
    pub flesch: f64,
    pub grade: f64,
}

fn syllables(word: &str) -> usize {
    let w: Vec<char> = word.to_lowercase().chars().filter(|c| c.is_alphabetic()).collect();
    if w.is_empty() {
        return 0;
    }
    let vowel = |c: char| "aeiouyäöü".contains(c);
    let mut n = 0;
    let mut prev = false;
    for &c in &w {
        let v = vowel(c);
        if v && !prev {
            n += 1;
        }
        prev = v;
    }
    if w.len() > 2 && w[w.len() - 1] == 'e' && !vowel(w[w.len() - 2]) && n > 1 {
        n -= 1;
    }
    n.max(1)
}

pub fn count(text: &str) -> CountInfo {
    let lines: Vec<&str> = text.split('\n').skip(1).collect();
    let items = lines.iter().filter(|l| !l.trim().is_empty()).count();
    let body = lines.join("\n");
    let words: Vec<&str> = body.split_whitespace().collect();
    let chars = body.chars().filter(|c| !c.is_whitespace()).count();
    let sentences = body
        .split(['.', '!', '?', '\n'])
        .filter(|s| s.split_whitespace().count() > 0)
        .count()
        .max(if words.is_empty() { 0 } else { 1 });
    let syl: usize = words.iter().map(|w| syllables(w)).sum();
    let (wc, sc) = (words.len().max(1) as f64, sentences.max(1) as f64);
    let flesch = 206.835 - 1.015 * (wc / sc) - 84.6 * (syl as f64 / wc);
    let grade = 0.39 * (wc / sc) + 11.8 * (syl as f64 / wc) - 15.59;
    CountInfo { items, words: words.len(), chars, sentences, flesch, grade }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn basics() {
        assert_eq!(eval_expr("240 + (23 / 8) * 6").unwrap(), 257.25);
        assert_eq!(eval_expr("$4,25 for lychee + $21 for moon cakes").unwrap(), 25.25);
        let r = math_note("math\nguests: 5\ncost per guest: $34\nguests * cost per guest =", "USD", "CAD");
        assert_eq!(r[3], LineResult::Value("$170".into()));
        let (s, _, _) = sum_avg("sum\n$2 for apples, $25 for bus tickets, $6 for coffee and $4.25 for a bagel.");
        assert!((s - 37.25).abs() < 1e-9);
        let r = math_note("math\n89 miles to km =", "USD", "CAD");
        assert_eq!(r[1], LineResult::Value("143.2316 km".into()));
        assert_eq!(eval_expr("50 + 10%").unwrap(), 55.0);
        assert_eq!(eval_expr("20% of 50").unwrap(), 10.0);
    }
}
