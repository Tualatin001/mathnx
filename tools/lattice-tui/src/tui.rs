//! Lattice TUI — a dependency-free terminal app: home dashboard, blitz arena
//! with playbook side panel, exam hall with hints/reports, lab drill rooms,
//! reference pager, data/modding screen and progress stats.

use crate::blitz::{
    AnswerRequest, BLITZ_INFO, BlitzModeInfo, BlitzStore, BlitzSummary, StartRequest, Task,
    mode_info,
};
use crate::cli::Globals;
use crate::data::{DATA_FILES, DataSet};
use crate::exams::{
    CheckRequest, CheckResponse, Exam, ExamReport, SubmitRequest, build_report, check_question,
};
use crate::labs::{Lab, LabTask, check_lab_task, letter_for, split_answer_tokens};
use crate::render::{expected_display, fields_guide, task_lines};
use crate::store::Store;
use crate::tex;
use crate::util::wrap_plain;
use std::collections::HashMap;
use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

// ===========================================================================
// Terminal primitives
// ===========================================================================

static COLOR: AtomicBool = AtomicBool::new(true);
static QUIT: AtomicBool = AtomicBool::new(false);

pub fn set_color_enabled(enabled: bool) {
    COLOR.store(enabled, Ordering::Relaxed);
}

fn color_on() -> bool {
    COLOR.load(Ordering::Relaxed)
}

fn quit_requested() -> bool {
    QUIT.load(Ordering::Relaxed)
}

fn paint(code: &str, s: &str) -> String {
    if color_on() {
        format!("\x1b[{code}m{s}\x1b[0m")
    } else {
        s.to_string()
    }
}

fn bold(s: &str) -> String {
    paint("1", s)
}
fn dim(s: &str) -> String {
    paint("2", s)
}
fn accent(s: &str) -> String {
    paint("1;38;5;69", s)
}
fn good(s: &str) -> String {
    paint("1;38;5;71", s)
}
fn warn(s: &str) -> String {
    paint("1;38;5;178", s)
}
fn bad(s: &str) -> String {
    paint("1;38;5;203", s)
}
fn violet(s: &str) -> String {
    paint("1;38;5;141", s)
}
fn cyan(s: &str) -> String {
    paint("1;38;5;74", s)
}
fn inv(s: &str) -> String {
    paint("7", s)
}

/// Strip ANSI SGR sequences, returning plain text.
fn strip_style(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for c2 in chars.by_ref() {
                    if c2.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Visible width of a string with ANSI SGR sequences stripped.
fn vlen(s: &str) -> usize {
    let mut n = 0usize;
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for c2 in chars.by_ref() {
                    if c2.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
        } else if c != '\r' && c != '\n' {
            n += 1;
        }
    }
    n
}

/// Fit an ANSI-styled string to exactly `width` visible columns.
fn fit_ansi(s: &str, width: usize) -> String {
    let mut out = String::new();
    let mut used = 0usize;
    let mut chars = s.chars().peekable();
    let mut cut = false;
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            out.push(c);
            if chars.peek() == Some(&'[') {
                out.push(chars.next().unwrap());
                for c2 in chars.by_ref() {
                    out.push(c2);
                    if c2.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
            continue;
        }
        if c == '\r' || c == '\n' {
            continue;
        }
        if used >= width {
            cut = true;
            break;
        }
        out.push(c);
        used += 1;
    }
    if cut && color_on() {
        out.push_str("\x1b[0m");
    }
    for _ in used..width {
        out.push(' ');
    }
    out
}

fn rule(width: usize) -> String {
    dim(&"─".repeat(width))
}

fn hjoin(left: &[String], left_width: usize, right: &[String]) -> Vec<String> {
    let n = left.len().max(right.len());
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let l = left
            .get(i)
            .map(|s| fit_ansi(s, left_width))
            .unwrap_or_else(|| " ".repeat(left_width));
        let r = right.get(i).map(|s| s.as_str()).unwrap_or("");
        out.push(format!("{l}  {r}"));
    }
    out
}

fn boxed(title_styled: &str, content: &[String], width: usize) -> Vec<String> {
    let width = width.max(10);
    let inner = width.saturating_sub(4);
    let tlen = vlen(title_styled);
    let mut out = Vec::with_capacity(content.len() + 2);
    if tlen + 5 <= width {
        let fill = width - 5 - tlen;
        out.push(format!(
            "{}{}{}{}{}",
            dim("╭─ "),
            title_styled,
            dim(" "),
            dim(&"─".repeat(fill)),
            dim("╮")
        ));
    } else {
        out.push(dim(&format!("╭{}╮", "─".repeat(width - 2))));
    }
    for line in content {
        out.push(format!(
            "{} {} {}",
            dim("│"),
            fit_ansi(line, inner),
            dim("│")
        ));
    }
    out.push(dim(&format!("╰{}╯", "─".repeat(width - 2))));
    out
}

fn wrap_styled(text: &str, width: usize, style: fn(&str) -> String) -> Vec<String> {
    wrap_plain(text, width)
        .into_iter()
        .map(|l| {
            if l.is_empty() {
                String::new()
            } else {
                style(&l)
            }
        })
        .collect()
}

fn wrap_plain_lines(text: &str, width: usize) -> Vec<String> {
    wrap_plain(text, width)
}

fn bar(pct: f64, width: usize, color: fn(&str) -> String) -> String {
    let pct = pct.clamp(0.0, 1.0);
    let filled = ((pct * width as f64).round() as usize).min(width);
    let full = "█".repeat(filled);
    let empty = "░".repeat(width - filled);
    format!(
        "{}{}",
        if filled > 0 {
            color(&full)
        } else {
            String::new()
        },
        dim(&empty)
    )
}

fn fmt_clock(secs: f64) -> String {
    let s = secs.max(0.0).ceil() as u64;
    format!("{:02}:{:02}", s / 60, s % 60)
}

fn fmt_tenths(ms: u64) -> String {
    if ms == 0 {
        "—".into()
    } else {
        format!("{:.1}s", ms as f64 / 1000.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Key {
    Char(char),
    Enter,
    Backspace,
    Tab,
    BackTab,
    Esc,
    Up,
    Down,
    Left,
    Right,
    PageUp,
    PageDown,
    Home,
    End,
    Delete,
    CtrlC,
    CtrlU,
    None,
}

fn read_byte_timeout(ms: i32) -> Option<u8> {
    let mut fds = libc::pollfd {
        fd: 0,
        events: libc::POLLIN,
        revents: 0,
    };
    let rc = unsafe { libc::poll(&mut fds, 1, ms) };
    if rc <= 0 {
        return None;
    }
    let mut b: u8 = 0;
    let n = unsafe { libc::read(0, &mut b as *mut u8 as *mut libc::c_void, 1) };
    if n == 1 { Some(b) } else { None }
}

fn parse_escape() -> Key {
    let Some(b1) = read_byte_timeout(35) else {
        return Key::Esc;
    };
    if b1 != b'[' && b1 != b'O' {
        // Alt+key or lone Esc followed by another key: treat as Esc.
        return Key::Esc;
    }
    let mut seq = Vec::new();
    for _ in 0..10 {
        let Some(b) = read_byte_timeout(25) else {
            break;
        };
        seq.push(b);
        if b.is_ascii_alphabetic() || b == b'~' {
            break;
        }
    }
    let s = String::from_utf8_lossy(&seq);
    match s.as_ref() {
        "A" => Key::Up,
        "B" => Key::Down,
        "C" => Key::Right,
        "D" => Key::Left,
        "H" | "1~" | "7~" => Key::Home,
        "F" | "4~" | "8~" => Key::End,
        "5~" => Key::PageUp,
        "6~" => Key::PageDown,
        "3~" => Key::Delete,
        "Z" => Key::BackTab,
        _ => {
            // Modified cursor keys like `1;5A` end with the letter.
            match s.chars().last() {
                Some('A') => Key::Up,
                Some('B') => Key::Down,
                Some('C') => Key::Right,
                Some('D') => Key::Left,
                Some('H') => Key::Home,
                Some('F') => Key::End,
                _ => Key::None,
            }
        }
    }
}

fn poll_key(timeout_ms: i32) -> Key {
    let Some(b) = read_byte_timeout(timeout_ms) else {
        return Key::None;
    };
    match b {
        3 => Key::CtrlC,
        b'\r' | b'\n' => Key::Enter,
        127 | 8 => Key::Backspace,
        b'\t' => Key::Tab,
        27 => parse_escape(),
        21 => Key::CtrlU,
        32..=126 => Key::Char(b as char),
        1..=26 => Key::None,
        _ => {
            let len = if b >= 0xF0 {
                4
            } else if b >= 0xE0 {
                3
            } else if b >= 0xC0 {
                2
            } else {
                1
            };
            let mut bytes = vec![b];
            for _ in 1..len {
                if let Some(nb) = read_byte_timeout(15) {
                    bytes.push(nb);
                } else {
                    break;
                }
            }
            match std::str::from_utf8(&bytes)
                .ok()
                .and_then(|s| s.chars().next())
            {
                Some(c) => Key::Char(c),
                None => Key::None,
            }
        }
    }
}

fn term_size() -> (usize, usize) {
    unsafe {
        let mut ws: libc::winsize = std::mem::zeroed();
        if libc::ioctl(1, libc::TIOCGWINSZ, &mut ws) == 0 && ws.ws_col > 0 && ws.ws_row > 0 {
            return (ws.ws_col as usize, ws.ws_row as usize);
        }
    }
    (100, 32)
}

fn draw_lines(lines: &[String]) {
    let (w, h) = term_size();
    let mut out = String::from("\x1b[H");
    if w < 72 || h < 20 {
        let msg = format!(
            "Lattice needs at least 72×20 — current terminal is {w}×{h}. Resize, or press q / Ctrl-C."
        );
        out.push_str(&fit_ansi(&bold(&msg), w));
        for _ in 1..h {
            out.push_str("\r\n");
            out.push_str(&" ".repeat(w));
        }
        let mut so = io::stdout();
        let _ = so.write_all(out.as_bytes());
        let _ = so.flush();
        return;
    }
    for y in 0..h {
        let line = lines.get(y).map(|s| s.as_str()).unwrap_or("");
        out.push_str(&fit_ansi(line, w));
        if y + 1 < h {
            out.push_str("\r\n");
        }
    }
    out.push_str("\x1b[J");
    let mut so = io::stdout();
    let _ = so.write_all(out.as_bytes());
    let _ = so.flush();
}

struct RawTerm {
    orig: libc::termios,
}

impl RawTerm {
    fn enter() -> Result<Self, String> {
        use std::io::IsTerminal;
        if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
            return Err("`lattice tui` needs an interactive terminal (stdin and stdout must be TTYs). Use CLI commands for pipes.".into());
        }
        let mut orig: libc::termios = unsafe { std::mem::zeroed() };
        unsafe {
            if libc::tcgetattr(0, &mut orig) != 0 {
                return Err("could not read terminal settings".into());
            }
            let mut raw = orig;
            raw.c_lflag &= !(libc::ICANON | libc::ECHO | libc::ISIG | libc::IEXTEN);
            raw.c_iflag &= !(libc::IXON | libc::ICRNL | libc::BRKINT | libc::INPCK | libc::ISTRIP);
            raw.c_cc[libc::VMIN] = 1;
            raw.c_cc[libc::VTIME] = 0;
            if libc::tcsetattr(0, libc::TCSANOW, &raw) != 0 {
                return Err("could not switch terminal to raw mode".into());
            }
        }
        print!("\x1b[?1049h\x1b[?25l\x1b[2J\x1b[H");
        let _ = io::stdout().flush();
        Ok(RawTerm { orig })
    }
}

impl Drop for RawTerm {
    fn drop(&mut self) {
        unsafe {
            libc::tcsetattr(0, libc::TCSANOW, &self.orig);
        }
        print!("\x1b[0m\x1b[?25h\x1b[?1049l");
        let _ = io::stdout().flush();
    }
}

// ===========================================================================
// App
// ===========================================================================

#[derive(Clone, Copy, PartialEq, Eq)]
enum HomeAction {
    Blitz,
    Exams,
    Labs,
    Reference,
    Data,
    Stats,
    Quit,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tone {
    Ok,
    Hint,
    Solution,
}

#[derive(Clone)]
struct Feedback {
    tone: Tone,
    title: String,
    meta: String,
    lines: Vec<String>,
}

struct App {
    data: DataSet,
    store: Store,
}

pub fn run(globals: &Globals) -> Result<i32, String> {
    let data = DataSet::load(globals.data.as_deref())?;
    let store = Store::load(globals.state.clone());
    QUIT.store(false, Ordering::Relaxed);
    let _term = RawTerm::enter()?;
    let mut app = App { data, store };
    app.main_loop()?;
    Ok(0)
}

impl App {
    fn header_lines(&self, w: usize) -> Vec<String> {
        let left = format!("{} {}", accent("◆"), bold("LATTICE"));
        let right = format!(
            "{} XP  ·  streak {}  ·  daily {}/{}",
            self.store.p.xp,
            self.store.p.day_streak,
            self.store.p.daily_xp,
            self.store.p.daily_goal.max(1)
        );
        let gap = w.saturating_sub(vlen(&left) + vlen(&right));
        let line = if gap > 0 {
            format!("{}{}{}", left, " ".repeat(gap), dim(&right))
        } else {
            fit_ansi(&left, w)
        };
        vec![line, rule(w)]
    }

    fn assemble(&self, mut body: Vec<String>, footer: &str) -> Vec<String> {
        let (w, h) = term_size();
        let mut lines = self.header_lines(w);
        let avail = h.saturating_sub(lines.len() + 2);
        body.truncate(avail);
        lines.extend(body);
        while lines.len() < h.saturating_sub(2) {
            lines.push(String::new());
        }
        lines.push(rule(w));
        lines.push(fit_ansi(footer, w));
        lines.truncate(h);
        lines
    }

    fn draw(&self, body: Vec<String>, footer: &str) {
        let lines = self.assemble(body, footer);
        draw_lines(&lines);
    }

    fn main_loop(&mut self) -> Result<(), String> {
        while !quit_requested() {
            let action = self.home_screen()?;
            if quit_requested() {
                break;
            }
            match action {
                HomeAction::Quit => break,
                HomeAction::Blitz => self.blitz_flow()?,
                HomeAction::Exams => self.exams_flow()?,
                HomeAction::Labs => self.labs_flow()?,
                HomeAction::Reference => self.reference_flow()?,
                HomeAction::Data => self.data_screen()?,
                HomeAction::Stats => self.stats_screen()?,
            }
        }
        Ok(())
    }

    // -----------------------------------------------------------------------
    // Home
    // -----------------------------------------------------------------------
    fn home_screen(&mut self) -> Result<HomeAction, String> {
        let items: [(&str, &str, HomeAction); 6] = [
            (
                "Blitz Arena",
                "9 timed modes · hints · playbooks",
                HomeAction::Blitz,
            ),
            (
                "Exam Hall",
                "5 mock papers · worked solutions",
                HomeAction::Exams,
            ),
            (
                "Labs & Drills",
                "5 labs: trig → quaternions → graphs",
                HomeAction::Labs,
            ),
            (
                "Reference",
                "Formulas, algorithms, facts, examples",
                HomeAction::Reference,
            ),
            (
                "Data & Modding",
                "JSON banks · CLI tools · selftest",
                HomeAction::Data,
            ),
            (
                "Progress & Stats",
                "XP · streak · modes · recent runs",
                HomeAction::Stats,
            ),
        ];
        let mut sel = 0usize;
        loop {
            let (w, h) = term_size();
            let wide = w >= 96;
            let left_w = if wide { 48 } else { w };
            let right_w = if wide { w - left_w - 2 } else { w };
            let compact = h < 30;
            let mut menu_lines = Vec::new();
            for (i, (name, desc, _)) in items.iter().enumerate() {
                if i == sel {
                    menu_lines.push(format!(
                        "{} {}",
                        accent("▸"),
                        bold(&inv(&format!(" {}. {} ", i + 1, name)))
                    ));
                } else {
                    menu_lines.push(format!("  {} {}", dim(&format!("{}.", i + 1)), bold(name)));
                }
                menu_lines.push(format!("       {}", dim(desc)));
                if !compact && i + 1 < items.len() {
                    menu_lines.push(String::new());
                }
            }
            let menu = boxed(&accent("MENU"), &menu_lines, left_w);

            let (dxp, goal, pct) = self.store.daily_progress();
            let inner = right_w.saturating_sub(4);
            let mut overview = Vec::new();
            overview.push(format!(
                "{}  {}",
                bold("See the math."),
                violet("Then solve it.")
            ));
            overview.push(String::new());
            overview.push(format!("{}  {}/{} XP", bold("Daily goal"), dxp, goal));
            overview.push(format!(
                "{}  {}%",
                bar(pct, inner.saturating_sub(10).min(30), good),
                (pct * 100.0).round() as u32
            ));
            overview.push(format!(
                "{} {} XP · {} streak · {} solved",
                dim("Profile:"),
                self.store.p.xp,
                self.store.p.day_streak,
                self.store.p.solved
            ));
            overview.push(String::new());
            let exam_q: usize = self
                .data
                .exams
                .exams()
                .iter()
                .map(|e| e.questions.len())
                .sum();
            overview.push(dim("What's inside"));
            overview.push(format!(
                "  {} 9 blitz modes · adaptive tiers · playbooks",
                accent("◆")
            ));
            overview.push(format!(
                "  {} {} exams · {} q · worked solutions",
                accent("◆"),
                self.data.exams.exams().len(),
                exam_q
            ));
            overview.push(format!(
                "  {} {} labs · {} drills · formulas & facts",
                accent("◆"),
                self.data.labs.labs().len(),
                self.data.labs.task_count()
            ));
            overview.push(format!(
                "  {} {} playbook pages · moddable JSON data",
                accent("◆"),
                BLITZ_INFO.len() * self.data.playbooks.pages("gauss").len().max(1)
            ));
            overview.push(String::new());
            overview.push(format!(
                "{} {}",
                dim("Data:"),
                fit_ansi(&self.data.dir_label(), inner.saturating_sub(6))
            ));
            let over = boxed(&violet("OVERVIEW"), &overview, right_w);
            let mut body = vec![String::new()];
            if wide {
                body.extend(hjoin(&menu, left_w, &over));
            } else {
                body.extend(menu);
                body.extend(over);
            }
            if h >= 28 {
                body.push(String::new());
                body.push(format!(
                    "  {} 9 blitzes · 40 exam questions · 118 lab drills · zero browsers",
                    dim("Tip:")
                ));
            }
            self.draw(body, "↑/↓ or j/k select · Enter open · 1–6 jump · q quit");
            let key = poll_key(-1);
            match key {
                Key::CtrlC | Key::Char('q') | Key::Esc => {
                    if key == Key::CtrlC {
                        QUIT.store(true, Ordering::Relaxed);
                    }
                    return Ok(HomeAction::Quit);
                }
                Key::Up | Key::Char('k') => sel = (sel + items.len() - 1) % items.len(),
                Key::Down | Key::Char('j') => sel = (sel + 1) % items.len(),
                Key::Enter => return Ok(items[sel].2),
                Key::Char(c @ '1'..='6') => {
                    let idx = (c as u8 - b'1') as usize;
                    if idx < items.len() {
                        return Ok(items[idx].2);
                    }
                }
                _ => {}
            }
        }
    }

    // -----------------------------------------------------------------------
    // Generic scrolling view
    // -----------------------------------------------------------------------
    fn scroll_view(
        &self,
        heading: &[String],
        body: &[String],
        footer: &str,
        extra_keys: &[char],
    ) -> Result<Key, String> {
        let mut scroll = 0usize;
        loop {
            let (w, h) = term_size();
            let mut screen = self.header_lines(w);
            screen.extend(heading.iter().cloned());
            screen.push(rule(w));
            let used = screen.len() + 2;
            let view_h = h.saturating_sub(used).max(1);
            let max_scroll = body.len().saturating_sub(view_h);
            if scroll > max_scroll {
                scroll = max_scroll;
            }
            for i in 0..view_h {
                screen.push(body.get(scroll + i).cloned().unwrap_or_default());
            }
            let scroll_note = if max_scroll > 0 {
                format!("  [{}/{}]", (scroll + 1).min(body.len()), body.len())
            } else {
                String::new()
            };
            screen.push(rule(w));
            screen.push(fit_ansi(&format!("{footer}{}", dim(&scroll_note)), w));
            draw_lines(&screen);
            let key = poll_key(-1);
            match key {
                Key::CtrlC => {
                    QUIT.store(true, Ordering::Relaxed);
                    return Ok(Key::CtrlC);
                }
                Key::Esc | Key::Enter | Key::Char('q') => return Ok(key),
                Key::Up | Key::Char('k') => scroll = scroll.saturating_sub(1),
                Key::Down | Key::Char('j') => scroll = (scroll + 1).min(max_scroll),
                Key::PageUp => scroll = scroll.saturating_sub(view_h.saturating_sub(1)),
                Key::PageDown | Key::Char(' ') => {
                    scroll = (scroll + view_h.saturating_sub(1)).min(max_scroll)
                }
                Key::Home => scroll = 0,
                Key::End => scroll = max_scroll,
                Key::Char(c) if extra_keys.contains(&c) => return Ok(Key::Char(c)),
                _ => {}
            }
        }
    }

    fn message_screen(&self, title: &str, lines: &[String]) -> Result<(), String> {
        let mut body = vec![String::new(), format!("  {}", bold(title)), String::new()];
        for line in lines {
            body.extend(
                wrap_styled(line, term_size().0.saturating_sub(6), |l| l.to_string())
                    .into_iter()
                    .map(|l| format!("  {l}")),
            );
        }
        body.push(String::new());
        body.push(format!("  {}", dim("Press Enter or Esc to continue.")));
        self.draw(body, "Enter / Esc back");
        loop {
            match poll_key(-1) {
                Key::Enter | Key::Esc | Key::Char(' ') => break,
                Key::CtrlC => {
                    QUIT.store(true, Ordering::Relaxed);
                    break;
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Page through named pages, scrolling long pages with ↑/↓.
    fn pager_view(
        &self,
        title: &str,
        subtitle: &str,
        pages: &[(String, Vec<String>)],
    ) -> Result<(), String> {
        if pages.is_empty() {
            return Ok(());
        }
        let mut page = 0usize;
        let mut scroll = 0usize;
        loop {
            let (w, h) = term_size();
            let mut screen = self.header_lines(w);
            screen.push(format!(
                "  {}{}",
                bold(title),
                if subtitle.is_empty() {
                    String::new()
                } else {
                    format!("  {}", dim(subtitle))
                }
            ));
            let tabs: Vec<String> = pages
                .iter()
                .enumerate()
                .map(|(i, (label, _))| {
                    if i == page {
                        inv(&format!(" {} ", label))
                    } else {
                        dim(&format!(" {} ", label))
                    }
                })
                .collect();
            screen.push(format!("  {}  {}", dim("Pages:"), tabs.join(" ")));
            screen.push(rule(w));
            let used = screen.len() + 2;
            let view_h = h.saturating_sub(used).max(1);
            let inner = w.saturating_sub(6);
            let mut content: Vec<String> = Vec::new();
            for line in &pages[page].1 {
                if line.is_empty() {
                    content.push(String::new());
                } else {
                    for l in wrap_plain(line, inner) {
                        content.push(if l.is_empty() {
                            String::new()
                        } else {
                            format!("  {l}")
                        });
                    }
                }
            }
            let max_scroll = content.len().saturating_sub(view_h);
            if scroll > max_scroll {
                scroll = max_scroll;
            }
            for i in 0..view_h {
                screen.push(content.get(scroll + i).cloned().unwrap_or_default());
            }
            screen.push(rule(w));
            let note = if max_scroll > 0 {
                format!("  [{}/{}]", scroll + 1, content.len())
            } else {
                String::new()
            };
            screen.push(fit_ansi(
                &format!(
                    "PgUp/PgDn or ←/→ page · ↑/↓ scroll · Esc back{}",
                    dim(&note)
                ),
                w,
            ));
            draw_lines(&screen);
            let key = poll_key(-1);
            match key {
                Key::CtrlC => {
                    QUIT.store(true, Ordering::Relaxed);
                    return Ok(());
                }
                Key::Esc | Key::Char('q') => return Ok(()),
                Key::PageDown | Key::Right | Key::Tab | Key::Char(' ') | Key::Char('l') => {
                    page = (page + 1) % pages.len();
                    scroll = 0;
                }
                Key::PageUp | Key::Left | Key::BackTab | Key::Char('h') => {
                    page = (page + pages.len() - 1) % pages.len();
                    scroll = 0;
                }
                Key::Up | Key::Char('k') => scroll = scroll.saturating_sub(1),
                Key::Down | Key::Char('j') => scroll = (scroll + 1).min(max_scroll),
                Key::Home => scroll = 0,
                Key::End => scroll = max_scroll,
                _ => {}
            }
        }
    }

    // -----------------------------------------------------------------------
    // Blitz Arena
    // -----------------------------------------------------------------------
    fn blitz_flow(&mut self) -> Result<(), String> {
        let mut sel = 0usize;
        let mut dur_idx = 1usize;
        let mut pb_idx = 0usize;
        let durations = [180u32, 300, 600];
        loop {
            let (w, h) = term_size();
            let wide = w >= 92;
            let left_w = if wide { 46 } else { w };
            let right_w = if wide { w - left_w - 2 } else { w };
            let info: &BlitzModeInfo = &BLITZ_INFO[sel];

            let mut list_lines = Vec::new();
            for (i, m) in BLITZ_INFO.iter().enumerate() {
                let line = format!("{:>2}. {:<18} {}", i + 1, m.name, dim(m.short));
                if i == sel {
                    list_lines.push(format!("{} {}", accent("▸"), bold(&line)));
                } else {
                    list_lines.push(format!("  {line}"));
                }
            }
            let mut left = vec![format!(
                "{} {}",
                accent("MARATHON ARENA"),
                dim("· pick a blitz, choose a round, press Enter")
            )];
            left.extend(boxed(&bold("BLITZES"), &list_lines, left_w));

            // Right panel: selected mode details + playbook preview.
            let inner = right_w.saturating_sub(4);
            let mut det = Vec::new();
            det.push(format!("{}  {}", bold(info.name), dim(info.tag)));
            det.extend(wrap_styled(info.blurb, inner, |l| l.to_string()));
            det.push(String::new());
            let dur_labels: Vec<String> = durations
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    let lab = format!(" {} ", fmt_clock(*s as f64));
                    if i == dur_idx {
                        accent(&format!("[{lab}]"))
                    } else {
                        dim(&format!(" {lab} "))
                    }
                })
                .collect();
            det.push(format!(
                "{} {}   {}",
                dim("Round length:"),
                dur_labels.join(" "),
                dim("←/→")
            ));
            for p in info.points {
                det.extend(wrap_styled(&format!("• {p}"), inner, |l| l.to_string()));
            }
            det.push(String::new());
            let pages = self.data.playbooks.pages(info.id);
            let page_note = if pages.is_empty() {
                0
            } else {
                pb_idx % pages.len()
            };
            if let Some(page) = pages.get(page_note) {
                det.push(format!(
                    "{}  {}  {}",
                    violet("PLAYBOOK"),
                    bold(&page.label),
                    dim(&format!("({}/{}) · PgUp/PgDn", page_note + 1, pages.len()))
                ));
                let max_lines = h.saturating_sub(20).max(5);
                let mut count = 0usize;
                'pl: for line in &page.lines {
                    for l in wrap_plain(line, inner) {
                        det.push(l);
                        count += 1;
                        if count >= max_lines {
                            break 'pl;
                        }
                    }
                }
            }
            det.push(String::new());
            det.extend(wrap_styled(&format!("Tip: {}", info.tip), inner, |l| {
                dim(l)
            }));
            let right = boxed(&violet("DETAILS"), &det, right_w);

            let mut body = Vec::new();
            if wide {
                body.extend(hjoin(&left, left_w, &right));
            } else {
                body.extend(left);
                body.extend(right);
            }
            self.draw(
                body,
                "↑/↓ choose blitz · ←/→ duration · PgUp/PgDn playbook · Enter start · Esc home",
            );
            let key = poll_key(-1);
            match key {
                Key::CtrlC => {
                    QUIT.store(true, Ordering::Relaxed);
                    return Ok(());
                }
                Key::Esc | Key::Char('q') => return Ok(()),
                Key::Up | Key::Char('k') => sel = (sel + BLITZ_INFO.len() - 1) % BLITZ_INFO.len(),
                Key::Down | Key::Char('j') => sel = (sel + 1) % BLITZ_INFO.len(),
                Key::Left | Key::Char('h') => {
                    dur_idx = (dur_idx + durations.len() - 1) % durations.len()
                }
                Key::Right | Key::Char('l') | Key::Char('d') => {
                    dur_idx = (dur_idx + 1) % durations.len()
                }
                Key::PageUp | Key::Char('[') => {
                    let n = self.data.playbooks.pages(BLITZ_INFO[sel].id).len().max(1);
                    pb_idx = (pb_idx + n - 1) % n;
                }
                Key::PageDown | Key::Char(']') => {
                    let n = self.data.playbooks.pages(BLITZ_INFO[sel].id).len().max(1);
                    pb_idx = (pb_idx + 1) % n;
                }
                Key::Enter => {
                    let mode = BLITZ_INFO[sel].id.to_string();
                    let duration = durations[dur_idx];
                    let mut retry = true;
                    while retry {
                        let res = self.run_blitz(&mode, duration)?;
                        if quit_requested() {
                            return Ok(());
                        }
                        match res {
                            BlitzOutcome::Retry => retry = true,
                            BlitzOutcome::Exams => {
                                retry = false;
                                self.exams_flow()?;
                                if quit_requested() {
                                    return Ok(());
                                }
                            }
                            BlitzOutcome::Back => retry = false,
                        }
                    }
                }
                Key::Char(c @ '1'..='9') => {
                    let idx = (c as u8 - b'1') as usize;
                    if idx < BLITZ_INFO.len() {
                        sel = idx;
                    }
                }
                _ => {}
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn build_blitz_body(
        &self,
        info: &BlitzModeInfo,
        duration: u32,
        elapsed_secs: f64,
        task: &Task,
        stats: &BlitzStats,
        playbook_idx: usize,
        playbook: &[crate::data::PlaybookPage],
        buf: &str,
        local_msg: &str,
        feedback: Option<&Feedback>,
        auto_pending: bool,
        confirm: bool,
    ) -> Vec<String> {
        let (w, h) = term_size();
        let wide = w >= 96;
        let right_w = 38usize;
        let left_w = if wide { w - right_w - 2 } else { w };
        let inner = left_w.saturating_sub(4);
        let remaining = (duration as f64 - elapsed_secs).max(0.0);
        let timer = fmt_clock(remaining);
        let timer_s = if remaining <= 15.0 {
            bad(&timer)
        } else {
            accent(&timer)
        };
        let combo_raw = format!("×{}", stats.combo);
        let combo_label = format!("combo {}", warn(&combo_raw));
        let solved_raw = stats.solved.to_string();
        let solved_label = format!("solved {}", good(&solved_raw));
        let xp_raw = stats.xp.to_string();
        let xp_label = format!("XP {}", accent(&xp_raw));
        let tier_raw = format!("tier {} · {}", stats.level, tier_name(stats.level));
        let tier_label = dim(&tier_raw);
        let st_left = format!(
            "{}  {combo_label}  {solved_label}  {xp_label}  {tier_label}",
            bold(info.name)
        );
        let gap = w.saturating_sub(vlen(&st_left) + vlen(&timer) + 7);
        let runbar = if gap > 0 {
            format!("{st_left}{}{} {}", " ".repeat(gap), dim("time"), timer_s)
        } else {
            format!("{st_left}  {timer_s}")
        };
        let rail_w = w.saturating_sub(52).clamp(10, 44);
        let rail = format!(
            "{} {}  {}",
            dim("Momentum"),
            bar((stats.solved as f64 / 15.0).min(1.0), rail_w, good),
            dim(&format!(
                "{} solved · {} hints · acc {}",
                stats.solved,
                stats.attempts.saturating_sub(stats.solved),
                if stats.attempts == 0 {
                    "—".to_string()
                } else {
                    format!("{:.0}%", stats.accuracy)
                }
            ))
        );

        // Left: task card.
        let mut left = Vec::new();
        left.push(format!(
            "{}  {}  {}",
            dim(&format!("TASK {}", stats.solved + 1)),
            accent(&task.title.to_uppercase()),
            dim(&format!("Tier {} · {}", task.level, tier_name(task.level)))
        ));
        for l in wrap_plain(&task.instruction, inner) {
            left.push(bold(&l));
        }
        left.push(String::new());
        for raw in task_lines(task) {
            for l in wrap_plain(&raw, inner.saturating_sub(2)) {
                let centered = crate::util::center_plain(&l, inner);
                left.push(format!(" {}", bold(&centered)));
            }
        }
        left.push(String::new());
        left.push(format!("{} {}", dim("Fields"), accent(&fields_guide(task))));
        let input_line = if auto_pending {
            format!(
                "  {}",
                good("✓ Solved — loading the next task (Enter to skip the wait)")
            )
        } else {
            let cursor = if color_on() { "\x1b[7m \x1b[0m" } else { "_" };
            format!("{} {}{}", accent(">"), buf, cursor)
        };
        left.push(input_line);
        if !local_msg.is_empty() {
            left.push(format!("  {}", warn(local_msg)));
        }
        if let Some(fb) = feedback {
            left.push(String::new());
            let (color, mark): (fn(&str) -> String, &str) = match fb.tone {
                Tone::Ok => (good, "✓"),
                Tone::Hint => (warn, "!"),
                Tone::Solution => (bad, "◆"),
            };
            let mut content = Vec::new();
            for (i, l) in wrap_plain(&fb.title, inner.saturating_sub(4))
                .iter()
                .enumerate()
            {
                if i == 0 {
                    content.push(format!("{} {}", color(mark), bold(l)));
                } else {
                    content.push(bold(l));
                }
            }
            if !fb.meta.is_empty() {
                for l in wrap_plain(&fb.meta, inner.saturating_sub(4)) {
                    content.push(dim(&l));
                }
            }
            for raw in &fb.lines {
                for l in wrap_plain(raw, inner.saturating_sub(2)) {
                    content.push(l);
                }
            }
            left.extend(boxed(&color("FEEDBACK"), &content, left_w));
        }

        // Right: playbook + tier ladder + pace.
        let mut right = Vec::new();
        let inner_r = right_w.saturating_sub(4);
        if let Some(page) = playbook.get(playbook_idx) {
            let mut pb = Vec::new();
            pb.push(format!(
                "{}  {}",
                bold(&page.label),
                dim(&format!(
                    "{}/{} · PgUp/PgDn",
                    playbook_idx + 1,
                    playbook.len()
                ))
            ));
            pb.push(String::new());
            for line in &page.lines {
                if line.is_empty() {
                    pb.push(String::new());
                } else {
                    pb.extend(wrap_plain_lines(line, inner_r));
                }
            }
            right.extend(boxed(&violet("PLAYBOOK"), &pb, right_w));
            right.push(String::new());
        }
        let mut tier = Vec::new();
        for (i, name) in ["Foundation", "Flow", "Overdrive"].iter().enumerate() {
            let t = (i + 1) as u8;
            let line = format!(
                "{} Tier {} · {}",
                if t == stats.level {
                    "●"
                } else if t < stats.level {
                    "◉"
                } else {
                    "○"
                },
                t,
                name
            );
            if t == stats.level {
                tier.push(accent(&line));
            } else if t < stats.level {
                tier.push(good(&line));
            } else {
                tier.push(dim(&line));
            }
        }
        let to_next = if stats.level >= 3 {
            if stats.level_streak >= 2 {
                "Overdrive maxed — stay sharp".to_string()
            } else {
                format!(
                    "{} first-try solve(s) to hold Overdrive",
                    2 - stats.level_streak
                )
            }
        } else {
            format!("{} first-try solve(s) to tier up", 2 - stats.level_streak)
        };
        tier.push(dim(&to_next));
        tier.push(String::new());
        tier.push(format!(
            "Accuracy      {}",
            if stats.attempts == 0 {
                "—".into()
            } else {
                format!("{:.1}%", stats.accuracy)
            }
        ));
        tier.push(format!("Best combo    ×{}", stats.best_combo));
        tier.push(format!(
            "First-try     {}/{}",
            stats.first_try, stats.solved
        ));
        right.extend(boxed(&cyan("ADAPTIVE TIER"), &tier, right_w));
        right.push(String::new());
        let keys = vec![
            "Enter   check / next".to_string(),
            "A B C…  fields (multi-field: type values in order)".to_string(),
            "Tab     insert space between values".to_string(),
            "PgUp/Dn playbook pages".to_string(),
            "Esc     leave run".to_string(),
        ];
        right.extend(boxed(&dim("KEYS"), &keys, right_w));

        let mut body = vec![runbar, rail, String::new()];
        if wide {
            body.extend(hjoin(&left, left_w, &right));
        } else {
            // Narrow: task + feedback only; playbook page title stays in the footer.
            body.extend(left);
        }
        if confirm {
            body.push(String::new());
            body.push(format!(
                "  {}",
                bad("Leave this blitz?  y = leave (not saved) · n / Esc = keep going")
            ));
        }
        let _ = h;
        body
    }

    fn run_blitz(&mut self, mode_id: &str, duration: u32) -> Result<BlitzOutcome, String> {
        let info = *mode_info(mode_id).ok_or_else(|| format!("unknown mode {mode_id}"))?;
        let mut store = BlitzStore::new();
        let start = match store.start(StartRequest {
            mode: mode_id.to_string(),
            duration_secs: Some(duration),
            seed: None,
        }) {
            Ok(s) => s,
            Err(e) => {
                self.message_screen("Could not start blitz", &[e.message])?;
                return Ok(BlitzOutcome::Back);
            }
        };
        let session_id = start.session_id;
        let mut task = start.task.task;
        let started = Instant::now();
        let mut task_shown = Instant::now();
        let playbooks: Vec<crate::data::PlaybookPage> = self.data.playbooks.pages(mode_id).to_vec();
        let mut playbook_idx = 0usize;
        let mut buf = String::new();
        let mut local_msg = String::new();
        let mut feedback: Option<Feedback> = None;
        let mut auto_next: Option<(Task, Instant)> = None;
        let mut misses: Vec<MissRec> = Vec::new();
        let mut stats = BlitzStats {
            level: 1,
            ..Default::default()
        };
        let mut confirm = false;
        let mut last_secs = u32::MAX;
        let mut dirty = true;

        let summary: BlitzSummary = 'outer: loop {
            let elapsed = started.elapsed().as_secs_f64();
            let remaining = duration as f64 - elapsed;
            if remaining <= 0.0 {
                break 'outer store.finish(&session_id).map_err(|e| e.message)?;
            }
            if let Some((_, at)) = &auto_next
                && at.elapsed() >= Duration::from_millis(700)
            {
                let (next, _) = auto_next.take().unwrap();
                task = next;
                task_shown = Instant::now();
                feedback = None;
                buf.clear();
                local_msg.clear();
                dirty = true;
            }
            let secs_left = remaining.ceil() as u32;
            if dirty || secs_left != last_secs {
                let body = self.build_blitz_body(
                    &info,
                    duration,
                    elapsed,
                    &task,
                    &stats,
                    playbook_idx,
                    &playbooks,
                    &buf,
                    &local_msg,
                    feedback.as_ref(),
                    auto_next.is_some(),
                    confirm,
                );
                let footer = if confirm {
                    "y leave · n stay"
                } else if term_size().0 >= 96 && playbook_idx < playbooks.len() {
                    "Enter check/next · Tab space · PgUp/PgDn playbook · S finish early · Esc exit"
                } else {
                    "Enter check/next · Tab space · S finish early · Esc exit"
                };
                self.draw(body, footer);
                last_secs = secs_left;
                dirty = false;
            }
            let timeout = if auto_next.is_some() { 35 } else { 150 };
            let key = poll_key(timeout);
            if key == Key::None {
                continue;
            }
            dirty = true;
            if key == Key::CtrlC {
                QUIT.store(true, Ordering::Relaxed);
                return Ok(BlitzOutcome::Back);
            }
            if confirm {
                match key {
                    Key::Char('y') | Key::Char('Y') => {
                        // Save XP earned so far? Simpler and honest: leaving early discards the run.
                        return Ok(BlitzOutcome::Back);
                    }
                    _ => {
                        confirm = false;
                        continue;
                    }
                }
            }
            match key {
                Key::Esc => {
                    if stats.attempts == 0 {
                        return Ok(BlitzOutcome::Back);
                    }
                    confirm = true;
                }
                Key::PageUp | Key::Left | Key::Char('[') => {
                    if !playbooks.is_empty() {
                        playbook_idx = (playbook_idx + playbooks.len() - 1) % playbooks.len();
                    }
                }
                Key::PageDown | Key::Right | Key::Char(']') => {
                    if !playbooks.is_empty() {
                        playbook_idx = (playbook_idx + 1) % playbooks.len();
                    }
                }
                Key::Char('S') => {
                    break 'outer store.finish(&session_id).map_err(|e| e.message)?;
                }
                Key::Enter => {
                    if let Some((next, _)) = auto_next.take() {
                        task = next;
                        task_shown = Instant::now();
                        feedback = None;
                        buf.clear();
                        local_msg.clear();
                        continue;
                    }
                    let raw = buf.trim().to_string();
                    if raw.is_empty() {
                        continue;
                    }
                    let answers: Vec<String> = if task.fields.len() <= 1 {
                        vec![raw.clone()]
                    } else {
                        split_answer_tokens(&raw)
                    };
                    if task.fields.len() > 1 && answers.len() != task.fields.len() {
                        local_msg = format!(
                            "Need {} values ({}), got {} — separate values with spaces or commas.",
                            task.fields.len(),
                            fields_guide(&task),
                            answers.len()
                        );
                        continue;
                    }
                    let elapsed_ms = (task_shown.elapsed().as_millis() as u64).clamp(1, 3_600_000);
                    let resp = match store.answer(AnswerRequest {
                        session_id: session_id.clone(),
                        task_id: task.id.clone(),
                        answer: answers.clone(),
                        elapsed_ms: Some(elapsed_ms),
                    }) {
                        Ok(r) => r,
                        Err(e) => {
                            local_msg = e.message;
                            continue;
                        }
                    };
                    if resp.late || resp.finished {
                        break 'outer store.finish(&session_id).map_err(|e| e.message)?;
                    }
                    stats.combo = resp.combo;
                    stats.best_combo = resp.best_combo;
                    stats.xp = resp.xp_total;
                    stats.solved = resp.solved;
                    stats.attempts = resp.attempts;
                    stats.first_try = resp.first_try_solved;
                    stats.level = resp.level;
                    stats.level_streak = resp.level_streak;
                    stats.accuracy = resp.accuracy;
                    if !resp.correct {
                        let shown = raw.clone();
                        let rec = MissRec {
                            task: task.clone(),
                            order: misses
                                .iter()
                                .find(|m| m.task.id == task.id)
                                .map(|m| m.order)
                                .unwrap_or(misses.len()),
                            wrong_answers: {
                                let mut w = misses
                                    .iter()
                                    .find(|m| m.task.id == task.id)
                                    .map(|m| m.wrong_answers.clone())
                                    .unwrap_or_default();
                                w.push(shown);
                                w
                            },
                            hint: resp.hint.clone(),
                            expected: if resp.show_solution {
                                Some(resp.expected.clone())
                            } else {
                                misses
                                    .iter()
                                    .find(|m| m.task.id == task.id)
                                    .and_then(|m| m.expected.clone())
                            },
                            explanation: if resp.show_solution {
                                Some(resp.explanation.clone())
                            } else {
                                misses
                                    .iter()
                                    .find(|m| m.task.id == task.id)
                                    .and_then(|m| m.explanation.clone())
                            },
                            solved_later: false,
                            total_attempts: resp.attempts_on_task,
                        };
                        let order = rec.order;
                        if let Some(existing) = misses.iter_mut().find(|m| m.task.id == task.id) {
                            *existing = rec;
                        } else {
                            misses.push(rec);
                        }
                        let _ = order;
                        if resp.show_solution {
                            feedback = Some(Feedback {
                                tone: Tone::Solution,
                                title: "Worked answer unlocked — type it in to finish".into(),
                                meta: "combo reset · task stays open".into(),
                                lines: vec![
                                    format!("Answer: {}", expected_display(&resp.expected)),
                                    resp.explanation.clone(),
                                ],
                            });
                        } else {
                            feedback = Some(Feedback {
                                tone: Tone::Hint,
                                title: "Not quite — quick nudge".into(),
                                meta: "combo reset · task stays open".into(),
                                lines: vec![resp.hint.clone()],
                            });
                        }
                        buf.clear();
                        local_msg.clear();
                        task_shown = Instant::now();
                    } else {
                        if let Some(m) = misses.iter_mut().find(|m| m.task.id == task.id) {
                            m.expected = Some(resp.expected.clone());
                            m.explanation = Some(resp.explanation.clone());
                            m.solved_later = true;
                            m.total_attempts = resp.attempts_on_task;
                        }
                        let first_try = resp.attempts_on_task == 1;
                        let meta = if first_try {
                            let mut parts = vec![format!("+{} XP", resp.xp_gained)];
                            if resp.combo >= 2 {
                                parts.push(format!("combo ×{}", resp.combo));
                            }
                            parts.join(" · ")
                        } else {
                            format!("+{} XP · retry solve", resp.xp_gained)
                        };
                        feedback = Some(Feedback {
                            tone: Tone::Ok,
                            title: if first_try {
                                "Correct!".into()
                            } else {
                                "Solved — hint applied.".into()
                            },
                            meta,
                            lines: vec![resp.explanation.clone()],
                        });
                        buf.clear();
                        local_msg.clear();
                        if let Some(next) = resp.next_task {
                            auto_next = Some((next.task, Instant::now()));
                        } else {
                            break 'outer store.finish(&session_id).map_err(|e| e.message)?;
                        }
                    }
                }
                Key::Backspace => {
                    buf.pop();
                }
                Key::CtrlU => buf.clear(),
                Key::Tab => {
                    if auto_next.is_none() && !buf.ends_with(' ') && buf.chars().count() < 46 {
                        buf.push(' ');
                    }
                }
                Key::Char(c) if auto_next.is_none() => {
                    let allowed = c.is_ascii_digit()
                        || matches!(c, '-' | '−' | '.' | '/' | ' ' | ',' | '(' | ')' | ';');
                    if allowed && buf.chars().count() < 48 {
                        buf.push(c);
                    }
                }
                _ => {}
            }
        };

        // Persist progress and show summary.
        self.store.record_blitz(
            &summary.mode,
            summary.solved,
            summary.attempts,
            summary.accuracy,
            summary.best_combo,
            summary.xp,
            summary.duration_secs,
        );
        self.blitz_summary_flow(&summary, &misses, &info, duration)
    }

    fn blitz_summary_flow(
        &mut self,
        summary: &BlitzSummary,
        misses: &[MissRec],
        info: &BlitzModeInfo,
        duration: u32,
    ) -> Result<BlitzOutcome, String> {
        let heading = vec![
            String::new(),
            format!(
                "  {}  {}  {}",
                accent("MARATHON COMPLETE"),
                dim("·"),
                bold(&format!("{} · {}", info.name, fmt_clock(duration as f64)))
            ),
            format!("  {}", bold(&summary.rank)),
            format!(
                "  Solved {}  ·  first-try {}  ·  accuracy {:.1}%  ·  best combo ×{}  ·  XP +{}  ·  tier {}",
                summary.solved,
                summary.first_try_solved,
                summary.accuracy,
                summary.best_combo,
                summary.xp,
                summary.level
            ),
        ];
        let mut body: Vec<String> = Vec::new();
        body.push(format!(
            "  {} Bronze {} · Silver {} · Gold {}   {} {} XP total",
            dim("Pace:"),
            summary.targets.bronze,
            summary.targets.silver,
            summary.targets.gold,
            dim("·"),
            self.store.p.xp
        ));
        body.push(String::new());
        if !summary.by_kind.is_empty() {
            body.push(format!("  {}", bold("SKILL SPLIT")));
            for k in &summary.by_kind {
                let bar_w = 22usize;
                body.push(format!(
                    "    {:<26} {}/{}  {:>5.1}%  {}  {}",
                    k.label,
                    k.correct,
                    k.attempts,
                    k.accuracy,
                    bar(k.accuracy / 100.0, bar_w, good),
                    dim(&fmt_tenths(k.avg_time_ms))
                ));
            }
            body.push(String::new());
        }
        if !summary.coach.is_empty() {
            body.push(format!("  {}", bold("COACH")));
            for c in &summary.coach {
                for (i, l) in wrap_plain(c, term_size().0.saturating_sub(10))
                    .iter()
                    .enumerate()
                {
                    body.push(format!("    {}{}", if i == 0 { "• " } else { "  " }, l));
                }
            }
            body.push(String::new());
        }
        body.push(format!(
            "  {} {}",
            bold("WORKED REVIEW"),
            dim(&format!("({} task(s) needed a hint)", misses.len()))
        ));
        if misses.is_empty() {
            if summary.solved > 0 {
                body.push(format!(
                    "    {}",
                    good("No hints needed — every solved task was first-try.")
                ));
            } else {
                body.push(format!(
                    "    {}",
                    dim("Nothing to review yet — start a fresh run and put a task on the board.")
                ));
            }
        } else {
            for (i, m) in misses.iter().enumerate() {
                body.push(String::new());
                body.push(format!(
                    "    {} {}",
                    bad(&format!("{}.", i + 1)),
                    bold(&m.task.title)
                ));
                for raw in task_lines(&m.task) {
                    for l in wrap_plain(&raw, term_size().0.saturating_sub(14)) {
                        body.push(format!("         {l}"));
                    }
                }
                body.push(format!(
                    "         Your answer(s): {}",
                    bad(&m.wrong_answers.join(" → "))
                ));
                match &m.expected {
                    Some(exp) => body.push(format!(
                        "         Correct answer: {}",
                        good(&expected_display(exp))
                    )),
                    None => body.push(format!(
                        "         Correct answer: {}",
                        dim("not revealed (first miss only)")
                    )),
                }
                body.push(format!(
                    "         Status: {}",
                    if m.solved_later {
                        format!("solved after {} attempt(s)", m.total_attempts)
                    } else {
                        "not solved before time ran out".into()
                    }
                ));
                for (j, l) in wrap_plain(
                    &format!("Hint: {}", m.hint),
                    term_size().0.saturating_sub(14),
                )
                .iter()
                .enumerate()
                {
                    body.push(format!(
                        "         {}{}",
                        if j == 0 { "" } else { "      " },
                        l
                    ));
                }
                if let Some(exp) = &m.explanation {
                    for (j, l) in
                        wrap_plain(&format!("Worked: {exp}"), term_size().0.saturating_sub(14))
                            .iter()
                            .enumerate()
                    {
                        body.push(format!(
                            "         {}{}",
                            if j == 0 { "" } else { "        " },
                            l
                        ));
                    }
                }
            }
        }
        body.push(String::new());
        let key = self.scroll_view(
            &heading,
            &body,
            "↑/↓ scroll · Enter back to arena · r run it back · e exam hall",
            &['r', 'e'],
        )?;
        match key {
            Key::Char('r') => Ok(BlitzOutcome::Retry),
            Key::Char('e') => Ok(BlitzOutcome::Exams),
            _ => Ok(BlitzOutcome::Back),
        }
    }

    // -----------------------------------------------------------------------
    // Exam Hall
    // -----------------------------------------------------------------------
    fn exams_flow(&mut self) -> Result<(), String> {
        let mut sel = 0usize;
        loop {
            let exams = self.data.exams.exams();
            if exams.is_empty() {
                self.message_screen("Exam Hall", &["No exam papers loaded.".into()])?;
                return Ok(());
            }
            if sel >= exams.len() {
                sel = exams.len() - 1;
            }
            let (w, h) = term_size();
            let wide = w >= 96;
            let left_w = if wide { 50 } else { w };
            let right_w = if wide { w - left_w - 2 } else { w };
            let mut list = Vec::new();
            for (i, e) in exams.iter().enumerate() {
                let line = format!("{:>2}. {:<26} {} q", i + 1, e.title, e.questions.len());
                if i == sel {
                    list.push(format!("{} {}", accent("▸"), bold(&line)));
                } else {
                    list.push(format!("  {line}"));
                }
                let best = self.store.p.best_exams.get(&e.id).copied();
                let meta = format!(
                    "    {} · {} min · {} · {}",
                    e.difficulty,
                    e.duration_minutes,
                    e.topics.join(" · "),
                    best.map(|b| format!("best {:.0}%", b))
                        .unwrap_or_else(|| "not attempted".into())
                );
                list.extend(
                    wrap_plain(&meta, left_w.saturating_sub(5))
                        .into_iter()
                        .map(|l| dim(&format!("  {l}"))),
                );
                if i + 1 < exams.len() {
                    list.push(String::new());
                }
            }
            let left = boxed(&accent("EXAM PAPERS"), &list, left_w);
            let e = &exams[sel];
            let inner = right_w.saturating_sub(4);
            let mut det = Vec::new();
            det.push(bold(&e.title));
            det.extend(wrap_plain(&e.subtitle, inner).into_iter().map(|l| dim(&l)));
            det.push(String::new());
            det.extend(wrap_plain(&e.description, inner));
            det.push(String::new());
            det.push(format!(
                "{} {} min · {} questions · {}",
                dim("Format:"),
                e.duration_minutes,
                e.questions.len(),
                e.difficulty
            ));
            det.extend(
                wrap_plain(&format!("Source: {}", e.source), inner)
                    .into_iter()
                    .map(|l| dim(&l)),
            );
            det.extend(wrap_plain(
                &format!("Topics: {}", e.topics.join(" · ")),
                inner,
            ));
            if let Some(b) = self.store.p.best_exams.get(&e.id) {
                det.push(format!("{} {:.1}%", dim("Personal best:"), b));
            }
            det.push(String::new());
            for l in wrap_plain(
                "Inside: hints, the formula sheet, instant checking with worked solutions and suggestions on every question, then a full diagnostic report.",
                inner,
            ) {
                det.push(dim(&l));
            }
            let right = boxed(&violet("PAPER DETAILS"), &det, right_w);
            let mut body = vec![
                String::new(),
                format!(
                    "  {} {}",
                    accent("EXAM HALL"),
                    dim(
                        "· sit a paper under the clock; every answer is marked with a worked solution"
                    )
                ),
            ];
            if wide {
                body.extend(hjoin(&left, left_w, &right));
            } else {
                body.extend(left);
                body.extend(right);
            }
            let _ = h;
            self.draw(body, "↑/↓ choose paper · Enter sit exam · Esc home");
            match poll_key(-1) {
                Key::CtrlC => {
                    QUIT.store(true, Ordering::Relaxed);
                    return Ok(());
                }
                Key::Esc | Key::Char('q') => return Ok(()),
                Key::Up | Key::Char('k') => sel = (sel + exams.len() - 1) % exams.len(),
                Key::Down | Key::Char('j') => sel = (sel + 1) % exams.len(),
                Key::Char(c @ '1'..='9') => {
                    let idx = (c as u8 - b'1') as usize;
                    if idx < exams.len() {
                        sel = idx;
                    }
                }
                Key::Enter => {
                    let exam = exams[sel].clone();
                    let mut again = true;
                    while again {
                        let outcome = self.exam_run_flow(exam.clone())?;
                        if quit_requested() {
                            return Ok(());
                        }
                        again = matches!(outcome, ExamOutcome::Retry);
                    }
                }
                _ => {}
            }
        }
    }

    fn exam_run_flow(&mut self, exam: Exam) -> Result<ExamOutcome, String> {
        let n = exam.questions.len();
        if n == 0 {
            return Ok(ExamOutcome::Back);
        }
        let mut idx = 0usize;
        let mut answers: Vec<String> = vec![String::new(); n];
        let mut responses: Vec<Option<CheckResponse>> = vec![None; n];
        let mut hints_shown: Vec<usize> = vec![0; n];
        let mut buf = String::new();
        let mut scroll = 0usize;
        let mut show_formula = false;
        let mut formula_scroll = 0usize;
        let mut confirm_exit = false;
        let started = Instant::now();
        let mut finish_paper = false;

        while !finish_paper {
            let (w, h) = term_size();
            let inner = w.saturating_sub(6);

            if show_formula {
                let mut content: Vec<String> = Vec::new();
                for sec in &exam.formula_sheet {
                    content.push(String::new());
                    content.push(format!("  {}", accent(&sec.title)));
                    for line in &sec.lines {
                        for l in wrap_plain(&tex::render(line), inner.saturating_sub(2)) {
                            content.push(format!("    {l}"));
                        }
                    }
                }
                let mut screen = self.header_lines(w);
                screen.push(String::new());
                screen.push(format!(
                    "  {}  {}",
                    bold("FORMULA SHEET"),
                    dim(&format!("· {}", exam.title))
                ));
                screen.push(rule(w));
                let used = screen.len() + 2;
                let view_h = h.saturating_sub(used).max(3);
                let max_scroll = content.len().saturating_sub(view_h);
                if formula_scroll > max_scroll {
                    formula_scroll = max_scroll;
                }
                for i in 0..view_h {
                    screen.push(content.get(formula_scroll + i).cloned().unwrap_or_default());
                }
                screen.push(rule(w));
                let note = if max_scroll > 0 {
                    format!("  [{}/{}]", formula_scroll + 1, content.len())
                } else {
                    String::new()
                };
                screen.push(fit_ansi(
                    &format!("↑/↓ scroll · PgUp/PgDn page · f / Esc close{note}"),
                    w,
                ));
                draw_lines(&screen);
                match poll_key(-1) {
                    Key::CtrlC => {
                        QUIT.store(true, Ordering::Relaxed);
                        return Ok(ExamOutcome::Back);
                    }
                    Key::Esc | Key::Char('f') | Key::Enter | Key::Char('q') => show_formula = false,
                    Key::Up | Key::Char('k') => formula_scroll = formula_scroll.saturating_sub(1),
                    Key::Down | Key::Char('j') => {
                        formula_scroll = (formula_scroll + 1).min(max_scroll)
                    }
                    Key::PageUp => {
                        formula_scroll = formula_scroll.saturating_sub(view_h.saturating_sub(1))
                    }
                    Key::PageDown | Key::Char(' ') => {
                        formula_scroll = (formula_scroll + view_h.saturating_sub(1)).min(max_scroll)
                    }
                    Key::Home => formula_scroll = 0,
                    Key::End => formula_scroll = max_scroll,
                    _ => {}
                }
                continue;
            }

            let q = &exam.questions[idx];
            let resp = responses[idx].as_ref();
            let checked = resp.is_some();
            let elapsed = started.elapsed().as_secs();
            let answered_count = answers.iter().filter(|a| !a.trim().is_empty()).count();
            let dots: String = (0..n)
                .map(|i| {
                    if i == idx {
                        accent("◉")
                    } else if answers[i].trim().is_empty() {
                        dim("○")
                    } else {
                        good("●")
                    }
                })
                .collect::<Vec<_>>()
                .join(" ");
            let last = idx + 1 == n;

            let mut content: Vec<String> = Vec::new();
            for l in wrap_plain(&tex::render(&q.prompt), inner) {
                if l.is_empty() {
                    content.push(String::new());
                } else {
                    content.push(format!("  {}", bold(&l)));
                }
            }
            if let Some(fig) = &q.figure {
                for l in wrap_plain(&format!("Figure: {}", tex::render(fig)), inner) {
                    content.push(format!("  {}", dim(&l)));
                }
            }
            let picked_letter = {
                let src = if checked {
                    answers[idx].as_str()
                } else {
                    buf.as_str()
                };
                src.trim().chars().next().map(|c| c.to_ascii_uppercase())
            };
            if let Some(opts) = &q.options {
                content.push(String::new());
                for (oi, opt) in opts.iter().enumerate() {
                    let letter = letter_for(oi);
                    let text = format!("{}) {}", letter, tex::render(opt));
                    let is_picked = picked_letter == Some(letter);
                    let correct_idx = resp
                        .and_then(|r| r.expected_choice_index)
                        .or(q.answer_index);
                    let raw_line = if let Some(r) = resp {
                        if Some(oi) == correct_idx {
                            format!(" ✓ {text}")
                        } else if is_picked && !r.correct {
                            format!(" ✗ {text}")
                        } else {
                            format!("   {text}")
                        }
                    } else if is_picked {
                        format!(" ▸ {text}")
                    } else {
                        format!("   {text}")
                    };
                    let styled: Vec<String> = wrap_plain(&raw_line, inner.saturating_sub(2))
                        .into_iter()
                        .map(|l| {
                            if let Some(r) = resp {
                                if Some(oi) == correct_idx {
                                    format!("  {}", good(&l))
                                } else if is_picked && !r.correct {
                                    format!("  {}", bad(&l))
                                } else {
                                    format!("  {l}")
                                }
                            } else if is_picked {
                                format!("  {}", accent(&l))
                            } else {
                                format!("  {l}")
                            }
                        })
                        .collect();
                    content.extend(styled);
                }
            }
            if !q.hints.is_empty() && hints_shown[idx] > 0 {
                content.push(String::new());
                let mut hc = Vec::new();
                for hint in q.hints.iter().take(hints_shown[idx]) {
                    for (i, l) in wrap_plain(&tex::render(hint), inner.saturating_sub(4))
                        .iter()
                        .enumerate()
                    {
                        hc.push(format!("{}{}", if i == 0 { "• " } else { "  " }, l));
                    }
                }
                let box_lines = boxed(&warn("HINTS"), &hc, w.saturating_sub(2));
                content.extend(box_lines.into_iter().map(|l| format!(" {l}")));
            }
            if let Some(r) = resp {
                content.push(String::new());
                let mut fc: Vec<String> = Vec::new();
                fc.push(format!(
                    "Your answer: {}",
                    bold(&tex::render(&r.your_display))
                ));
                fc.push(format!(
                    "Expected:    {}",
                    bold(&tex::render(&r.expected_display))
                ));
                for l in wrap_plain(
                    &format!("Suggestion: {}", tex::render(&r.suggestion)),
                    inner.saturating_sub(4),
                ) {
                    fc.push(l);
                }
                fc.push(String::new());
                fc.push(bold("Worked solution"));
                for l in wrap_plain(&tex::render(&r.solution), inner.saturating_sub(4)) {
                    fc.push(l);
                }
                let border: fn(&str) -> String = if r.correct { good } else { bad };
                let title = border(if r.correct {
                    "✓ CORRECT"
                } else {
                    "✗ NOT QUITE"
                });
                let box_lines = boxed(&title, &fc, w.saturating_sub(2));
                content.extend(box_lines.into_iter().map(|l| format!(" {l}")));
            }

            let cursor = if color_on() { "\x1b[7m \x1b[0m" } else { "_" };
            let input_line = if q.qtype == "choice" {
                let max_l = letter_for(
                    q.options
                        .as_ref()
                        .map(|o| o.len())
                        .unwrap_or(1)
                        .saturating_sub(1),
                );
                if checked {
                    if last {
                        format!(
                            "  {}  Enter to grade the paper · press A–{} to change this answer",
                            good("✓ Checked"),
                            max_l
                        )
                    } else {
                        format!(
                            "  {}  Enter for next question · press A–{} to change this answer",
                            good("✓ Checked"),
                            max_l
                        )
                    }
                } else {
                    format!(
                        "  {} {}",
                        accent("Choice:"),
                        bold(&format!("press A–{} to answer · Enter skips", max_l))
                    )
                }
            } else if checked {
                if last {
                    format!(
                        "  {}  Enter to grade the paper · e to edit this answer",
                        good("✓ Checked")
                    )
                } else {
                    format!(
                        "  {}  Enter for next question · e to edit this answer",
                        good("✓ Checked")
                    )
                }
            } else {
                format!("  {} {}{}", accent(">"), buf, cursor)
            };
            let hint_line = format!(
                "  {} {}/{}  ·  {} formula sheet  ·  {} move questions  ·  {} grade paper  ·  {} leave",
                dim("h hint"),
                hints_shown[idx],
                q.hints.len(),
                dim("f"),
                dim("PgUp/PgDn"),
                dim("q"),
                dim("Esc")
            );
            let heading = vec![
                String::new(),
                format!(
                    "  {}  {}",
                    bold(&exam.title),
                    dim(&format!(
                        "· {} min · {} · {}",
                        exam.duration_minutes, q.topic, q.skill
                    ))
                ),
                format!(
                    "  {} {}   {} {}/{}   {} {}   {} {}   {} {}",
                    dim("Q"),
                    accent(&format!("{}/{}", idx + 1, n)),
                    dim("Answered"),
                    answered_count,
                    n,
                    dim("Time"),
                    accent(&fmt_clock(elapsed as f64)),
                    dim("Map"),
                    dots,
                    dim("Difficulty"),
                    q.difficulty
                ),
            ];
            let chrome = 2 + heading.len() + 1 + 2 + 1 + 1;
            let view_h = h.saturating_sub(chrome).max(3);
            let max_scroll = content.len().saturating_sub(view_h);
            if scroll > max_scroll {
                scroll = max_scroll;
            }
            let mut screen = self.header_lines(w);
            screen.extend(heading);
            screen.push(rule(w));
            let view_h = view_h.min(h.saturating_sub(screen.len() + 4).max(1));
            let max_scroll = content.len().saturating_sub(view_h);
            if scroll > max_scroll {
                scroll = max_scroll;
            }
            for i in 0..view_h {
                screen.push(content.get(scroll + i).cloned().unwrap_or_default());
            }
            screen.push(rule(w));
            screen.push(fit_ansi(&input_line, w));
            screen.push(fit_ansi(&hint_line, w));
            screen.push(rule(w));
            let footer = if confirm_exit {
                bad("Leave this paper? Your answers will not be saved.  y = leave · n / Esc = stay")
            } else if max_scroll > 0 {
                format!(
                    "↑/↓ scroll ({}-{} of {})  ·  Enter check/next  ·  q grade",
                    scroll + 1,
                    (scroll + view_h).min(content.len()),
                    content.len()
                )
            } else if checked && last {
                "Enter grades the paper · e edit (numeric) · A–D change (choice) · q grade now · Esc leave".to_string()
            } else {
                "Enter check / next / skip · h hint · f formula sheet · PgUp/PgDn move · q grade · Esc leave".to_string()
            };
            screen.push(fit_ansi(&footer, w));
            draw_lines(&screen);

            let key = poll_key(-1);
            if key == Key::CtrlC {
                QUIT.store(true, Ordering::Relaxed);
                return Ok(ExamOutcome::Back);
            }
            if confirm_exit {
                match key {
                    Key::Char('y') | Key::Char('Y') => return Ok(ExamOutcome::Back),
                    _ => {
                        confirm_exit = false;
                        continue;
                    }
                }
            }
            match key {
                Key::Esc => {
                    let touched = answers.iter().any(|a| !a.trim().is_empty())
                        || responses.iter().any(|r| r.is_some())
                        || !buf.trim().is_empty();
                    if touched {
                        confirm_exit = true;
                    } else {
                        return Ok(ExamOutcome::Back);
                    }
                }
                Key::Char('f') | Key::Char('F') => {
                    show_formula = true;
                    formula_scroll = 0;
                }
                Key::Char('h') | Key::Char('H') => {
                    if !q.hints.is_empty() {
                        let cur = &mut hints_shown[idx];
                        *cur = if *cur >= q.hints.len() { 0 } else { *cur + 1 };
                        scroll = 0;
                    }
                }
                Key::Char('q') => {
                    finish_paper = true;
                }
                Key::Up | Key::Char('k') => scroll = scroll.saturating_sub(1),
                Key::Down | Key::Char('j') => scroll = (scroll + 1).min(max_scroll),
                Key::Home => scroll = 0,
                Key::End => scroll = max_scroll,
                Key::PageUp | Key::BackTab => {
                    if responses[idx].is_none() && q.qtype == "numeric" {
                        answers[idx] = buf.trim().to_string();
                    }
                    if idx > 0 {
                        idx -= 1;
                        buf = answers[idx].clone();
                        scroll = 0;
                    }
                }
                Key::PageDown | Key::Tab => {
                    if responses[idx].is_none() && q.qtype == "numeric" {
                        answers[idx] = buf.trim().to_string();
                    }
                    if idx + 1 < n {
                        idx += 1;
                        buf = answers[idx].clone();
                        scroll = 0;
                    }
                }
                Key::Enter => {
                    if checked {
                        if last {
                            finish_paper = true;
                        } else {
                            idx += 1;
                            buf = answers[idx].clone();
                            scroll = 0;
                        }
                    } else if q.qtype == "numeric" {
                        let ans = buf.trim().to_string();
                        if ans.is_empty() {
                            answers[idx].clear();
                            if last {
                                finish_paper = true;
                            } else {
                                idx += 1;
                                buf = answers[idx].clone();
                                scroll = 0;
                            }
                        } else {
                            answers[idx] = ans.clone();
                            let res = check_question(
                                &exam,
                                CheckRequest {
                                    question_id: q.id.clone(),
                                    answer: ans,
                                },
                            )
                            .map_err(|(_, m)| m)?;
                            responses[idx] = Some(res);
                            scroll = 0;
                        }
                    } else {
                        // Choice with no selection: Enter skips.
                        answers[idx].clear();
                        buf.clear();
                        if last {
                            finish_paper = true;
                        } else {
                            idx += 1;
                            buf = answers[idx].clone();
                            scroll = 0;
                        }
                    }
                }
                Key::Backspace => {
                    if !checked && q.qtype == "numeric" {
                        buf.pop();
                    }
                }
                Key::CtrlU => {
                    if !checked && q.qtype == "numeric" {
                        buf.clear();
                    }
                }
                Key::Char(c) => {
                    if q.qtype == "choice" {
                        if let Some(opts) = &q.options {
                            let up = c.to_ascii_uppercase();
                            if up.is_ascii_alphabetic() {
                                let oi = (up as u8 - b'A') as usize;
                                if oi < opts.len() {
                                    let letter = letter_for(oi).to_string();
                                    buf = letter.clone();
                                    answers[idx] = letter.clone();
                                    let res = check_question(
                                        &exam,
                                        CheckRequest {
                                            question_id: q.id.clone(),
                                            answer: letter,
                                        },
                                    )
                                    .map_err(|(_, m)| m)?;
                                    responses[idx] = Some(res);
                                    scroll = 0;
                                }
                            }
                        }
                    } else if checked {
                        if c == 'e' || c == 'E' {
                            responses[idx] = None;
                            buf = answers[idx].clone();
                            scroll = 0;
                        }
                    } else {
                        let allowed = c.is_ascii_digit()
                            || matches!(c, '-' | '−' | '.' | '/' | ' ' | ',' | '(' | ')');
                        if allowed && buf.chars().count() < 44 {
                            buf.push(c);
                        }
                    }
                }
                _ => {}
            }
        }

        if responses[idx].is_none() && exam.questions[idx].qtype == "numeric" {
            answers[idx] = buf.trim().to_string();
        }
        let elapsed = started.elapsed().as_secs();
        let mut map = HashMap::new();
        for (i, q) in exam.questions.iter().enumerate() {
            let a = answers[i].trim();
            if !a.is_empty() {
                map.insert(q.id.clone(), a.to_string());
            }
        }
        let report = build_report(
            &exam,
            SubmitRequest {
                answers: map,
                elapsed_secs: Some(elapsed),
            },
        );
        let xp = self.store.record_exam(
            &exam.id,
            &exam.title,
            report.correct_count,
            report.total,
            report.score_pct,
            report.elapsed_secs,
        );
        match self.exam_report_flow(&report, xp)? {
            ExamAction::Retry => Ok(ExamOutcome::Retry),
            ExamAction::Back => Ok(ExamOutcome::Back),
        }
    }

    fn exam_report_flow(&self, r: &ExamReport, xp: u32) -> Result<ExamAction, String> {
        let (w, _h) = term_size();
        let inner = w.saturating_sub(8);
        let heading = vec![
            String::new(),
            format!(
                "  {}  {}",
                accent("EXAM REPORT"),
                bold(&format!("{} · {}", r.title, r.rank))
            ),
            format!(
                "  Score {:.1}%  ·  {}/{} correct  ·  {} answered  ·  {} skipped  ·  {} / {}",
                r.score_pct,
                r.correct_count,
                r.total,
                r.answered_count,
                r.skipped_count,
                fmt_clock(r.elapsed_secs as f64),
                fmt_clock(r.duration_secs as f64)
            ),
            format!(
                "  {} +{} XP  ·  saved to {}",
                good("✓"),
                xp,
                self.store.path.display()
            ),
        ];
        let mut body: Vec<String> = Vec::new();
        if !r.by_topic.is_empty() {
            body.push(String::new());
            body.push(format!("  {}", bold("BY TOPIC")));
            for t in &r.by_topic {
                body.push(format!(
                    "    {:<26} {}/{}  {:>5.1}%  {}",
                    t.topic,
                    t.correct,
                    t.total,
                    t.pct,
                    bar(t.pct / 100.0, 20, good)
                ));
            }
        }
        if !r.suggestions.is_empty() {
            body.push(String::new());
            body.push(format!("  {}", bold("SUGGESTIONS")));
            for s in &r.suggestions {
                body.push(format!("    {} {}", violet("◆"), bold(&s.title)));
                for l in wrap_plain(&tex::render(&s.body), inner.saturating_sub(4)) {
                    body.push(format!("      {l}"));
                }
            }
        }
        body.push(String::new());
        body.push(format!("  {}", bold("WORKED REVIEW")));
        for (i, q) in r.questions.iter().enumerate() {
            body.push(String::new());
            let mark = if q.correct { good("✓") } else { bad("✗") };
            body.push(format!(
                "  {}. {} [{}] {} · {}",
                i + 1,
                mark,
                q.id,
                q.topic,
                q.skill
            ));
            for l in wrap_plain(&tex::render(&q.prompt), inner.saturating_sub(4)) {
                body.push(format!("      {l}"));
            }
            body.push(format!(
                "      Your answer: {}   ·   Expected: {}",
                bold(&q.your_answer),
                bold(&tex::render(&q.expected_display))
            ));
            if !q.correct {
                for l in wrap_plain(
                    &format!("Suggestion: {}", tex::render(&q.suggestion)),
                    inner.saturating_sub(4),
                ) {
                    body.push(format!("      {}", warn(&l)));
                }
            }
            body.push(format!("      {}", dim("Worked solution")));
            for l in wrap_plain(&tex::render(&q.solution), inner.saturating_sub(6)) {
                body.push(format!("        {l}"));
            }
        }
        let key = self.scroll_view(
            &heading,
            &body,
            "↑/↓ scroll · Enter back to exams · r retake this paper",
            &['r'],
        )?;
        if key == Key::Char('r') {
            Ok(ExamAction::Retry)
        } else {
            Ok(ExamAction::Back)
        }
    }

    // -----------------------------------------------------------------------
    // Labs
    // -----------------------------------------------------------------------
    fn labs_flow(&mut self) -> Result<(), String> {
        let mut sel = 0usize;
        loop {
            let labs = self.data.labs.labs().to_vec();
            if labs.is_empty() {
                self.message_screen("Labs", &["No labs loaded.".into()])?;
                return Ok(());
            }
            if sel >= labs.len() {
                sel = labs.len() - 1;
            }
            let (w, _h) = term_size();
            let wide = w >= 96;
            let left_w = if wide { 46 } else { w };
            let right_w = if wide { w - left_w - 2 } else { w };
            let mut list = Vec::new();
            for (i, lab) in labs.iter().enumerate() {
                let total: usize = lab.categories.iter().map(|c| c.tasks.len()).sum();
                let line = format!(
                    "{:>2}. {:<18} {}",
                    i + 1,
                    lab.title,
                    dim(&format!("{total} drills"))
                );
                if i == sel {
                    list.push(format!("{} {}", accent("▸"), bold(&line)));
                } else {
                    list.push(format!("  {line}"));
                }
                for l in wrap_plain(&lab.tagline, left_w.saturating_sub(6)) {
                    list.push(dim(&format!("      {l}")));
                }
                let solved = self.store.mode_solved(&format!("lab:{}", lab.id));
                list.push(dim(&format!("      {solved} solved")));
                if i + 1 < labs.len() {
                    list.push(String::new());
                }
            }
            let left = boxed(&accent("INTERACTIVE LABS"), &list, left_w);
            let lab = &labs[sel];
            let inner = right_w.saturating_sub(4);
            let mut det = Vec::new();
            det.push(bold(&lab.title));
            det.extend(
                wrap_plain(&lab.tagline, inner)
                    .into_iter()
                    .map(|l| accent(&l)),
            );
            det.push(String::new());
            det.extend(wrap_plain(&lab.blurb, inner));
            det.push(String::new());
            det.push(bold("Categories").to_string());
            for c in &lab.categories {
                let solved_here = self.store.mode_solved(&format!("lab:{}", lab.id));
                let _ = solved_here;
                det.push(format!(
                    "  {} {:<18} {}",
                    accent("•"),
                    c.title,
                    dim(&format!("{} drills", c.tasks.len()))
                ));
            }
            det.push(String::new());
            for l in wrap_plain(
                "Each drill checks instantly. A miss gives a vivid hint and keeps the task open; a second miss reveals the worked answer. Formulas and facts stay at your side.",
                inner,
            ) {
                det.push(dim(&l));
            }
            let right = boxed(&violet("LAB DETAILS"), &det, right_w);
            let mut body = vec![
                String::new(),
                format!(
                    "  {} {}",
                    accent("LABS & DRILLS"),
                    dim("· trig · complex · quaternions · geometry · graphs")
                ),
            ];
            if wide {
                body.extend(hjoin(&left, left_w, &right));
            } else {
                body.extend(left);
                body.extend(right);
            }
            self.draw(body, "↑/↓ choose lab · Enter open · Esc home");
            match poll_key(-1) {
                Key::CtrlC => {
                    QUIT.store(true, Ordering::Relaxed);
                    return Ok(());
                }
                Key::Esc | Key::Char('q') => return Ok(()),
                Key::Up | Key::Char('k') => sel = (sel + labs.len() - 1) % labs.len(),
                Key::Down | Key::Char('j') => sel = (sel + 1) % labs.len(),
                Key::Char(c @ '1'..='5') => {
                    let idx = (c as u8 - b'1') as usize;
                    if idx < labs.len() {
                        sel = idx;
                    }
                }
                Key::Enter => {
                    let lab = labs[sel].clone();
                    self.lab_categories_flow(lab)?;
                    if quit_requested() {
                        return Ok(());
                    }
                }
                _ => {}
            }
        }
    }

    fn lab_categories_flow(&mut self, lab: Lab) -> Result<(), String> {
        let mut sel = 0usize;
        loop {
            if lab.categories.is_empty() {
                return Ok(());
            }
            if sel >= lab.categories.len() {
                sel = lab.categories.len() - 1;
            }
            let (w, _h) = term_size();
            let wide = w >= 96;
            let left_w = if wide { 46 } else { w };
            let right_w = if wide { w - left_w - 2 } else { w };
            let mut list = Vec::new();
            for (i, c) in lab.categories.iter().enumerate() {
                let line = format!("{:>2}. {:<18} {} drills", i + 1, c.title, c.tasks.len());
                if i == sel {
                    list.push(format!("{} {}", accent("▸"), bold(&line)));
                } else {
                    list.push(format!("  {line}"));
                }
                list.push(dim(&format!("      id: {}", c.id)));
                if i + 1 < lab.categories.len() {
                    list.push(String::new());
                }
            }
            let left = boxed(&accent("CATEGORIES"), &list, left_w);
            let cat = &lab.categories[sel];
            let inner = right_w.saturating_sub(4);
            let solved = self.store.mode_solved(&format!("lab:{}", lab.id));
            let mut det = Vec::new();
            det.push(bold(&format!("{} — {}", lab.title, cat.title)));
            det.push(dim(&format!(
                "{} · {} drills · {} solved in this lab",
                lab.tagline,
                cat.tasks.len(),
                solved
            )));
            det.push(String::new());
            det.push(bold("Sample prompts"));
            for t in cat.tasks.iter().take(3) {
                for l in wrap_plain(&format!("• {}", t.prompt), inner) {
                    det.push(l);
                }
            }
            det.push(String::new());
            for l in wrap_plain(
                "First-try solves earn +10 XP; a solve after a hint earns +5 XP. Every answer is saved to your local profile.",
                inner,
            ) {
                det.push(dim(&l));
            }
            let right = boxed(&violet("CATEGORY DETAILS"), &det, right_w);
            let mut body = vec![
                String::new(),
                format!(
                    "  {} {}",
                    accent(&lab.title.to_uppercase()),
                    dim("· choose a drill category")
                ),
            ];
            if wide {
                body.extend(hjoin(&left, left_w, &right));
            } else {
                body.extend(left);
                body.extend(right);
            }
            self.draw(body, "↑/↓ choose category · Enter start drills · Esc labs");
            match poll_key(-1) {
                Key::CtrlC => {
                    QUIT.store(true, Ordering::Relaxed);
                    return Ok(());
                }
                Key::Esc | Key::Char('q') => return Ok(()),
                Key::Up | Key::Char('k') => {
                    sel = (sel + lab.categories.len() - 1) % lab.categories.len()
                }
                Key::Down | Key::Char('j') => sel = (sel + 1) % lab.categories.len(),
                Key::Char(c @ '1'..='8') => {
                    let idx = (c as u8 - b'1') as usize;
                    if idx < lab.categories.len() {
                        sel = idx;
                    }
                }
                Key::Enter => {
                    self.lab_run_flow(&lab, sel)?;
                    if quit_requested() {
                        return Ok(());
                    }
                }
                _ => {}
            }
        }
    }

    fn lab_run_flow(&mut self, lab: &Lab, cat_idx: usize) -> Result<(), String> {
        let Some(cat) = lab.categories.get(cat_idx) else {
            return Ok(());
        };
        let tasks: Vec<LabTask> = cat.tasks.clone();
        let n = tasks.len();
        if n == 0 {
            return Ok(());
        }
        let mode = format!("lab:{}", lab.id);
        let mut task_idx = 0usize;
        let mut misses = 0u32;
        let mut buf = String::new();
        let mut ref_page = 0usize;
        let mut feedback: Option<Feedback> = None;
        let mut solved = 0u32;
        let mut first_try = 0u32;
        let mut attempts = 0u32;
        let mut xp = 0u32;
        let mut completed = false;

        let mut ref_pages: Vec<(String, Vec<String>)> = Vec::new();
        if !lab.formulas.is_empty() {
            ref_pages.push(("Formulas".into(), lab.formulas.clone()));
        }
        for (i, f) in lab.facts.iter().enumerate() {
            ref_pages.push((
                format!("Fact {}/{}", i + 1, lab.facts.len()),
                vec![f.title.clone(), String::new(), f.body.clone()],
            ));
        }

        loop {
            let (w, h) = term_size();
            let wide = w >= 100 && !ref_pages.is_empty();
            let side_w = 36usize;
            let main_w = if wide { w - side_w - 2 } else { w };
            let inner = main_w.saturating_sub(4);
            let task = &tasks[task_idx];
            let solved_mode = self.store.mode_solved(&mode);
            let cat_raw = format!("· {}", cat.title);
            let cat_label = dim(&cat_raw);
            let task_raw = format!("task {}/{}", task_idx + 1, n);
            let task_label = accent(&task_raw);
            let solved_raw = solved.to_string();
            let solved_label = format!("solved {}", good(&solved_raw));
            let xp_raw = format!("+{xp}");
            let xp_label = format!("XP {}", accent(&xp_raw));
            let runbar = format!(
                "{}  {cat_label}  {task_label}  {solved_label}  {xp_label}",
                bold(&lab.title)
            );

            if completed {
                let acc = if attempts == 0 {
                    0.0
                } else {
                    solved as f64 / attempts as f64 * 100.0
                };
                let lines = vec![
                    format!("{} — {} complete", bold(&lab.title), cat.title),
                    String::new(),
                    format!("Solved        {} / {}", solved, n),
                    format!("First-try     {}", first_try),
                    format!("Submissions   {}", attempts),
                    format!("Accuracy      {:.1}%", acc),
                    format!("XP earned     +{}", xp),
                    String::new(),
                    format!("Lab total     {} drills solved (saved)", solved_mode),
                    String::new(),
                    "r restart this set  ·  Enter / Esc back to categories".to_string(),
                ];
                let mut body = vec![runbar, String::new()];
                body.extend(boxed(&good("DRILLS COMPLETE"), &lines, main_w.min(72)));
                self.draw(body, "r restart set · Enter / Esc back to categories");
                match poll_key(-1) {
                    Key::CtrlC => {
                        QUIT.store(true, Ordering::Relaxed);
                        return Ok(());
                    }
                    Key::Char('r') | Key::Char('R') => {
                        task_idx = 0;
                        misses = 0;
                        buf.clear();
                        feedback = None;
                        solved = 0;
                        first_try = 0;
                        attempts = 0;
                        xp = 0;
                        completed = false;
                    }
                    Key::Enter | Key::Esc | Key::Char('q') => return Ok(()),
                    _ => {}
                }
                continue;
            }

            let ok_pending = matches!(&feedback, Some(fb) if fb.tone == Tone::Ok);
            let mut main: Vec<String> = Vec::new();
            for l in wrap_plain(&task.prompt, inner) {
                if l.is_empty() {
                    main.push(String::new());
                } else {
                    main.push(bold(&l));
                }
            }
            if task.qtype == "choice" {
                main.push(String::new());
                for (oi, opt) in task.options.iter().enumerate() {
                    let line = format!("{}) {}", letter_for(oi), opt);
                    for (j, l) in wrap_plain(&line, inner.saturating_sub(2))
                        .iter()
                        .enumerate()
                    {
                        main.push(format!("  {}{}", if j == 0 { "" } else { "   " }, l));
                    }
                }
            } else {
                main.push(String::new());
                let fields: Vec<String> = task
                    .fields
                    .iter()
                    .enumerate()
                    .map(|(i, f)| format!("{}: {}", letter_for(i), f))
                    .collect();
                main.push(format!("{} {}", dim("Fields"), accent(&fields.join(" · "))));
            }
            main.push(String::new());
            let cursor = if color_on() { "\x1b[7m \x1b[0m" } else { "_" };
            let input_line = if ok_pending {
                if task_idx + 1 >= n {
                    format!("  {}", good("✓ Correct — Enter to finish this drill set"))
                } else {
                    format!("  {}", good("✓ Correct — Enter for the next task"))
                }
            } else if task.qtype == "choice" {
                format!(
                    "  {} {}",
                    accent("Choice:"),
                    bold(&format!(
                        "press A–{} (or 1–{}) · PgUp/PgDn reference",
                        letter_for(task.options.len().saturating_sub(1)),
                        task.options.len()
                    ))
                )
            } else {
                format!("  {} {}{}", accent(">"), buf, cursor)
            };
            main.push(input_line);

            if let Some(fb) = &feedback {
                main.push(String::new());
                let color: fn(&str) -> String = match fb.tone {
                    Tone::Ok => good,
                    Tone::Hint => warn,
                    Tone::Solution => bad,
                };
                let mut fc: Vec<String> = Vec::new();
                for l in wrap_plain(&fb.title, inner.saturating_sub(6)) {
                    fc.push(bold(&l));
                }
                if !fb.meta.is_empty() {
                    for l in wrap_plain(&fb.meta, inner.saturating_sub(6)) {
                        fc.push(dim(&l));
                    }
                }
                for raw in &fb.lines {
                    for l in wrap_plain(raw, inner.saturating_sub(4)) {
                        fc.push(l);
                    }
                }
                main.extend(boxed(&color("FEEDBACK"), &fc, main_w));
            }

            let mut body = vec![runbar, String::new()];
            body.extend(main);
            let _ = h;

            if wide {
                ref_page %= ref_pages.len();
                let inner_s = side_w.saturating_sub(4);
                let (label, lines) = &ref_pages[ref_page];
                let mut rc = Vec::new();
                rc.push(format!(
                    "{}  {}",
                    bold(label),
                    dim(&format!("{}/{} · PgUp/PgDn", ref_page + 1, ref_pages.len()))
                ));
                rc.push(String::new());
                for line in lines {
                    if line.is_empty() {
                        rc.push(String::new());
                    } else {
                        rc.extend(wrap_plain(line, inner_s));
                    }
                }
                let mut side = boxed(&violet("REFERENCE"), &rc, side_w);
                side.push(String::new());
                let acc = if attempts == 0 {
                    0.0
                } else {
                    solved as f64 / attempts as f64 * 100.0
                };
                let stats_lines = vec![
                    format!("Solved       {}", solved),
                    format!("First-try    {}", first_try),
                    format!("Submissions  {}", attempts),
                    format!("Accuracy     {:.1}%", acc),
                    format!("XP earned    +{}", xp),
                    format!("Lab total    {}", solved_mode),
                ];
                side.extend(boxed(&cyan("SESSION"), &stats_lines, side_w));
                side.push(String::new());
                let keys = vec![
                    "Enter   check / next".to_string(),
                    "PgUp/Dn reference".to_string(),
                    "Esc     categories".to_string(),
                ];
                side.extend(boxed(&dim("KEYS"), &keys, side_w));
                body = hjoin(&body, main_w, &side);
            }

            let footer = match (task.qtype == "choice", wide) {
                (true, true) => "A–F answer · PgUp/PgDn reference · Enter next · Esc categories",
                (true, false) => "A–F answer · Enter next · Esc categories",
                (false, true) => {
                    "Type answer (fields in order, spaces/commas) · Enter check · PgUp/PgDn reference · Esc categories"
                }
                (false, false) => {
                    "Type answer (fields in order, spaces/commas) · Enter check · Esc categories"
                }
            };
            self.draw(body, footer);

            let key = poll_key(-1);
            if key == Key::CtrlC {
                QUIT.store(true, Ordering::Relaxed);
                return Ok(());
            }
            if key == Key::Esc {
                return Ok(());
            }
            if key == Key::PageUp {
                if !ref_pages.is_empty() {
                    ref_page = (ref_page + ref_pages.len() - 1) % ref_pages.len();
                }
                continue;
            }
            if key == Key::PageDown {
                if !ref_pages.is_empty() {
                    ref_page = (ref_page + 1) % ref_pages.len();
                }
                continue;
            }
            if ok_pending {
                if key == Key::Enter {
                    if task_idx + 1 >= n {
                        completed = true;
                    } else {
                        task_idx += 1;
                        misses = 0;
                        buf.clear();
                        feedback = None;
                    }
                }
                continue;
            }
            let raw: Option<String> = if task.qtype == "choice" {
                match key {
                    Key::Char(c) => {
                        let up = c.to_ascii_uppercase();
                        let idx_opt = if up.is_ascii_alphabetic() {
                            let i = (up as u8 - b'A') as usize;
                            if i < task.options.len() {
                                Some(i)
                            } else {
                                None
                            }
                        } else if let Some(d) = c.to_digit(10) {
                            let i = d as usize;
                            if i >= 1 && i <= task.options.len() {
                                Some(i - 1)
                            } else {
                                None
                            }
                        } else {
                            None
                        };
                        idx_opt.map(|i| letter_for(i).to_string())
                    }
                    _ => None,
                }
            } else {
                match key {
                    Key::Enter => {
                        if buf.trim().is_empty() {
                            None
                        } else {
                            Some(buf.trim().to_string())
                        }
                    }
                    Key::Backspace => {
                        buf.pop();
                        None
                    }
                    Key::CtrlU => {
                        buf.clear();
                        None
                    }
                    Key::Tab => {
                        if !buf.ends_with(' ') && buf.chars().count() < 44 {
                            buf.push(' ');
                        }
                        None
                    }
                    Key::Char(c) => {
                        let allowed = c.is_ascii_digit()
                            || matches!(c, '-' | '−' | '.' | '/' | ' ' | ',' | '(' | ')' | ';');
                        if allowed && buf.chars().count() < 48 {
                            buf.push(c);
                        }
                        None
                    }
                    _ => None,
                }
            };
            let Some(raw) = raw else { continue };
            if task.qtype == "choice" {
                buf.clear();
            }
            let res = check_lab_task(task, &raw);
            attempts += 1;
            if res.correct {
                let gain = if misses == 0 { 10 } else { 5 };
                if misses == 0 {
                    first_try += 1;
                }
                solved += 1;
                xp += gain;
                self.store.record_answer(&mode, true, gain);
                let mut lines = vec![task.explain.clone()];
                if misses > 0 {
                    lines.push(format!(
                        "Solved after {misses} miss(es) — +5 XP consolidation."
                    ));
                }
                feedback = Some(Feedback {
                    tone: Tone::Ok,
                    title: "Correct!".into(),
                    meta: format!("+{gain} XP · {}", res.your_display),
                    lines,
                });
                misses = 0;
                buf.clear();
            } else {
                misses += 1;
                self.store.record_answer(&mode, false, 0);
                if misses >= 2 {
                    feedback = Some(Feedback {
                        tone: Tone::Solution,
                        title: "Worked answer unlocked — type it in to finish".into(),
                        meta: "task stays open".into(),
                        lines: vec![
                            format!("Answer: {}", res.expected_display),
                            task.solution.clone(),
                        ],
                    });
                } else {
                    feedback = Some(Feedback {
                        tone: Tone::Hint,
                        title: "Not quite — quick nudge".into(),
                        meta: "task stays open".into(),
                        lines: vec![task.hint.clone()],
                    });
                }
                buf.clear();
            }
        }
    }

    // -----------------------------------------------------------------------
    // Reference & playbooks
    // -----------------------------------------------------------------------
    fn reference_flow(&mut self) -> Result<(), String> {
        // 0..9 = blitz playbooks, 9.. = lab reference pages
        enum Topic {
            Mode(usize),
            Lab(usize),
        }
        let mut topics: Vec<Topic> = Vec::new();
        for i in 0..BLITZ_INFO.len() {
            topics.push(Topic::Mode(i));
        }
        for i in 0..self.data.labs.labs().len() {
            topics.push(Topic::Lab(i));
        }
        let mut sel = 0usize;
        loop {
            let (w, _h) = term_size();
            let wide = w >= 96;
            let left_w = if wide { 50 } else { w };
            let right_w = if wide { w - left_w - 2 } else { w };
            let mut list = Vec::new();
            list.push(accent("BLITZ PLAYBOOKS").to_string());
            for (i, info) in BLITZ_INFO.iter().enumerate() {
                let line = format!("{:>2}. {:<20} {}", i + 1, info.name, dim("4-page playbook"));
                if sel == i {
                    list.push(format!("{} {}", accent("▸"), bold(&line)));
                } else {
                    list.push(format!("  {line}"));
                }
            }
            list.push(String::new());
            list.push(accent("LAB REFERENCE").to_string());
            for (j, lab) in self.data.labs.labs().iter().enumerate() {
                let idx = BLITZ_INFO.len() + j;
                let line = format!(
                    "{}. {:<20} {} formulas · {} facts",
                    (b'a' + j as u8) as char,
                    lab.title,
                    lab.formulas.len(),
                    lab.facts.len()
                );
                if sel == idx {
                    list.push(format!("{} {}", accent("▸"), bold(&line)));
                } else {
                    list.push(format!("  {line}"));
                }
            }
            let left = boxed(&accent("REFERENCE INDEX"), &list, left_w);
            let inner = right_w.saturating_sub(4);
            let mut det = Vec::new();
            match topics.get(sel) {
                Some(Topic::Mode(i)) => {
                    let info = &BLITZ_INFO[*i];
                    det.push(bold(info.name));
                    det.extend(wrap_plain(info.tag, inner).into_iter().map(|l| accent(&l)));
                    det.push(String::new());
                    det.extend(wrap_plain(info.blurb, inner));
                    det.push(String::new());
                    det.push(bold("In the playbook"));
                    for p in self.data.playbooks.pages(info.id) {
                        let first = p.lines.first().cloned().unwrap_or_default();
                        det.extend(wrap_plain(&format!("• {} — {}", p.label, first), inner));
                    }
                    det.push(String::new());
                    det.extend(
                        wrap_plain(&format!("Tip: {}", info.tip), inner)
                            .into_iter()
                            .map(|l| dim(&l)),
                    );
                }
                Some(Topic::Lab(j)) => {
                    let lab = &self.data.labs.labs()[*j];
                    det.push(bold(&lab.title));
                    det.extend(
                        wrap_plain(&lab.tagline, inner)
                            .into_iter()
                            .map(|l| accent(&l)),
                    );
                    det.push(String::new());
                    det.extend(wrap_plain(&lab.blurb, inner));
                    det.push(String::new());
                    det.push(bold("Formulas"));
                    for f in lab.formulas.iter().take(4) {
                        det.extend(wrap_plain(&format!("• {f}"), inner));
                    }
                    det.push(String::new());
                    det.push(bold("Beautiful facts"));
                    for f in lab.facts.iter().take(2) {
                        det.push(format!("• {}", f.title));
                    }
                }
                None => {}
            }
            let right = boxed(&violet("PREVIEW"), &det, right_w);
            let mut body = vec![
                String::new(),
                format!(
                    "  {} {}",
                    accent("REFERENCE & PLAYBOOKS"),
                    dim("· every formula, algorithm, example and fact in one place")
                ),
            ];
            if wide {
                body.extend(hjoin(&left, left_w, &right));
            } else {
                body.extend(left);
                body.extend(right);
            }
            self.draw(
                body,
                "↑/↓ choose topic · 1–9 blitzes · a–e labs · Enter open · Esc home",
            );
            match poll_key(-1) {
                Key::CtrlC => {
                    QUIT.store(true, Ordering::Relaxed);
                    return Ok(());
                }
                Key::Esc | Key::Char('q') => return Ok(()),
                Key::Up | Key::Char('k') => {
                    if !topics.is_empty() {
                        sel = (sel + topics.len() - 1) % topics.len();
                    }
                }
                Key::Down | Key::Char('j') => {
                    if !topics.is_empty() {
                        sel = (sel + 1) % topics.len();
                    }
                }
                Key::Char(c @ '1'..='9') => {
                    let idx = (c as u8 - b'1') as usize;
                    if idx < BLITZ_INFO.len() {
                        sel = idx;
                    }
                }
                Key::Char(c @ 'a'..='e') => {
                    let idx = BLITZ_INFO.len() + (c as u8 - b'a') as usize;
                    if idx < topics.len() {
                        sel = idx;
                    }
                }
                Key::Enter => {
                    match topics.get(sel) {
                        Some(Topic::Mode(i)) => {
                            let info = &BLITZ_INFO[*i];
                            let pages: Vec<(String, Vec<String>)> = self
                                .data
                                .playbooks
                                .pages(info.id)
                                .iter()
                                .map(|p| (p.label.clone(), p.lines.clone()))
                                .collect();
                            self.pager_view(
                                &format!("{} — Playbook", info.name),
                                info.tag,
                                &pages,
                            )?;
                        }
                        Some(Topic::Lab(j)) => {
                            let lab = self.data.labs.labs()[*j].clone();
                            let mut pages: Vec<(String, Vec<String>)> = Vec::new();
                            if !lab.formulas.is_empty() {
                                pages.push(("Formulas".into(), lab.formulas.clone()));
                            }
                            if !lab.facts.is_empty() {
                                let mut lines = Vec::new();
                                for f in &lab.facts {
                                    lines.push(format!("{} — {}", f.title, f.body));
                                    lines.push(String::new());
                                }
                                pages.push(("Facts".into(), lines));
                            }
                            self.pager_view(
                                &format!("{} — Reference", lab.title),
                                &lab.tagline,
                                &pages,
                            )?;
                        }
                        None => {}
                    }
                    if quit_requested() {
                        return Ok(());
                    }
                }
                _ => {}
            }
        }
    }

    // -----------------------------------------------------------------------
    // Data & modding screen
    // -----------------------------------------------------------------------
    fn data_screen(&mut self) -> Result<(), String> {
        let ds = &self.data;
        let audit = ds.audit();
        let (w, _h) = term_size();
        let inner = w.saturating_sub(10).max(40);
        let exam_q: usize = ds.exams.exams().iter().map(|e| e.questions.len()).sum();
        let mut bank = Vec::new();
        bank.push(format!("{}  {}", bold("Active data:"), ds.dir_label()));
        bank.push(dim(
            "Missing files fall back to the embedded defaults, so partial mods are safe.",
        ));
        bank.push(String::new());
        for f in DATA_FILES {
            let key = f.trim_end_matches(".json");
            let src = ds
                .sources
                .get(key)
                .cloned()
                .unwrap_or_else(|| "embedded".into());
            bank.push(format!("  {:<16} {}", f, src));
        }
        bank.push(String::new());
        bank.push(format!(
            "{} {} papers · {} questions · {} labs · {} drills · {} playbook pages",
            bold("Loaded:"),
            ds.exams.exams().len(),
            exam_q,
            ds.labs.labs().len(),
            ds.labs.task_count(),
            BLITZ_INFO.len() * 4
        ));
        bank.push(format!(
            "{} {}",
            bold("Audit:"),
            if audit.is_empty() {
                good("OK — all banks valid and cross-referenced")
            } else {
                bad(&format!(
                    "{} issue(s) — run `lattice data validate`",
                    audit.len()
                ))
            }
        ));
        bank.push(format!(
            "{} {}",
            bold("Progress file:"),
            self.store.path.display()
        ));
        let bank_content: Vec<String> = bank
            .iter()
            .flat_map(|l| {
                if l.starts_with("  ") || l.starts_with('─') {
                    vec![strip_style(l)]
                } else {
                    wrap_plain(l, inner.saturating_sub(4))
                }
            })
            .collect();

        let how_raw = [
            bold("Modding workflow"),
            "  1. lattice data init ./my-data        write editable copies of all banks".into(),
            "  2. edit exams.yaml · labs.yaml · playbooks.yaml in your editor".into(),
            "  3. lattice --data ./my-data data validate".into(),
            "  4. lattice --data ./my-data tui       (or export LATTICE_DATA=./my-data)".into(),
            String::new(),
            bold("CLI inspection — no browser, screenshots or intermediaries"),
            "  lattice data stats | data show exams --id linear-algebra-midterm".into(),
            "  lattice data show labs --id trig | data show playbooks --id quaternion".into(),
            "  lattice blitz task <mode> --level 2 --seed 7 --show-answer".into(),
            "  lattice blitz check <mode> --level 2 --seed 7 --answer \"...\"".into(),
            "  lattice exams list | exams show <id> | exams check <id> <qid> <answer>".into(),
            "  lattice labs list | labs show <lab> --solutions | labs check <lab> <task> <answer>"
                .into(),
            "  lattice selftest --seeds 25            audit every bank, generator and grader"
                .into(),
            String::new(),
            bold("Progress & profiles"),
            "  lattice --state FILE ...   isolate a profile (also LATTICE_STATE)".into(),
            "  lattice stats [--json]     inspect XP, streak, modes, attempts".into(),
            "  lattice reset --yes        clear the active profile".into(),
            String::new(),
            dim(
                "Blitz tasks are generated algorithmically: use `blitz task` / `sim` to inspect any tier deterministically.",
            ),
        ];
        let how: Vec<String> = how_raw
            .iter()
            .flat_map(|l| {
                if l.starts_with("  ") {
                    vec![l.clone()]
                } else {
                    wrap_plain(l, inner.saturating_sub(4))
                }
            })
            .collect();

        let heading = vec![
            String::new(),
            format!("  {}", accent("DATA & MODDING")),
            format!(
                "  {}",
                dim(
                    "plain JSON banks · deterministic engine · scriptable CLI · no browser required"
                )
            ),
        ];
        let mut body: Vec<String> = Vec::new();
        body.extend(
            boxed(
                &violet("EXERCISE BANKS"),
                &bank_content,
                w.saturating_sub(4),
            )
            .into_iter()
            .map(|l| format!("  {l}")),
        );
        body.push(String::new());
        body.extend(
            boxed(&cyan("WORKFLOW & TOOLS"), &how, w.saturating_sub(4))
                .into_iter()
                .map(|l| format!("  {l}")),
        );
        let _ = self.scroll_view(&heading, &body, "↑/↓ scroll · Esc / Enter / q back", &[])?;
        Ok(())
    }

    // -----------------------------------------------------------------------
    // Progress & stats
    // -----------------------------------------------------------------------
    fn stats_screen(&mut self) -> Result<(), String> {
        let p = &self.store.p;
        let (dxp, goal, pct) = self.store.daily_progress();
        let heading = vec![
            String::new(),
            format!("  {}", accent("PROGRESS & STATS")),
            format!("  {} {}", dim("Profile:"), self.store.path.display()),
        ];
        let mut body: Vec<String> = Vec::new();
        body.push(String::new());
        body.push(format!(
            "  {} {} XP   ·   {} day streak   ·   {} solved   ·   {} attempts   ·   {} sessions",
            bold("Totals:"),
            p.xp,
            p.day_streak,
            p.solved,
            p.attempts,
            p.sessions
        ));
        body.push(format!(
            "  {} {}  {}/{} XP  ({:.0}%)",
            bold("Daily goal:"),
            bar(pct, 28, good),
            dxp,
            goal,
            pct * 100.0
        ));
        if !p.modes.is_empty() {
            body.push(String::new());
            body.push(format!("  {}", bold("MODES")));
            for (k, v) in &p.modes {
                body.push(format!(
                    "    {:<26} solved {:>4} · attempts {}",
                    k, v.solved, v.attempts
                ));
            }
        }
        if !p.blitz_runs.is_empty() {
            body.push(String::new());
            body.push(format!("  {}", bold("RECENT BLITZES")));
            for r in p.blitz_runs.iter().take(8) {
                let date = &r.date[..10.min(r.date.len())];
                body.push(format!(
                    "    {}  {:<12} {} solved · {:>5.1}% · ×{} combo · +{} XP · {}",
                    dim(date),
                    r.mode,
                    r.solved,
                    r.accuracy,
                    r.best_combo,
                    r.xp,
                    fmt_clock(r.duration_secs as f64)
                ));
            }
        }
        if !p.exam_attempts.is_empty() {
            body.push(String::new());
            body.push(format!("  {}", bold("RECENT EXAMS")));
            for r in p.exam_attempts.iter().take(8) {
                let date = &r.date[..10.min(r.date.len())];
                body.push(format!(
                    "    {}  {} · {}/{} · {:.1}%",
                    dim(date),
                    r.title,
                    r.correct,
                    r.total,
                    r.pct
                ));
            }
        }
        if p.modes.is_empty() && p.blitz_runs.is_empty() && p.exam_attempts.is_empty() {
            body.push(String::new());
            body.push(format!("  {}", dim("No sessions yet. Start with a blitz, an exam paper or a lab drill — progress is saved automatically.")));
        }
        let _ = self.scroll_view(&heading, &body, "↑/↓ scroll · Esc back", &[])?;
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ExamOutcome {
    Back,
    Retry,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ExamAction {
    Back,
    Retry,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BlitzOutcome {
    Back,
    Retry,
    Exams,
}

#[derive(Clone, Default)]
struct BlitzStats {
    solved: u32,
    first_try: u32,
    attempts: u32,
    combo: u32,
    best_combo: u32,
    xp: u32,
    level: u8,
    level_streak: u8,
    accuracy: f64,
}

fn tier_name(level: u8) -> &'static str {
    match level {
        1 => "Foundation",
        2 => "Flow",
        _ => "Overdrive",
    }
}

#[derive(Clone)]
struct MissRec {
    task: Task,
    order: usize,
    wrong_answers: Vec<String>,
    hint: String,
    expected: Option<Vec<i64>>,
    explanation: Option<String>,
    solved_later: bool,
    total_attempts: u32,
}
