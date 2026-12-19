use std::io::{Read, Seek, SeekFrom};

use super::*;

const PANEL: Rgba = Rgba::hex(0x06080D).with_alpha(232);
const BAR: Rgba = Rgba::hex(0x0B1019).with_alpha(240);
const TAB_ON: Rgba = ACCENT.with_alpha(60);
const TABS: [&str; 3] = ["Tout", "Erreurs", "Serveur RP"];
const RP_KEEP: usize = 500;
const TAIL_BYTES: u64 = 160 * 1024;
const VK_PRIOR: usize = 0x21;
const VK_NEXT: usize = 0x22;
const VK_END: usize = 0x23;
const VK_HOME: usize = 0x24;
pub(crate) const VK_F8: usize = 0x77;

static OPEN: AtomicBool = AtomicBool::new(false);
static CONSOLE: Mutex<Console> = Mutex::new(Console { tab: 0, scroll: 0, game: Vec::new(), rp: VecDeque::new(), read: None });

#[derive(Clone, Copy, PartialEq)]
enum Level {
    Info,
    Warn,
    Error,
}

struct Line {
    text: String,
    level: Level,
}

struct Console {
    tab: usize,
    scroll: usize,
    game: Vec<Line>,
    rp: VecDeque<Line>,
    read: Option<Instant>,
}

fn console() -> MutexGuard<'static, Console> {
    CONSOLE.lock().unwrap_or_else(|e| e.into_inner())
}

pub(crate) fn open() -> bool {
    OPEN.load(Ordering::Relaxed)
}

pub(crate) fn toggle() {
    OPEN.fetch_xor(true, Ordering::Relaxed);
    console().scroll = 0;
}

pub(crate) fn note(kind: &str, text: &str, error: bool) {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (h, m, s) = (secs / 3600 % 24, secs / 60 % 60, secs % 60);
    let mut c = console();
    if c.rp.len() >= RP_KEEP {
        c.rp.pop_front();
    }
    let level = if error { Level::Error } else { Level::Info };
    c.rp.push_back(Line { text: format!("{h:02}:{m:02}:{s:02} {kind:<7} {text}"), level });
}

pub(crate) fn key_down(vk: usize) {
    let mut c = console();
    match vk {
        VK_TAB => {
            c.tab = (c.tab + 1) % TABS.len();
            c.scroll = 0;
        }
        VK_UP => c.scroll += 1,
        VK_DOWN => c.scroll = c.scroll.saturating_sub(1),
        VK_PRIOR => c.scroll += 15,
        VK_NEXT => c.scroll = c.scroll.saturating_sub(15),
        VK_HOME => c.scroll = usize::MAX / 2,
        VK_END => c.scroll = 0,
        VK_ESCAPE => {
            drop(c);
            OPEN.store(false, Ordering::Relaxed);
        }
        _ => {}
    }
}

fn logs_dir() -> Option<std::path::PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let bin = exe.parent()?;
    [bin.parent().map(|d| d.join("logs")), Some(bin.join("logs"))].into_iter().flatten().find(|d| d.is_dir())
}

fn tail(path: &std::path::Path) -> String {
    let Ok(mut file) = std::fs::File::open(path) else {
        return String::new();
    };
    let len = file.metadata().map_or(0, |m| m.len());
    let start = len.saturating_sub(TAIL_BYTES);
    let mut bytes = Vec::new();
    if file.seek(SeekFrom::Start(start)).is_err() || file.read_to_end(&mut bytes).is_err() {
        return String::new();
    }
    let text = String::from_utf8_lossy(&bytes).into_owned();
    if start > 0 { text.split_once('\n').map_or(String::new(), |(_, rest)| rest.to_string()) } else { text }
}

fn strip_ansi(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            for e in chars.by_ref() {
                if e.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn parse(raw: &str) -> Option<Line> {
    let clean = strip_ansi(raw.trim_end());
    let mut parts = clean.splitn(4, char::is_whitespace).filter(|p| !p.is_empty());
    let text = match (parts.next(), parts.next()) {
        (Some(ts), Some(level)) if ts.len() > 19 && ts.as_bytes()[10] == b'T' => {
            let rest = clean[clean.find(level)? + level.len()..].trim_start();
            let (target, msg) = rest.split_once(": ").unwrap_or(("", rest));
            if msg.contains("{\"") {
                return None;
            }
            let target = target.rsplit("::").next().unwrap_or(target);
            format!("{} {level:<5} {target}: {msg}", &ts[11..19])
        }
        _ if clean.trim().is_empty() => return None,
        _ => clean.clone(),
    };
    let lower = text.to_ascii_lowercase();
    let level = if [" error ", "exception", "panic", "failed", "fatal"].iter().any(|k| lower.contains(k)) {
        Level::Error
    } else if lower.contains(" warn ") {
        Level::Warn
    } else {
        Level::Info
    };
    Some(Line { text, level })
}

fn refresh(c: &mut Console) {
    if c.read.is_some_and(|t| t.elapsed() < Duration::from_millis(500)) {
        return;
    }
    c.read = Some(Instant::now());
    let Some(dir) = logs_dir() else {
        return;
    };
    c.game = ["play.log", "play.log.err"].iter().flat_map(|f| tail(&dir.join(f)).lines().filter_map(parse).collect::<Vec<_>>()).collect();
}

fn fit(p: &mut Painter, text: &str, tok: TypeToken, max: f32) -> String {
    if p.measure(text, tok, true) <= max {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let (mut lo, mut hi) = (0, chars.len());
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let cut: String = chars[..mid].iter().chain(['…'].iter()).collect();
        if p.measure(&cut, tok, true) <= max { lo = mid } else { hi = mid - 1 }
    }
    chars[..lo].iter().chain(['…'].iter()).collect()
}

pub(crate) fn paint(p: &mut Painter, w: f32, h: f32, vh: f32) {
    let mut c = console();
    refresh(&mut c);
    let panel = Rect::new(0.0, 0.0, w, h * 0.5);
    p.set_opacity(1.0);
    p.rect(panel, PANEL, 0.0);
    p.rect(Rect::new(0.0, panel.h - 0.12 * vh, w, 0.12 * vh), ACCENT, 0.0);
    let bar_h = 3.8 * vh;
    p.rect(Rect::new(0.0, 0.0, w, bar_h), BAR, 0.0);
    let pad = 1.6 * vh;
    let title_tok = token(1.5 * vh, true);
    let tab_tok = token(1.25 * vh, true);
    let mid = bar_h * 0.5;
    let mut x = pad + p.text("Console", pad, mid + title_tok.size * 0.36, title_tok, WHITE, false) + 2.0 * vh;
    let errors = c.game.iter().chain(c.rp.iter()).filter(|l| l.level == Level::Error).count();
    for (i, name) in TABS.iter().enumerate() {
        let label = if i == 1 && errors > 0 { format!("{name} ({errors})") } else { name.to_string() };
        let tw = p.measure(&label, tab_tok, false) + 2.0 * vh;
        let r = Rect::new(x, mid - 1.3 * vh, tw, 2.6 * vh);
        if i == c.tab {
            framed(p, r, 0.5 * vh, 0.09 * vh, TAB_ON);
        }
        let color = if i == c.tab { WHITE } else if i == 1 && errors > 0 { DANGER_LIGHT } else { MUTED };
        p.text(&label, x + vh, mid + tab_tok.size * 0.36, tab_tok, color, false);
        x += tw + 0.6 * vh;
    }
    let hint = "Tab  onglet     Haut/Bas  défiler     Échap ou F8  fermer";
    let hint_w = p.measure(hint, tab_tok, false);
    p.text(hint, w - pad - hint_w, mid + tab_tok.size * 0.36, tab_tok, FAINT, false);

    let line_tok = token(1.2 * vh, false);
    let top = bar_h + 0.8 * vh;
    let rows = ((panel.h - top - 1.0 * vh) / line_tok.line).max(1.0) as usize;
    let shown: Vec<&Line> = match c.tab {
        0 => c.game.iter().chain(c.rp.iter()).collect(),
        1 => c.game.iter().chain(c.rp.iter()).filter(|l| l.level != Level::Info).collect(),
        _ => c.rp.iter().collect(),
    };
    let scroll = c.scroll.min(shown.len().saturating_sub(rows));
    let end = shown.len() - scroll;
    let start = end.saturating_sub(rows);
    if shown.is_empty() {
        p.text("Rien pour l'instant", pad, top + line_tok.size, line_tok, FAINT, false);
    }
    for (row, line) in shown[start..end].iter().enumerate() {
        let color = match line.level {
            Level::Error => DANGER_LIGHT,
            Level::Warn => AMBRE,
            Level::Info => Rgba::hex(0xD5DCE6),
        };
        let text = fit(p, &line.text, line_tok, w - 2.0 * pad);
        p.text(&text, pad, top + line_tok.size + row as f32 * line_tok.line, line_tok, color, true);
    }
    if scroll > 0 {
        let more = format!("{scroll} lignes plus bas");
        let mw = p.measure(&more, tab_tok, false);
        p.text(&more, w - pad - mw, panel.h - 1.0 * vh, tab_tok, ACCENT_LIGHT, false);
    }
}
