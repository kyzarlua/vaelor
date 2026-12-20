use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};

use larp_ui::primitives::Shape;

use super::*;

const VK_SPACE: usize = 0x20;
const VK_PRIOR: usize = 0x21;
const VK_NEXT: usize = 0x22;
const VK_G: usize = 0x47;
const VK_I: usize = 0x49;

const ACC: Rgba = Rgba::hex(0xFF5FA2);
const GRAD: [Rgba; 3] = [Rgba::hex(0xC2185B), Rgba::hex(0xFF5FA2), Rgba::hex(0xFFA24C)];
const CELL: Rgba = WHITE.with_alpha(20);
const TAG: Rgba = Rgba::hex(0x08060C).with_alpha(153);
const DIM: Rgba = Rgba::hex(0x0A040C);
const HUES: [u32; 6] = [0xC2185B, 0x4FA3FF, 0x57C785, 0xFFA24C, 0x9B6BFF, 0xE5C14A];
const COLS: usize = 4;
const ROWS: usize = 5;
const TABS: [&str; 4] = ["Tout", "Objets", "Vêtements", "Papiers"];

static OPEN: AtomicBool = AtomicBool::new(false);
static INV: Mutex<Inv> = Mutex::new(Inv::new());

#[derive(Clone)]
enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    fn text(&self, key: &str) -> String {
        match self.get(key) {
            Some(Json::Str(s)) => s.clone(),
            _ => String::new(),
        }
    }

    fn num(&self, key: &str) -> f64 {
        match self.get(key) {
            Some(Json::Num(n)) => *n,
            _ => 0.0,
        }
    }

    fn flag(&self, key: &str) -> bool {
        matches!(self.get(key), Some(Json::Bool(true)))
    }

    fn list(&self, key: &str) -> &[Json] {
        match self.get(key) {
            Some(Json::Arr(a)) => a,
            _ => &[],
        }
    }
}

fn skip(b: &[u8], i: &mut usize) {
    while b.get(*i).is_some_and(u8::is_ascii_whitespace) {
        *i += 1;
    }
}

fn string(b: &[u8], i: &mut usize) -> Option<String> {
    *i += 1;
    let mut out = Vec::new();
    loop {
        let c = *b.get(*i)?;
        *i += 1;
        match c {
            b'"' => return Some(String::from_utf8_lossy(&out).into_owned()),
            b'\\' => {
                let e = *b.get(*i)?;
                *i += 1;
                match e {
                    b'n' => out.push(b'\n'),
                    b't' => out.push(b'\t'),
                    b'u' => {
                        let hex = std::str::from_utf8(b.get(*i..*i + 4)?).ok()?;
                        *i += 4;
                        let ch = char::from_u32(u32::from_str_radix(hex, 16).ok()?).unwrap_or('?');
                        let mut buf = [0u8; 4];
                        out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                    }
                    other => out.push(other),
                }
            }
            other => out.push(other),
        }
    }
}

fn value(b: &[u8], i: &mut usize) -> Option<Json> {
    skip(b, i);
    match *b.get(*i)? {
        b'{' => {
            *i += 1;
            let mut fields = Vec::new();
            loop {
                skip(b, i);
                match *b.get(*i)? {
                    b'}' => {
                        *i += 1;
                        return Some(Json::Obj(fields));
                    }
                    b',' => *i += 1,
                    b'"' => {
                        let key = string(b, i)?;
                        skip(b, i);
                        if *b.get(*i)? != b':' {
                            return None;
                        }
                        *i += 1;
                        fields.push((key, value(b, i)?));
                    }
                    _ => return None,
                }
            }
        }
        b'[' => {
            *i += 1;
            let mut items = Vec::new();
            loop {
                skip(b, i);
                match *b.get(*i)? {
                    b']' => {
                        *i += 1;
                        return Some(Json::Arr(items));
                    }
                    b',' => *i += 1,
                    _ => items.push(value(b, i)?),
                }
            }
        }
        b'"' => string(b, i).map(Json::Str),
        b't' => {
            *i += 4;
            Some(Json::Bool(true))
        }
        b'f' => {
            *i += 5;
            Some(Json::Bool(false))
        }
        b'n' => {
            *i += 4;
            Some(Json::Null)
        }
        _ => {
            let start = *i;
            while b.get(*i).is_some_and(|c| matches!(c, b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')) {
                *i += 1;
            }
            std::str::from_utf8(&b[start..*i]).ok()?.parse().ok().map(Json::Num)
        }
    }
}

fn parse(text: &str) -> Option<Json> {
    value(text.as_bytes(), &mut 0)
}

#[derive(Clone, Default)]
struct Item {
    id: u32,
    nom: String,
    label: String,
    n: u32,
    poids: f32,
    prix: u32,
    clothes: bool,
}

#[derive(Clone, Default)]
struct Etat {
    cases: usize,
    raccourcis: usize,
    poids: f32,
    max: f32,
    porte: Vec<(String, String)>,
    items: Vec<Item>,
}

struct Cible {
    id: u32,
    nom: String,
    etat: Etat,
}

struct Shop {
    label: String,
    items: Vec<Item>,
}

#[derive(Clone)]
pub struct Piece {
    pub place: String,
    pub comp: Option<u32>,
    pub prop: Option<u32>,
    pub porte: bool,
    pub modele: u32,
    pub coloris: u32,
}

struct Inv {
    wait: bool,
    etat: Option<Etat>,
    tenue: Vec<Piece>,
    shop: Option<Shop>,
    cible: Option<Cible>,
    tab: usize,
    cur: usize,
    cur2: usize,
    right: bool,
    pick: Option<usize>,
    worn_view: bool,
    tcur: usize,
}

impl Inv {
    const fn new() -> Self {
        Self {
            wait: false,
            etat: None,
            tenue: Vec::new(),
            shop: None,
            cible: None,
            tab: 0,
            cur: 0,
            cur2: 0,
            right: false,
            pick: None,
            worn_view: false,
            tcur: 0,
        }
    }

    fn two(&self) -> bool {
        self.shop.is_some() || self.cible.is_some()
    }

    fn close(&mut self) {
        self.wait = false;
        self.shop = None;
        self.cible = None;
        self.right = false;
        self.pick = None;
        self.worn_view = false;
        OPEN.store(false, Ordering::Relaxed);
    }
}

fn inv() -> MutexGuard<'static, Inv> {
    INV.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn open() -> bool {
    OPEN.load(Ordering::Relaxed)
}

pub fn tenue() -> Vec<Piece> {
    inv().tenue.clone()
}

fn send(name: &str, args: &str) {
    lock().outbox.push(format!("EVENT {name}\t{args}"));
}

fn item_of(j: &Json, id_key: &str) -> Item {
    Item {
        id: j.num(id_key) as u32,
        nom: j.text("nom"),
        label: j.text("label"),
        n: (j.num("n") as u32).max(1),
        poids: j.num("poids") as f32,
        prix: j.num("prix") as u32,
        clothes: j.get("m").is_some_and(|m| matches!(m, Json::Obj(_))),
    }
}

fn etat_of(j: &Json) -> Etat {
    Etat {
        cases: j.num("cases") as usize,
        raccourcis: j.num("raccourcis") as usize,
        poids: j.num("poids") as f32,
        max: j.num("max") as f32,
        porte: j.list("porte").iter().map(|w| (w.text("place"), w.text("label"))).collect(),
        items: j.list("items").iter().map(|i| item_of(i, "s")).collect(),
    }
}

pub(super) fn event(name: &str, args: &str) {
    if !name.starts_with("inv:") {
        return;
    }
    let Some(Json::Arr(list)) = parse(args) else {
        return;
    };
    let Some(first) = list.first() else {
        return;
    };
    let mut g = inv();
    match name {
        "inv:etat" => {
            g.etat = Some(etat_of(first));
            if g.wait {
                g.wait = false;
                OPEN.store(true, Ordering::Relaxed);
            }
        }
        "inv:tenue" => {
            let opt = |p: &Json, k: &str| p.get(k).map(|_| p.num(k) as u32);
            g.tenue = first
                .as_list()
                .iter()
                .map(|p| Piece {
                    place: p.text("place"),
                    comp: opt(p, "comp"),
                    prop: opt(p, "prop"),
                    porte: p.flag("porte"),
                    modele: p.num("modele") as u32,
                    coloris: p.num("coloris") as u32,
                })
                .collect();
        }
        "inv:boutique" => {
            g.shop = Some(Shop { label: first.text("label"), items: first.list("articles").iter().map(|i| item_of(i, "i")).collect() });
            g.cible = None;
            g.right = true;
            g.cur2 = 0;
            g.wait = false;
            OPEN.store(true, Ordering::Relaxed);
        }
        "inv:cible" => {
            let etat = first.get("etat").map(etat_of).unwrap_or_default();
            g.cible = Some(Cible { id: first.num("id") as u32, nom: first.text("nom"), etat });
            if g.shop.take().is_some() || !g.right {
                g.cur2 = 0;
            }
            g.right = true;
            g.wait = false;
            OPEN.store(true, Ordering::Relaxed);
        }
        _ => {}
    }
}

impl Json {
    fn as_list(&self) -> &[Json] {
        match self {
            Json::Arr(a) => a,
            _ => &[],
        }
    }
}

pub(super) fn request_open() {
    if open() {
        inv().close();
    } else {
        inv().wait = true;
        send("inv:ouvrir", "[]");
    }
}

pub(super) fn hotbar_key(vk: usize) -> bool {
    let slot = vk - 0x30;
    let known = inv().etat.as_ref().is_some_and(|e| e.items.iter().any(|i| i.id as usize == slot));
    if known {
        send("inv:utiliser", &format!("[{slot}]"));
    }
    known
}

fn cells(e: &Etat) -> Vec<Option<Item>> {
    let len = e.items.iter().map(|i| i.id as usize).max().unwrap_or(0).max(e.cases);
    let mut v = vec![None; len];
    for i in &e.items {
        if i.id >= 1 && (i.id as usize) <= len {
            v[i.id as usize - 1] = Some(i.clone());
        }
    }
    v
}

fn shop_cells(s: &Shop) -> Vec<Option<Item>> {
    let mut v: Vec<Option<Item>> = s.items.iter().cloned().map(Some).collect();
    while v.len() % COLS != 0 || v.len() < COLS * ROWS {
        v.push(None);
    }
    v
}

pub(super) fn key_down(vk: usize) {
    let out = handle(&mut inv(), vk);
    for (name, args) in out {
        send(name, &args);
    }
}

fn handle(g: &mut Inv, vk: usize) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    let left = g.etat.as_ref().map(cells).unwrap_or_default();
    let right: Vec<Option<Item>> = if let Some(s) = &g.shop {
        shop_cells(s)
    } else if let Some(c) = &g.cible {
        cells(&c.etat)
    } else {
        Vec::new()
    };
    match vk {
        VK_ESCAPE => {
            if g.pick.take().is_none() {
                g.close();
            }
        }
        VK_I => g.close(),
        VK_TAB => {
            g.worn_view = !g.worn_view;
            g.tcur = 0;
            g.pick = None;
        }
        VK_PRIOR => g.tab = (g.tab + TABS.len() - 1) % TABS.len(),
        VK_NEXT => g.tab = (g.tab + 1) % TABS.len(),
        VK_UP | VK_DOWN | VK_LEFT | VK_RIGHT if g.worn_view => {
            let len = g.tenue.len().max(1);
            match vk {
                VK_UP => g.tcur = (g.tcur + len - 1) % len,
                VK_DOWN => g.tcur = (g.tcur + 1) % len,
                _ => {}
            }
        }
        VK_UP | VK_DOWN | VK_LEFT | VK_RIGHT => {
            let two = g.two();
            let (len, cur) = if g.right { (right.len(), g.cur2) } else { (left.len(), g.cur) };
            let (row, col) = (cur / COLS, cur % COLS);
            let mut next = cur;
            match vk {
                VK_UP if cur >= COLS => next = cur - COLS,
                VK_DOWN if cur + COLS < len => next = cur + COLS,
                VK_LEFT if col > 0 => next = cur - 1,
                VK_RIGHT if col + 1 < COLS && cur + 1 < len => next = cur + 1,
                VK_LEFT if two && g.right => {
                    g.right = false;
                    g.cur = (row * COLS + COLS - 1).min(left.len().saturating_sub(1));
                    return out;
                }
                VK_RIGHT if two && !g.right && !right.is_empty() => {
                    g.right = true;
                    g.cur2 = (row * COLS).min(right.len() - 1);
                    return out;
                }
                _ => {}
            }
            if g.right {
                g.cur2 = next;
            } else {
                g.cur = next;
            }
        }
        VK_RETURN => {
            if g.worn_view {
                if let Some(p) = g.tenue.get(g.tcur).filter(|p| p.porte) {
                    out.push(("inv:retirer", format!("[\"{}\"]", p.place)));
                }
            } else if g.right {
                if let Some(Some(it)) = right.get(g.cur2) {
                    if g.shop.is_some() {
                        out.push(("inv:acheter", format!("[{},1]", it.id)));
                    } else {
                        out.push(("inv:prendre", format!("[{},{}]", it.id, it.n)));
                    }
                }
            } else if let Some(Some(it)) = left.get(g.cur) {
                out.push(("inv:utiliser", format!("[{}]", it.id)));
            }
        }
        VK_DELETE | VK_G if !g.worn_view && !g.right => {
            if let Some(Some(it)) = left.get(g.cur) {
                if vk == VK_DELETE {
                    out.push(("inv:jeter", format!("[{},1]", it.id)));
                } else {
                    out.push(("inv:donner", format!("[{},null,1]", it.id)));
                }
            }
        }
        VK_SPACE if !g.worn_view && !g.right => match g.pick.take() {
            None => {
                if left.get(g.cur).is_some_and(Option::is_some) {
                    g.pick = Some(g.cur);
                }
            }
            Some(from) if from != g.cur => {
                if let Some(Some(it)) = left.get(from) {
                    out.push(("inv:deplacer", format!("[{},{},{}]", from + 1, g.cur + 1, it.n)));
                }
            }
            Some(_) => {}
        },
        _ => {}
    }
    out
}

fn kg(v: f32) -> String {
    format!("{v:.1}").replace('.', ",")
}

fn hue(nom: &str) -> Rgba {
    let h = nom.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(u32::from(b)));
    Rgba::hex(HUES[h as usize % HUES.len()])
}

fn dimmed(tab: usize, it: &Item) -> bool {
    let paper = ["carte", "permis", "papier", "passeport"].iter().any(|k| it.nom.contains(k));
    match tab {
        1 => it.clothes,
        2 => !it.clothes,
        3 => !paper,
        _ => false,
    }
}

fn cell(p: &mut Painter, u: f32, r: Rect, it: Option<&Item>, sel: bool, picked: bool, dim: bool, key: Option<usize>) {
    if sel {
        p.gradient(r, GRAD, 120.0, 5.0 * u);
    } else {
        p.rect(r, CELL, 5.0 * u);
    }
    if picked {
        p.border(r, ACC, 2.0 * u, 5.0 * u, None);
    }
    if dim {
        p.set_opacity(0.22);
    }
    if let Some(it) = it {
        let ir = Rect::new(r.x + r.w * 0.5 - 20.0 * u, r.y + 16.0 * u, 40.0 * u, 40.0 * u);
        if it.clothes {
            p.shape(ir, Shape::Octagon, hue(&it.nom));
        } else {
            p.rect(ir, hue(&it.nom), 8.0 * u);
        }
        let tag = if it.prix > 0 { format!("{} $", it.prix) } else if it.n > 1 { it.n.to_string() } else { String::new() };
        if !tag.is_empty() {
            let tok = token(13.0 * u, true);
            let w = (p.measure(&tag, tok, true) + 10.0 * u).max(24.0 * u);
            p.rect(Rect::new(r.right() - w, r.y, w, 24.0 * u), TAG, 5.0 * u);
            p.text_center(&tag, r.right() - w * 0.5, r.y + 17.0 * u, tok, WHITE);
        }
        let tok = token(13.0 * u, true);
        let name = fit(p, &it.label, tok, r.w - 12.0 * u);
        p.text_center(&name, r.x + r.w * 0.5, r.bottom() - 8.0 * u, tok, WHITE);
    }
    if let Some(k) = key {
        p.rect(Rect::new(r.x, r.y, 22.0 * u, 22.0 * u), ACC.with_alpha(230), 5.0 * u);
        p.text_center(&k.to_string(), r.x + 11.0 * u, r.y + 16.0 * u, token(13.0 * u, true), WHITE);
    }
    p.set_opacity(1.0);
}

fn column(p: &mut Painter, u: f32, x: f32, y: f32, list: &[Option<Item>], cur: usize, focused: bool, pick: Option<usize>, tab: usize, hot: usize) {
    let top = (cur / COLS).saturating_sub(ROWS - 1) * COLS;
    for k in 0..COLS * ROWS {
        let idx = top + k;
        let r = Rect::new(x + (k % COLS) as f32 * 105.0 * u, y + (k / COLS) as f32 * 105.0 * u, 100.0 * u, 100.0 * u);
        let it = list.get(idx).and_then(Option::as_ref);
        let dim = tab > 0 && it.is_some_and(|i| i.prix == 0 && dimmed(tab, i));
        let key = (idx < hot).then_some(idx + 1);
        cell(p, u, r, it, focused && idx == cur, pick == Some(idx), dim, key);
    }
}

fn header(p: &mut Painter, u: f32, x: f32, y: f32, title: &str, sub: &str) {
    let r = Rect::new(x, y, 415.0 * u, 44.0 * u);
    p.rect(r, DIM.with_alpha(190), 5.0 * u);
    p.rect(Rect::new(x + 7.0 * u, y + 7.0 * u, 30.0 * u, 30.0 * u), ACC, 4.0 * u);
    p.text(title, x + 48.0 * u, y + 29.0 * u, token(19.0 * u, true), WHITE, false);
    p.text_right(sub, r.right() - 10.0 * u, y + 28.0 * u, token(14.0 * u, true), MUTED, false);
}

fn tabs(p: &mut Painter, u: f32, x: f32, y: f32, on: usize) {
    let mut cx = x;
    for (n, name) in TABS.iter().enumerate() {
        let tok = token(17.0 * u, true);
        let w = if n == on { 46.0 * u + p.measure(name, tok, false) + 8.0 * u } else { 46.0 * u };
        let r = Rect::new(cx, y, w, 44.0 * u);
        if n == on {
            p.gradient(r, GRAD, 120.0, 5.0 * u);
            p.text(name, cx + 38.0 * u, y + 29.0 * u, tok, WHITE, false);
        } else {
            p.rect(r, CELL, 5.0 * u);
        }
        let g = Rect::new(cx + 14.0 * u, y + 15.0 * u, 14.0 * u, 14.0 * u);
        match n {
            0 => p.rect(g, WHITE, 3.0 * u),
            1 => p.shape(g, Shape::Octagon, WHITE),
            2 => p.shape(g, Shape::TriangleUp, WHITE),
            _ => p.rect(Rect::new(g.x - 2.0 * u, g.y + 2.0 * u, 18.0 * u, 11.0 * u), WHITE, 2.0 * u),
        }
        cx += w + 3.0 * u;
    }
}

fn hints(p: &mut Painter, u: f32, x: f32, cy: f32, list: &[(&str, &str)]) {
    let tok = token(14.0 * u, true);
    let mut cx = x;
    for (k, label) in list {
        cx += p.keycap(k, cx, cy, WHITE) + 6.0 * u;
        cx += p.text(label, cx, cy + 5.0 * u, tok, SOFT_TEXT, false) + 14.0 * u;
    }
}

const SOFT_TEXT: Rgba = WHITE.with_alpha(184);

fn ring(p: &mut Painter, u: f32, cx: f32, cy: f32, r: f32, pct: f32) {
    let seg = 48;
    let at = |k: usize| {
        let a = k as f32 / seg as f32 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
        [cx + r * a.cos(), cy + r * a.sin()]
    };
    let lit = (pct.clamp(0.0, 1.0) * seg as f32).round() as usize;
    for k in 0..seg {
        let (c, w) = if k < lit { (ACC, 4.0 * u) } else { (WHITE.with_alpha(26), 3.0 * u) };
        p.segment(at(k), at(k + 1), w, c);
    }
}

pub(super) fn paint(p: &mut Painter, w: f32, h: f32) {
    if !open() {
        return;
    }
    let g = inv();
    let u = h / 900.0;
    let edge = DIM.with_alpha(184);
    let mid = DIM.with_alpha(51);
    let none = DIM.with_alpha(0);
    p.gradient(Rect::new(0.0, 0.0, w * 0.35, h), [edge, mid, none], 90.0, 0.0);
    p.gradient(Rect::new(w * 0.65, 0.0, w * 0.35, h), [edge, mid, none], 270.0, 0.0);
    let etat = g.etat.clone().unwrap_or_default();
    let left = cells(&etat);
    let (x0, y0) = (91.0 * u, 118.0 * u);
    let panel_y = y0 + 56.0 * u + ROWS as f32 * 105.0 * u;
    let big = token(40.0 * u, true);
    let small = token(12.0 * u, true);
    if g.worn_view {
        let x = x0;
        p.text("TENUE", x, y0 - 36.0 * u, small, ACC, false);
        p.text("Ce que tu portes", x, y0 - 4.0 * u, big, WHITE, false);
        let mut y = y0 + 20.0 * u;
        if g.tenue.is_empty() {
            p.text("Aucune tenue reçue", x, y + 20.0 * u, token(16.0 * u, true), MUTED, false);
        }
        for (n, piece) in g.tenue.iter().enumerate() {
            let r = Rect::new(x, y, 360.0 * u, 54.0 * u);
            if n == g.tcur {
                p.gradient(r, GRAD, 120.0, 5.0 * u);
            } else {
                p.rect(r, CELL, 5.0 * u);
            }
            let nom = etat.porte.iter().find(|(pl, _)| *pl == piece.place).map(|(_, l)| l.clone());
            let nom = nom.unwrap_or_else(|| if piece.porte { "Porté".into() } else { "Aucun".into() });
            let place = piece.place.to_uppercase();
            p.text(&place, x + 14.0 * u, y + 20.0 * u, small, if n == g.tcur { WHITE } else { ACC }, false);
            p.text(&nom, x + 14.0 * u, y + 42.0 * u, token(16.0 * u, true), if piece.porte { WHITE } else { MUTED }, false);
            y += 59.0 * u;
        }
        hints(p, u, x0, h - 50.0 * u, &[("Entrée", "Retirer"), ("Tab", "Inventaire"), ("Échap", "Fermer")]);
    } else {
        let two = g.two();
        let lx = if two { x0 } else { x0 };
        tabs(p, u, lx, y0, g.tab);
        let ly = y0 + 50.0 * u;
        column(p, u, lx, ly, &left, g.cur, !g.right, g.pick, g.tab, etat.raccourcis);
        let rx = x0 + 455.0 * u;
        let mut shown: Option<Item> = left.get(g.cur).cloned().flatten();
        if let Some(s) = &g.shop {
            let list = shop_cells(s);
            header(p, u, rx, y0, &s.label, "");
            column(p, u, rx, ly, &list, g.cur2, g.right, None, 0, 0);
            if g.right {
                shown = list.get(g.cur2).cloned().flatten();
            }
        } else if let Some(c) = &g.cible {
            let list = cells(&c.etat);
            let sub = format!("{} / {} kg", kg(c.etat.poids), kg(c.etat.max));
            header(p, u, rx, y0, &format!("Fouille : {}", c.nom), &sub);
            column(p, u, rx, ly, &list, g.cur2, g.right, None, 0, 0);
            if g.right {
                shown = list.get(g.cur2).cloned().flatten();
            }
        }
        let pr = Rect::new(lx, panel_y, if two { 870.0 * u } else { 415.0 * u }, 62.0 * u);
        p.rect(pr, CELL, 5.0 * u);
        if let Some(it) = shown {
            p.rect(Rect::new(pr.x + 8.0 * u, pr.y + 8.0 * u, 46.0 * u, 46.0 * u), hue(&it.nom), 6.0 * u);
            p.text(&fit(p, &it.label, token(15.0 * u, true), 260.0 * u), pr.x + 64.0 * u, pr.y + 26.0 * u, token(15.0 * u, true), WHITE, false);
            let sub = if it.prix > 0 { format!("{} $, {} kg", it.prix, kg(it.poids)) } else { format!("{} kg, quantité {}", kg(it.poids), it.n) };
            p.text(&sub, pr.x + 64.0 * u, pr.y + 46.0 * u, token(12.0 * u, false), MUTED, false);
        }
        let list: &[(&str, &str)] = if g.shop.is_some() && g.right {
            &[("Entrée", "Acheter"), ("Échap", "Fermer")]
        } else if g.cible.is_some() && g.right {
            &[("Entrée", "Prendre"), ("Échap", "Fermer")]
        } else if g.pick.is_some() {
            &[("Espace", "Poser ici"), ("Échap", "Annuler")]
        } else {
            &[("Entrée", "Utiliser"), ("G", "Donner"), ("Suppr", "Jeter"), ("Espace", "Déplacer"), ("Tab", "Tenue")]
        };
        hints(p, u, lx, panel_y + 82.0 * u, list);
    }
    let hx = w - 58.0 * u;
    let pct = if etat.max > 0.0 { etat.poids / etat.max } else { 0.0 };
    ring(p, u, hx - 16.0 * u, y0 + 16.0 * u, 14.0 * u, pct);
    p.text_right("POIDS", hx - 42.0 * u, y0 + 4.0 * u, token(10.0 * u, true), MUTED, false);
    p.text_right(&format!("{} / {} kg", kg(etat.poids), kg(etat.max)), hx - 42.0 * u, y0 + 24.0 * u, token(17.0 * u, true), WHITE, true);
    let size = 76.0 * u;
    let bx = (w - (5.0 * size + 4.0 * 5.0 * u)) * 0.5;
    for k in 0..5 {
        let it = etat.items.iter().find(|i| i.id as usize == k + 1).cloned();
        let lift = if g.pick.is_none() { 0.0 } else { 0.0 };
        let r = Rect::new(bx + k as f32 * (size + 5.0 * u), h - 24.0 * u - size + lift, size, size);
        cell(p, u, r, it.as_ref(), false, false, false, Some(k + 1));
    }
}
