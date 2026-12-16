//! The "timer" keyword: stopwatch, countdown, pomodoro and breathe.
//! Grammar from the original help text and regex (see MECHANICS.md).

use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Stopwatch,
    Countdown { total: Duration },
    Pomodoro { work: Duration, rest: Duration, on_break: bool, rounds: u32 },
    Breathe,
}

#[derive(Clone, Debug)]
pub struct Timer {
    pub kind: Kind,
    pub title: String,
    started: Instant,
    paused_at: Option<Instant>,
    paused_total: Duration,
}

pub enum Command {
    Start(Timer),
    PauseResume,
    Restart,
    Stop,
}

pub enum Event {
    CountdownDone(String),
    PomodoroSwitch { to_break: bool },
}

/// Minutes as number, "m:ss" or "h:mm:ss"
fn parse_duration(s: &str) -> Option<Duration> {
    let s = s.trim();
    if s.contains(':') {
        let parts: Vec<&str> = s.split(':').collect();
        let mut secs = 0.0;
        for p in &parts {
            let v: f64 = if p.is_empty() { 0.0 } else { p.trim().parse().ok()? };
            secs = secs * 60.0 + v;
        }
        // "3:30" = 3 min 30 s
        Some(Duration::from_secs_f64(secs))
    } else {
        let m: f64 = s.replace(',', ".").parse().ok()?;
        Some(Duration::from_secs_f64(m * 60.0))
    }
}

/// Parses a "timer ..." line. Returns None when the line isn't a timer command.
pub fn parse(line: &str) -> Option<Result<Command, String>> {
    let t = line.trim();
    let lower = t.to_lowercase();
    if lower != "timer" && !lower.starts_with("timer ") {
        return None;
    }
    let rest = t[5..].trim();
    // optional title after " : "
    let (args, title) = match rest.find(" : ").or_else(|| rest.find(": ")) {
        Some(p) if p > 0 => (rest[..p].trim(), rest[p..].trim_start_matches([' ', ':']).trim().to_string()),
        _ => (rest, String::new()),
    };
    let a = args.to_lowercase();
    let mk = |kind: Kind, title: String| Timer { kind, title, started: Instant::now(), paused_at: None, paused_total: Duration::ZERO };
    Some(match a.as_str() {
        "" => Ok(Command::Start(mk(Kind::Stopwatch, title))),
        "p" | "pause" | "resume" => Ok(Command::PauseResume),
        "r" | "reset" | "restart" => Ok(Command::Restart),
        "s" | "stop" => Ok(Command::Stop),
        "pomo" | "pomodoro" => Ok(Command::Start(mk(
            Kind::Pomodoro { work: Duration::from_secs(25 * 60), rest: Duration::from_secs(5 * 60), on_break: false, rounds: 0 },
            if title.is_empty() { "Pomodoro".into() } else { title },
        ))),
        "breath" | "breathe" => Ok(Command::Start(mk(Kind::Breathe, title))),
        _ => {
            let nums: Vec<&str> = a.split_whitespace().collect();
            match nums.len() {
                1 => match parse_duration(nums[0]) {
                    Some(d) if d > Duration::ZERO => Ok(Command::Start(mk(Kind::Countdown { total: d }, title))),
                    _ => Err("Timer-Befehl nicht verstanden.".into()),
                },
                2 => match (parse_duration(nums[0]), parse_duration(nums[1])) {
                    (Some(w), Some(r)) if w > Duration::ZERO && r > Duration::ZERO => Ok(Command::Start(mk(
                        Kind::Pomodoro { work: w, rest: r, on_break: false, rounds: 0 },
                        if title.is_empty() { "Pomodoro".into() } else { title },
                    ))),
                    _ => Err("Pomodoro-Start- und Pausenzeit dürfen nicht null sein.".into()),
                },
                _ => Err("Der Timer nimmt höchstens 2 Zahlen.".into()),
            }
        }
    })
}

impl Timer {
    pub fn elapsed(&self) -> Duration {
        let end = self.paused_at.unwrap_or_else(Instant::now);
        end.saturating_duration_since(self.started).saturating_sub(self.paused_total)
    }
    pub fn paused(&self) -> bool {
        self.paused_at.is_some()
    }
    pub fn toggle_pause(&mut self) {
        if let Some(p) = self.paused_at.take() {
            self.paused_total += p.elapsed();
        } else {
            self.paused_at = Some(Instant::now());
        }
    }
    pub fn restart(&mut self) {
        self.started = Instant::now();
        self.paused_total = Duration::ZERO;
        if self.paused_at.is_some() {
            self.paused_at = Some(Instant::now());
        }
        if let Kind::Pomodoro { on_break, .. } = &mut self.kind {
            *on_break = false;
        }
    }
    /// Advances the timer; returns an event when a countdown ends or a pomodoro phase switches.
    pub fn tick(&mut self) -> Option<Event> {
        let elapsed = self.elapsed();
        match &mut self.kind {
            Kind::Countdown { total } => {
                if elapsed >= *total {
                    return Some(Event::CountdownDone(self.title.clone()));
                }
            }
            Kind::Pomodoro { work, rest, on_break, rounds } => {
                let phase = if *on_break { *rest } else { *work };
                if elapsed >= phase {
                    *on_break = !*on_break;
                    if !*on_break {
                        *rounds += 1;
                    }
                    let to_break = *on_break;
                    self.started = Instant::now();
                    self.paused_total = Duration::ZERO;
                    return Some(Event::PomodoroSwitch { to_break });
                }
            }
            _ => {}
        }
        None
    }
    /// Text for the timer display.
    pub fn display(&self) -> String {
        let fmt = |d: Duration| {
            let s = d.as_secs();
            if s >= 3600 {
                format!("{}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60)
            } else {
                format!("{:02}:{:02}", s / 60, s % 60)
            }
        };
        match &self.kind {
            Kind::Stopwatch => format!("⏱ {}", fmt(self.elapsed())),
            Kind::Countdown { total } => {
                let left = total.saturating_sub(self.elapsed()) + Duration::from_millis(999);
                format!("⏳ {}", fmt(left.min(*total)))
            }
            Kind::Pomodoro { work, rest, on_break, rounds } => {
                let phase = if *on_break { *rest } else { *work };
                let left = phase.saturating_sub(self.elapsed()) + Duration::from_millis(999);
                format!("{} {} · #{}", if *on_break { "☕ Pause" } else { "🍅 Fokus" }, fmt(left.min(phase)), rounds + 1)
            }
            Kind::Breathe => {
                let (label, _) = self.breathe_phase();
                format!("🌬 {label}")
            }
        }
    }
    /// Breathe cycle: 4 s in, 4 s hold, 6 s out (estimated). Returns label and circle size 0..1.
    pub fn breathe_phase(&self) -> (&'static str, f32) {
        let t = self.elapsed().as_secs_f32() % 14.0;
        if t < 4.0 {
            ("Einatmen", t / 4.0)
        } else if t < 8.0 {
            ("Halten", 1.0)
        } else {
            ("Ausatmen", 1.0 - (t - 8.0) / 6.0)
        }
    }
    /// 0..1 progress for countdown/pomodoro bars.
    pub fn progress(&self) -> Option<f32> {
        match &self.kind {
            Kind::Countdown { total } => Some((self.elapsed().as_secs_f32() / total.as_secs_f32()).min(1.0)),
            Kind::Pomodoro { work, rest, on_break, .. } => {
                let p = if *on_break { *rest } else { *work };
                Some((self.elapsed().as_secs_f32() / p.as_secs_f32()).min(1.0))
            }
            _ => None,
        }
    }
}
