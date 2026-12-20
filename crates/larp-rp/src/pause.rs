use super::*;

const ROSE: Rgba = Rgba::hex(0xFF5FA2);
const ROSE_DEEP: Rgba = Rgba::hex(0xC2185B);
const AMBER: Rgba = Rgba::hex(0xFFA24C);
const INK: Rgba = Rgba::hex(0x120E18);
const PAPER: Rgba = Rgba::hex(0xF6EFF7);
const ROW: Rgba = Rgba::hex(0x0C0712).with_alpha(158);
const SKY: [Rgba; 3] = [Rgba::hex(0x24163F), Rgba::hex(0x7A2E78), Rgba::hex(0x140C18)];
const GREEN: Rgba = Rgba::hex(0x4ADE80);
const BLUE: Rgba = Rgba::hex(0x7CC4FF);

const VK_Q: usize = 0x51;
const VK_E: usize = 0x45;
const VK_X: usize = 0x58;
const VK_F1: usize = 0x70;
const PAGES: usize = 5;
const QUIT_ROWS: [&str; 3] = ["Reprendre", "Changer de personnage", "Quitter le jeu"];

static OPEN: AtomicBool = AtomicBool::new(false);
static SETTINGS: AtomicBool = AtomicBool::new(false);
static PAGE: AtomicUsize = AtomicUsize::new(0);
static QUIT: AtomicBool = AtomicBool::new(false);
static ROW_AT: AtomicUsize = AtomicUsize::new(0);

pub(crate) fn open() -> bool {
    OPEN.load(Ordering::Relaxed)
}

pub fn take_settings_request() -> bool {
    SETTINGS.swap(false, Ordering::Relaxed)
}

pub(crate) fn show() {
    PAGE.store(0, Ordering::Relaxed);
    QUIT.store(false, Ordering::Relaxed);
    ROW_AT.store(0, Ordering::Relaxed);
    OPEN.store(true, Ordering::Relaxed);
}

fn hide() {
    OPEN.store(false, Ordering::Relaxed);
}

pub(crate) fn opens(vk: usize) -> bool {
    vk == VK_ESCAPE && !chat_open() && !console::open() && lock().screen == Screen::Playing
}

pub(crate) fn pad(buttons: u32) {
    const START: u32 = 0x1;
    const LB: u32 = 0x400;
    const RB: u32 = 0x800;
    const X: u32 = 0x10;
    if !open() {
        if buttons & START != 0 && !chat_open() && !console::open() && lock().screen == Screen::Playing {
            show();
        }
        return;
    }
    let keys = [(START, VK_ESCAPE), (LB, VK_Q), (RB, VK_E), (X, VK_X)];
    for (bit, vk) in keys.into_iter().chain(PAD_KEYS) {
        if buttons & bit != 0 {
            key_down(vk);
        }
    }
}

fn shift(delta: usize) {
    PAGE.store((PAGE.load(Ordering::Relaxed) + delta) % PAGES, Ordering::Relaxed);
}

fn disconnect() {
    let mut s = lock();
    s.outbox.push("BYE".to_string());
    s.me = None;
    s.remotes.clear();
    s.chars = [None, None, None];
    s.money = None;
    s.job = None;
    set_screen(&mut s, Screen::Connecting);
    MENU_SHOWN.store(true, Ordering::Relaxed);
    close_chat(&mut s);
    hide();
}

fn validate(row: usize) {
    match row {
        0 => hide(),
        1 => disconnect(),
        _ => std::process::exit(0),
    }
}

pub(crate) fn key_down(vk: usize) {
    if QUIT.load(Ordering::Relaxed) {
        let row = ROW_AT.load(Ordering::Relaxed);
        match vk {
            VK_ESCAPE | VK_X => QUIT.store(false, Ordering::Relaxed),
            VK_UP => ROW_AT.store((row + 2) % 3, Ordering::Relaxed),
            VK_DOWN => ROW_AT.store((row + 1) % 3, Ordering::Relaxed),
            VK_RETURN => {
                QUIT.store(false, Ordering::Relaxed);
                validate(row);
            }
            _ => {}
        }
        return;
    }
    match vk {
        VK_ESCAPE => hide(),
        VK_Q | VK_LEFT => shift(PAGES - 1),
        VK_E | VK_RIGHT => shift(1),
        VK_X => {
            ROW_AT.store(0, Ordering::Relaxed);
            QUIT.store(true, Ordering::Relaxed);
        }
        VK_F1 => disconnect(),
        VK_RETURN if PAGE.load(Ordering::Relaxed) == 4 => {
            SETTINGS.store(true, Ordering::Relaxed);
            hide();
        }
        _ => {}
    }
}

fn cap(p: &mut Painter, label: &str, x: f32, cy: f32, u: f32) -> f32 {
    let tok = token(14.0 * u, true);
    let w = (p.measure(label, tok, false) + 18.0 * u).max(28.0 * u);
    p.rect(Rect::new(x, cy - 14.0 * u, w, 28.0 * u), PAPER, 5.0 * u);
    let tw = p.measure(label, tok, false);
    p.text(label, x + (w - tw) * 0.5, cy + 5.0 * u, tok, INK, false);
    w
}

fn label(p: &mut Painter, text: &str, x: f32, y: f32, size: f32, color: Rgba, u: f32) {
    spaced(p, text, x, y, token(size * u, true), color, 2.4 * u);
}

fn row(p: &mut Painter, r: Rect, name: &str, value: &str, value_color: Rgba, on: bool, u: f32) {
    p.rect(r, if on { PAPER } else { ROW }, 0.0);
    let base = r.y + r.h * 0.5 + 8.0 * u;
    let tok = token(23.0 * u, true);
    p.text(name, r.x + 22.0 * u, base, tok, if on { INK } else { PAPER }, false);
    let vtok = token(24.0 * u, true);
    let vw = p.measure(value, vtok, true);
    p.text(value, r.right() - 22.0 * u - vw, base, vtok, if on { INK } else { value_color }, true);
}

fn big(p: &mut Painter, lines: &[&str], x: f32, y: f32, u: f32) -> f32 {
    let tok = token(150.0 * u, true);
    let mut base = y + 120.0 * u;
    for line in lines {
        p.text(line, x + 3.0 * u, base, tok, ROSE.with_alpha(70), false);
        p.text(line, x, base, tok, PAPER, false);
        base += 138.0 * u;
    }
    base - 138.0 * u + 20.0 * u
}

fn facts(p: &mut Painter, items: &[(&str, String)], x: f32, y: f32, u: f32) {
    let ltok = token(14.0 * u, true);
    let vtok = token(28.0 * u, true);
    for (line, chunk) in items.chunks(3).enumerate() {
        let top = y + line as f32 * 76.0 * u;
        let mut cx = x;
        for (name, value) in chunk {
            spaced(p, name, cx, top, ltok, MUTED, 2.0 * u);
            p.text(value, cx, top + 34.0 * u, vtok, PAPER, false);
            cx += p.measure(value, vtok, false).max(p.measure(name, ltok, false) + 30.0 * u) + 56.0 * u;
        }
    }
}

fn silhouette(p: &mut Painter, x: f32, y: f32, u: f32) {
    for i in 0..14 {
        let k = i as f32 * 12.0 * u;
        p.rect(Rect::new(x + 20.0 * u + k * 0.5, y + 80.0 * u + k * 0.6, 400.0 * u - k, 620.0 * u - k * 1.2), ROSE.with_alpha(6), 200.0 * u);
    }
    let body = Rgba::hex(0x160B1A);
    p.rect(Rect::new(x + 156.0 * u, y + 40.0 * u, 88.0 * u, 112.0 * u), ROSE.with_alpha(60), 44.0 * u);
    p.rect(Rect::new(x + 158.0 * u, y + 42.0 * u, 84.0 * u, 108.0 * u), body, 42.0 * u);
    p.rect(Rect::new(x + 70.0 * u, y + 168.0 * u, 260.0 * u, 300.0 * u), body, 46.0 * u);
    p.rect(Rect::new(x + 108.0 * u, y + 440.0 * u, 84.0 * u, 360.0 * u), body, 10.0 * u);
    p.rect(Rect::new(x + 208.0 * u, y + 440.0 * u, 84.0 * u, 360.0 * u), body, 10.0 * u);
}

fn fmt_money(v: i64) -> String {
    let digits = v.abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(' ');
        }
        out.push(c);
    }
    format!("{}{out} $", if v < 0 { "-" } else { "" })
}

pub(crate) fn paint(p: &mut Painter, s: &State, w: f32, h: f32) {
    let u = h / 900.0;
    let page = PAGE.load(Ordering::Relaxed);
    p.set_opacity(1.0);
    p.gradient(Rect::new(0.0, 0.0, w, h), SKY, 170.0, 0.0);
    p.gradient(Rect::new(0.0, 0.0, w, h), [Rgba::hex(0x1A0A24).with_alpha(110), Rgba::hex(0x160820).with_alpha(110), Rgba::hex(0x0C0512).with_alpha(225)], 180.0, 0.0);
    let (lx, rx) = (w * 0.075, w * 0.925);
    let top = 180.0 * u;
    let me = s.chars[s.chosen].as_ref();
    let name = me.map_or_else(|| "Joueur".to_string(), |c| format!("{} {}", c.first, c.last));
    let job = s.job.clone().or_else(|| me.map(|c| c.job.clone()).filter(|j| !j.is_empty())).unwrap_or_else(|| "Sans emploi".to_string());
    let (cash, bank) = s.money.map_or(("-".to_string(), "-".to_string()), |(c, b)| (fmt_money(c), fmt_money(b)));
    let title = server_title(s).to_uppercase();
    let count = format!("{} / {}", s.remotes.len() + 1, s.max);

    let side = |p: &mut Painter, head: &str| label(p, head, rx - 480.0 * u, top, 16.0, MUTED, u);
    let line = |i: usize| Rect::new(rx - 480.0 * u, top + 20.0 * u + i as f32 * 59.0 * u, 480.0 * u, 56.0 * u);
    match page {
        0 => {
            silhouette(p, w * 0.36, 96.0 * u, u);
            label(p, "CITOYEN", lx, top, 18.0, ROSE, u);
            let (first, last) = me.map_or(("JOUEUR".to_string(), String::new()), |c| (c.first.to_uppercase(), c.last.to_uppercase()));
            let end = big(p, &[first.as_str(), last.as_str()], lx, top + 14.0 * u, u);
            let born = me.map_or(String::new(), |c| c.birth.clone());
            facts(p, &[("MÉTIER", job), ("NAISSANCE", born)], lx, end + 50.0 * u, u);
            side(p, "FINANCES");
            row(p, line(0), "Liquide", &cash, GREEN, true, u);
            row(p, line(1), "Banque", &bank, BLUE, false, u);
        }
        1 => {
            label(p, "ÉCRAN DU JEU", lx, top, 18.0, ROSE, u);
            let end = big(p, &["CARTE"], lx, top + 14.0 * u, u);
            p.text("Carte de la ville non disponible pour le moment.", lx, end + 60.0 * u, token(24.0 * u, false), PAPER.with_alpha(215), false);
        }
        2 => {
            label(p, "EN LIGNE", lx, top, 18.0, ROSE, u);
            let words: Vec<&str> = title.splitn(2, ' ').collect();
            let end = big(p, &words, lx, top + 14.0 * u, u);
            facts(p, &[("JOUEURS", count.clone()), ("PERSONNAGE", name.clone()), ("MÉTIER", job), ("LIQUIDE", cash), ("BANQUE", bank)], lx, end + 50.0 * u, u);
            side(p, "JOUEURS CONNECTÉS");
            let id = s.me.map_or(String::new(), |id| format!("[{id}] "));
            let mut list = vec![format!("{id}{name}")];
            list.extend(s.remotes.iter().take(9).map(|r| r.name.clone()));
            for (i, who) in list.iter().enumerate() {
                row(p, line(i), who, "", PAPER, i == 0, u);
            }
        }
        3 => {
            label(p, "COMMANDES ET TOUCHES", lx, top, 18.0, ROSE, u);
            let end = big(p, &["AIDE"], lx, top + 14.0 * u, u);
            let keys = [("T", "Ouvrir le chat"), ("F8", "Console"), ("F2", "Menu"), ("I", "Inventaire"), ("F6", "Métier")];
            for (i, (k, v)) in keys.iter().enumerate() {
                let cy = end + 50.0 * u + i as f32 * 48.0 * u;
                let cw = cap(p, k, lx, cy, u);
                p.text(v, lx + cw + 16.0 * u, cy + 8.0 * u, token(22.0 * u, true), PAPER, false);
            }
            side(p, "COMMANDES RP");
            let cmds = [("/aide", "Toutes les commandes"), ("/inv", "Inventaire"), ("/utiliser", "Utiliser un objet"), ("/donner", "Donner un objet"), ("/jeter", "Jeter un objet"), ("/acheter", "Acheter"), ("/retirer", "Retirer"), ("/fouiller", "Fouiller"), ("/me", "Décrire une action")];
            for (i, (k, v)) in cmds.iter().enumerate() {
                row(p, line(i), k, v, PAPER.with_alpha(200), i == 0, u);
            }
        }
        _ => {
            label(p, "ÉCRAN DU JEU", lx, top, 18.0, ROSE, u);
            let end = big(p, &["RÉGLAGES"], lx, top + 14.0 * u, u);
            p.text("Graphismes, son, commandes et affichage.", lx, end + 60.0 * u, token(24.0 * u, false), PAPER.with_alpha(215), false);
            row(p, Rect::new(lx, end + 100.0 * u, 480.0 * u, 56.0 * u), "Ouvrir les réglages", "", PAPER, true, u);
        }
    }

    p.rect(Rect::new(0.0, 0.0, w, 84.0 * u), Rgba::hex(0x0E0A14).with_alpha(240), 0.0);
    p.gradient(Rect::new(0.0, 84.0 * u, w, 3.0 * u), [ROSE_DEEP, ROSE, AMBER], 90.0, 0.0);
    label(p, "EN PAUSE", 40.0 * u, 50.0 * u, 17.0, MUTED, u);
    let tabs = [title.clone(), "CARTE".to_string(), "SERVEUR".to_string(), "AIDE".to_string(), "RÉGLAGES".to_string()];
    let ttok = token(27.0 * u, true);
    let gap = 38.0 * u;
    let total: f32 = tabs.iter().map(|t| p.measure(t, ttok, false)).sum::<f32>() + gap * 4.0 + 2.0 * (46.0 * u);
    let mut x = (w - total) * 0.5;
    x += cap(p, "Q", x, 42.0 * u, u) + gap;
    for (i, t) in tabs.iter().enumerate() {
        let tw = p.measure(t, ttok, false);
        let on = i == page;
        p.text(t, x, 52.0 * u, ttok, if on { ROSE } else { PAPER }, false);
        if on {
            p.rect(Rect::new(x, 64.0 * u, tw, 3.0 * u), ROSE, 0.0);
        }
        x += tw + gap;
    }
    cap(p, "E", x, 42.0 * u, u);

    let fy = h - 40.0 * u;
    let mut fx = lx;
    for (k, v) in [("Échap", "Reprendre"), ("Entrée", "Sélectionner"), ("F1", "Changer de personnage"), ("X", "Quitter")] {
        fx += cap(p, k, fx, fy, u) + 10.0 * u;
        fx += p.text(v, fx, fy + 6.0 * u, token(19.0 * u, true), PAPER, false) + 32.0 * u;
    }
    let dot = 8.0 * u;
    let ctok = token(19.0 * u, true);
    let cw = p.measure(&count, ctok, false);
    p.rect(Rect::new(rx - cw - 22.0 * u, fy - dot * 0.5, dot, dot), GREEN, dot * 0.5);
    p.text(&count, rx - cw, fy + 6.0 * u, ctok, PAPER.with_alpha(190), false);

    if QUIT.load(Ordering::Relaxed) {
        p.rect(Rect::new(0.0, 0.0, w, h), Rgba::hex(0x0A050E).with_alpha(190), 0.0);
        let (bw, bx) = (520.0 * u, (w - 520.0 * u) * 0.5);
        label(p, "QUITTER", bx, h * 0.5 - 130.0 * u, 18.0, ROSE, u);
        let at = ROW_AT.load(Ordering::Relaxed);
        for (i, text) in QUIT_ROWS.iter().enumerate() {
            row(p, Rect::new(bx, h * 0.5 - 100.0 * u + i as f32 * 59.0 * u, bw, 56.0 * u), text, "", PAPER, i == at, u);
        }
    }
}
