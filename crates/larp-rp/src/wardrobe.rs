use super::*;

const PINK: Rgba = Rgba::hex(0xFF5FA2);
const ORANGE: Rgba = Rgba::hex(0xFFA24C);
const INK: Rgba = Rgba::hex(0x14081C);
const PANEL_BG: Rgba = Rgba::hex(0x0C0712).with_alpha(232);
const ROW_BG: Rgba = Rgba::hex(0x1A0F24).with_alpha(215);
const ROW_ON: Rgba = Rgba::hex(0xF5EEF8);
const VISIBLE: usize = 8;
const MAX_OUTFITS: usize = 10;

static OPEN: AtomicBool = AtomicBool::new(false);
static STATE: Mutex<State> = Mutex::new(State::new());

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Outfits,
    Garage,
}

struct Outfit {
    name: String,
    have: u32,
    total: u32,
}

struct Car {
    plate: String,
    model: String,
    out: bool,
    garage: String,
    mine: bool,
}

struct State {
    tab: Tab,
    sel: usize,
    confirm: bool,
    outfits: Vec<Outfit>,
    cars: Vec<Car>,
}

impl State {
    const fn new() -> Self {
        Self { tab: Tab::Outfits, sel: 0, confirm: false, outfits: Vec::new(), cars: Vec::new() }
    }

    fn rows(&self) -> usize {
        match self.tab {
            Tab::Outfits => self.outfits.len() + 1,
            Tab::Garage => self.cars.len(),
        }
    }

    fn open_event(&self) -> String {
        match self.tab {
            Tab::Outfits => jobs::event("garderobe:ouvrir", &[]),
            Tab::Garage => jobs::event("garage:ouvrir", &[]),
        }
    }
}

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub(crate) fn open() -> bool {
    OPEN.load(Ordering::Relaxed)
}

pub(crate) fn event_in(name: &str, payload: &str) {
    let a = jobs::args(payload);
    let rows = jobs::lines(a.first());
    let mut w = state();
    let tab = if name == "garderobe:ouvrir" { Tab::Outfits } else { Tab::Garage };
    match tab {
        Tab::Outfits => {
            w.outfits = rows
                .iter()
                .map(|l| Outfit { name: l.first().cloned().unwrap_or_default(), have: l.get(1).and_then(|v| v.parse().ok()).unwrap_or(0), total: l.get(2).and_then(|v| v.parse().ok()).unwrap_or(0) })
                .collect();
        }
        Tab::Garage => {
            w.cars = rows
                .iter()
                .map(|l| Car {
                    plate: l.first().cloned().unwrap_or_default(),
                    model: l.get(1).cloned().unwrap_or_default(),
                    out: l.get(2).is_some_and(|v| v == "1"),
                    garage: l.get(3).cloned().unwrap_or_default(),
                    mine: l.get(4).is_some_and(|v| v == "1"),
                })
                .collect();
        }
    }
    if open() {
        let last = w.rows().saturating_sub(1);
        w.sel = w.sel.min(last);
    } else {
        w.tab = tab;
        w.sel = 0;
        w.confirm = false;
        OPEN.store(true, Ordering::Relaxed);
    }
}

fn next_name(outfits: &[Outfit]) -> String {
    (1..).map(|n| format!("Tenue {n}")).find(|n| !outfits.iter().any(|o| &o.name == n)).unwrap_or_default()
}

pub(crate) fn key_down(vk: usize) {
    let mut out = Vec::new();
    {
        let mut w = state();
        if vk != VK_RETURN && vk != VK_DELETE {
            w.confirm = false;
        }
        let n = w.rows();
        match vk {
            VK_ESCAPE | VK_BACK => OPEN.store(false, Ordering::Relaxed),
            VK_TAB | VK_LEFT | VK_RIGHT => {
                w.tab = if w.tab == Tab::Outfits { Tab::Garage } else { Tab::Outfits };
                w.sel = 0;
                out.push(w.open_event());
            }
            VK_UP if n > 0 => w.sel = (w.sel + n - 1) % n,
            VK_DOWN if n > 0 => w.sel = (w.sel + 1) % n,
            VK_RETURN => match w.tab {
                Tab::Outfits if w.sel == 0 => {
                    if w.outfits.len() < MAX_OUTFITS {
                        out.push(jobs::event("garderobe:sauver", &[jobs::quote(&next_name(&w.outfits))]));
                    }
                }
                Tab::Outfits => {
                    if let Some(o) = w.outfits.get(w.sel - 1) {
                        out.push(jobs::event("garderobe:mettre", &[jobs::quote(&o.name)]));
                    }
                }
                Tab::Garage => {
                    if let Some(c) = w.cars.get(w.sel) {
                        let name = if c.out { "garage:ranger" } else { "garage:sortir" };
                        out.push(jobs::event(name, &[jobs::quote(&c.plate)]));
                    }
                }
            },
            VK_DELETE if w.tab == Tab::Outfits && w.sel > 0 => {
                if w.confirm {
                    if let Some(o) = w.outfits.get(w.sel - 1) {
                        out.push(jobs::event("garderobe:suppr", &[jobs::quote(&o.name)]));
                    }
                    w.confirm = false;
                } else {
                    w.confirm = true;
                }
            }
            _ => {}
        }
    }
    if !out.is_empty() {
        lock().outbox.extend(out);
    }
}

fn draw_row(p: &mut Painter, x: f32, y: f32, w: f32, on: bool, u: f32, label: &str, sub: &str, right: &str, accent: Option<Rgba>) {
    p.rect(Rect::new(x, y, w, 4.7 * u), if on { ROW_ON } else { ROW_BG }, 0.2 * u);
    let mid = y + 2.35 * u;
    let tok = token(1.6 * u, true);
    let small = token(1.2 * u, false);
    let ink = if on { INK } else { WHITE };
    let faint = if on { INK.with_alpha(150) } else { MUTED };
    let rw = if let Some(c) = accent {
        let bt = token(1.1 * u, true);
        let bw = p.measure(right, bt, false) + 1.4 * u;
        p.rect(Rect::new(x + w - 1.4 * u - bw, mid - 1.0 * u, bw, 2.0 * u), c, 0.4 * u);
        p.text(right, x + w - 1.4 * u - bw + 0.7 * u, mid + bt.size * 0.36, bt, INK, false);
        bw + 1.0 * u
    } else if right.is_empty() {
        0.0
    } else {
        p.text_right(right, x + w - 1.4 * u, mid + small.size * 0.36, small, faint, true);
        p.measure(right, small, true) + 1.0 * u
    };
    let max = w - 2.8 * u - rw;
    if sub.is_empty() {
        let t = fit(p, label, tok, max);
        p.text(&t, x + 1.4 * u, mid + tok.size * 0.36, tok, ink, false);
    } else {
        let t = fit(p, label, token(1.5 * u, true), max);
        p.text(&t, x + 1.4 * u, mid - 0.3 * u, token(1.5 * u, true), ink, false);
        let s = fit(p, sub, small, max);
        p.text(&s, x + 1.4 * u, mid + 1.7 * u, small, faint, false);
    }
}

fn hints(p: &mut Painter, list: &[(&str, &str)], x: f32, y: f32, u: f32) {
    let key_tok = token(1.0 * u, true);
    let label_tok = token(1.2 * u, true);
    let mut cx = x + 1.4 * u;
    let mid = y + 1.95 * u;
    for (k, l) in list {
        let kw = (p.measure(k, key_tok, false) + 1.0 * u).max(2.0 * u);
        p.rect(Rect::new(cx, mid - 0.95 * u, kw, 1.9 * u), ROW_ON, 0.4 * u);
        p.text(k, cx + 0.5 * u, mid + key_tok.size * 0.36, key_tok, INK, false);
        cx += kw + 0.7 * u;
        cx += p.text(l, cx, mid + label_tok.size * 0.36, label_tok, MUTED, false) + 1.4 * u;
    }
}

pub(crate) fn paint(p: &mut Painter, u: f32) {
    let w = state();
    let (x, y0, pw) = (3.5 * u, 4.4 * u, 34.0 * u);
    let n = w.rows();
    let shown = n.min(VISIBLE);
    let first = if w.sel >= VISIBLE { w.sel + 1 - VISIBLE } else { 0 };
    let body = (shown.max(1)) as f32 * 5.0 * u + 0.5 * u;
    let total = 7.4 * u + 4.0 * u + 0.6 * u + body + 0.4 * u + 3.9 * u;
    p.rect(Rect::new(x, y0, pw, total), PANEL_BG, 0.0);
    let title = if w.tab == Tab::Outfits { "GARDE-ROBE" } else { "GARAGE" };
    let sub = match w.tab {
        Tab::Outfits => format!("{} / {} tenues", w.outfits.len(), MAX_OUTFITS),
        Tab::Garage => format!("{} véhicule(s)", w.cars.len()),
    };
    spaced(p, title, x + 1.6 * u, y0 + 3.8 * u, token(2.6 * u, true), WHITE, 0.18 * u);
    p.text(&sub, x + 1.6 * u, y0 + 6.2 * u, token(1.3 * u, false), MUTED, false);
    p.rect(Rect::new(x, y0 + 7.1 * u, pw, 0.3 * u), PINK, 0.0);
    let mut y = y0 + 7.4 * u;
    let half = pw / 2.0;
    for (i, (label, tab)) in [("Tenues", Tab::Outfits), ("Garage", Tab::Garage)].into_iter().enumerate() {
        let r = Rect::new(x + i as f32 * half, y, half, 4.0 * u);
        let on = w.tab == tab;
        p.rect(r, if on { PINK } else { ROW_BG }, 0.0);
        let tok = token(1.5 * u, true);
        let tw = p.measure(label, tok, false);
        p.text(label, r.x + (half - tw) * 0.5, r.y + 2.6 * u, tok, if on { INK } else { MUTED }, false);
    }
    y += 4.6 * u;
    if n == 0 {
        p.rect(Rect::new(x + 0.4 * u, y, pw - 0.8 * u, 4.7 * u), ROW_BG, 0.2 * u);
        p.text("Aucun véhicule", x + 1.8 * u, y + 3.0 * u, token(1.5 * u, false), MUTED, false);
        y += 5.0 * u;
    }
    for i in (first..n).take(VISIBLE) {
        let on = i == w.sel;
        let (rx, rw) = (x + 0.4 * u, pw - 0.8 * u);
        match w.tab {
            Tab::Outfits if i == 0 => {
                let full = w.outfits.len() >= MAX_OUTFITS;
                draw_row(p, rx, y, rw, on, u, "Enregistrer la tenue actuelle", "", if full { "plein" } else { "+" }, None);
            }
            Tab::Outfits => {
                let o = &w.outfits[i - 1];
                let confirm = on && w.confirm;
                let right = if confirm { "Suppr : confirmer".to_string() } else { format!("{}/{}", o.have, o.total) };
                let sub = if o.have < o.total { "pièces manquantes" } else { "complète" };
                draw_row(p, rx, y, rw, on, u, &o.name, sub, &right, confirm.then_some(ORANGE));
            }
            Tab::Garage => {
                let c = &w.cars[i];
                let sub = format!("{} · {}{}", c.plate, c.garage, if c.mine { "" } else { " · clé" });
                let (right, color) = if c.out { ("Sorti", ORANGE) } else { ("Rangé", PINK) };
                draw_row(p, rx, y, rw, on, u, &c.model, &sub, right, Some(color));
            }
        }
        y += 5.0 * u;
    }
    y += 0.5 * u + 0.4 * u;
    p.rect(Rect::new(x, y, pw, 3.9 * u), ROW_BG, 0.0);
    let action = if w.tab == Tab::Outfits { "Mettre" } else { "Sortir / ranger" };
    let list: &[(&str, &str)] = if w.tab == Tab::Outfits { &[("↑↓", "Choisir"), ("←→", "Onglet"), ("Entrée", action), ("Suppr", "Effacer")] } else { &[("↑↓", "Choisir"), ("←→", "Onglet"), ("Entrée", action), ("Échap", "Fermer")] };
    hints(p, list, x, y, u);
    p.set_opacity(1.0);
}
