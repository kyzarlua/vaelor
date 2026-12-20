use super::*;

const PINK: Rgba = Rgba::hex(0xFF5FA2);
const PINK_DEEP: Rgba = Rgba::hex(0xC2185B);
const ORANGE: Rgba = Rgba::hex(0xFFA24C);
const TEXT: Rgba = Rgba::hex(0xF6EFF7);
const INK: Rgba = Rgba::hex(0x120E18);
const DOCK: Rgba = Rgba::hex(0x0E0814).with_alpha(204);
const TOPBAR: Rgba = Rgba::hex(0x0E0A14).with_alpha(240);
const SOFT_TEXT: Rgba = Rgba::hex(0xF6EFF7).with_alpha(158);
const DIM_TEXT: Rgba = Rgba::hex(0xF6EFF7).with_alpha(107);
const BAD: Rgba = Rgba::hex(0xFF8C8C);

const STEP_NAMES: [&str; 4] = ["Identité", "Visage", "Tenue", "Récap"];
const FIELDS: usize = 4;

enum Kind {
    Num(usize),
    Names(&'static [&'static str]),
    Colors(&'static [u32]),
}

struct Ctl {
    key: &'static str,
    label: &'static str,
    group: &'static str,
    kind: Kind,
}

impl Ctl {
    fn len(&self) -> usize {
        match &self.kind {
            Kind::Num(n) => *n,
            Kind::Names(n) => n.len(),
            Kind::Colors(c) => c.len(),
        }
    }
}

const EYES: [u32; 8] = [0x4A3020, 0x6B4A2A, 0x3A6EA5, 0x3E8A55, 0x2A2A2E, 0x9A7B2A, 0x5A8AC0, 0x7A5A8A];
const HAIR: [u32; 8] = [0x120C0A, 0x3A2416, 0x6B4423, 0xA87B45, 0xD8B878, 0x9A3A1E, 0x8A8A90, 0xE8E4DC];
const CLOTH: [u32; 6] = [0x1E1A26, 0x6B1E2E, 0x2A5A3A, 0xC8B48A, 0x2A4A8A, 0xECE6EE];
const BEARD: [&str; 5] = ["Aucune", "Rasée", "Courte", "Moyenne", "Longue"];
const GLOVES: [&str; 4] = ["Aucun", "Cuir", "Laine", "Tactiques"];

const VISAGE: [Ctl; 7] = [
    Ctl { key: "visage", label: "Visage", group: "FORME", kind: Kind::Num(12) },
    Ctl { key: "peau", label: "Teint", group: "FORME", kind: Kind::Num(6) },
    Ctl { key: "yeux", label: "Couleur des yeux", group: "DÉTAILS", kind: Kind::Colors(&EYES) },
    Ctl { key: "sourcils", label: "Sourcils", group: "DÉTAILS", kind: Kind::Num(8) },
    Ctl { key: "barbe", label: "Barbe", group: "DÉTAILS", kind: Kind::Names(&BEARD) },
    Ctl { key: "cheveux", label: "Coupe", group: "CHEVEUX", kind: Kind::Num(12) },
    Ctl { key: "cheveux_couleur", label: "Couleur des cheveux", group: "CHEVEUX", kind: Kind::Colors(&HAIR) },
];

const TENUE: [Ctl; 8] = [
    Ctl { key: "haut", label: "Modèle", group: "HAUT", kind: Kind::Num(24) },
    Ctl { key: "haut_couleur", label: "Couleur", group: "HAUT", kind: Kind::Colors(&CLOTH) },
    Ctl { key: "tshirt", label: "T-shirt", group: "DESSOUS", kind: Kind::Num(8) },
    Ctl { key: "gants", label: "Gants", group: "DESSOUS", kind: Kind::Names(&GLOVES) },
    Ctl { key: "pantalon", label: "Pantalon", group: "BAS", kind: Kind::Num(16) },
    Ctl { key: "pantalon_couleur", label: "Couleur", group: "BAS", kind: Kind::Colors(&CLOTH) },
    Ctl { key: "chaussures", label: "Chaussures", group: "PIEDS", kind: Kind::Num(12) },
    Ctl { key: "chaussures_couleur", label: "Couleur", group: "PIEDS", kind: Kind::Colors(&CLOTH) },
];

pub(super) const LOOK_N: usize = VISAGE.len() + TENUE.len();

fn controls(step: usize) -> &'static [Ctl] {
    if step == 1 { &VISAGE } else { &TENUE }
}

fn base(step: usize) -> usize {
    if step == 2 { VISAGE.len() } else { 0 }
}

fn all() -> impl Iterator<Item = &'static Ctl> {
    VISAGE.iter().chain(TENUE.iter())
}

fn look_json(look: &[usize; LOOK_N]) -> String {
    let fields: Vec<String> = all().zip(look).map(|(c, v)| format!("\"{}\":{v}", c.key)).collect();
    format!("{{{}}}", fields.join(","))
}

pub(super) fn parse_look(payload: &str) -> Vec<(String, usize)> {
    let clean: String = payload.chars().filter(|c| !matches!(c, '[' | ']' | '{' | '}' | '"' | ' ')).collect();
    clean
        .split(',')
        .filter_map(|pair| pair.split_once(':'))
        .filter_map(|(k, v)| all().find(|c| c.key == k).zip(v.parse().ok()).map(|(c, v)| (c.key.to_string(), v)))
        .collect()
}

pub(super) fn key(s: &mut State, vk: usize, lparam: isize) {
    let step = s.form.step;
    match vk {
        VK_ESCAPE if step == 0 => set_screen(s, Screen::Select),
        VK_ESCAPE => back(s),
        VK_BACK if step > 0 => back(s),
        _ if step == 0 => identity_key(s, vk, lparam),
        VK_RETURN | VK_TAB if step == 3 => finish(s),
        VK_RETURN | VK_TAB => advance(s),
        VK_UP | VK_DOWN => {
            let n = controls(step).len();
            s.form.field = if vk == VK_DOWN { (s.form.field + 1) % n } else { (s.form.field + n - 1) % n };
        }
        VK_LEFT | VK_RIGHT if step < 3 => {
            let i = base(step) + s.form.field;
            let n = controls(step)[s.form.field].len();
            let v = &mut s.form.look[i];
            *v = if vk == VK_RIGHT { (*v + 1) % n } else { (*v + n - 1) % n };
        }
        _ => {}
    }
}

fn back(s: &mut State) {
    s.form.step -= 1;
    s.form.field = 0;
    s.error = None;
}

fn advance(s: &mut State) {
    s.form.step += 1;
    s.form.field = 0;
    s.error = None;
}

fn identity_key(s: &mut State, vk: usize, lparam: isize) {
    match vk {
        VK_TAB | VK_DOWN => s.form.field = (s.form.field + 1) % FIELDS,
        VK_UP => s.form.field = (s.form.field + FIELDS - 1) % FIELDS,
        VK_LEFT | VK_RIGHT if s.form.field == 3 => s.form.female = vk == VK_RIGHT,
        VK_BACK => {
            match s.form.field {
                0 => s.form.first.pop(),
                1 => s.form.last.pop(),
                2 => s.form.birth.pop(),
                _ => None,
            };
        }
        VK_RETURN => match menu::checked(&s.form) {
            Ok(_) => advance(s),
            Err(e) => s.error = Some(e.to_string()),
        },
        _ => {
            for c in typed(vk, lparam) {
                let form = &mut s.form;
                match form.field {
                    0 if menu::name_char(c) && form.first.chars().count() < PART_MAX => form.first.push(c),
                    1 if menu::name_char(c) && form.last.chars().count() < PART_MAX => form.last.push(c),
                    2 if c.is_ascii_digit() && form.birth.len() < 8 => form.birth.push(c),
                    _ => {}
                }
            }
        }
    }
}

fn finish(s: &mut State) {
    if let Ok((first, last, birth)) = menu::checked(&s.form) {
        let sex = if s.form.female { 'f' } else { 'm' };
        let slot = s.chosen;
        s.error = None;
        s.pending_look = Some((slot, look_json(&s.form.look)));
        s.outbox.push(format!("CREATE {slot}\t{first}\t{last}\t{birth}\t{sex}"));
    }
}

fn right_text(p: &mut Painter, text: &str, right: f32, baseline: f32, tok: TypeToken, color: Rgba) {
    let w = p.measure(text, tok, false);
    p.text(text, right - w, baseline, tok, color, false);
}

fn birth_display(birth: &str) -> String {
    let part = |a: usize, b: usize| birth.get(a..b.min(birth.len())).unwrap_or("");
    [part(0, 2), part(2, 4), part(4, 8)].iter().filter(|v| !v.is_empty()).copied().collect::<Vec<_>>().join(" / ")
}

fn dock_frame(p: &mut Painter, u: f32, h: f32, title: &str, sub: &str) -> Rect {
    let dock = Rect::new(40.0 * u, 116.0 * u, 420.0 * u, h - 228.0 * u);
    p.rect(dock, DOCK, 0.0);
    p.text(title, dock.x + 28.0 * u, dock.y + 78.0 * u, token(64.0 * u, true), TEXT, false);
    p.text(sub, dock.x + 28.0 * u, dock.y + 108.0 * u, token(18.0 * u, true), SOFT_TEXT, false);
    dock
}

fn top_bar(p: &mut Painter, s: &State, w: f32, u: f32) {
    p.rect(Rect::new(0.0, 0.0, w, 84.0 * u), TOPBAR, 0.0);
    let brand = server_title(s).to_uppercase();
    let brand_tok = token(30.0 * u, true);
    let bw = p.text(&brand, 40.0 * u, 52.0 * u, brand_tok, TEXT, false);
    p.text("Création de personnage", 40.0 * u + bw + 14.0 * u, 50.0 * u, token(18.0 * u, true), SOFT_TEXT, false);
    let tok = token(22.0 * u, true);
    let widths: Vec<f32> = STEP_NAMES.iter().map(|n| p.measure(n, tok, false)).collect();
    let gap = 30.0 * u;
    let mut x = (w - widths.iter().sum::<f32>() - gap * 3.0) * 0.5;
    for (i, name) in STEP_NAMES.iter().enumerate() {
        let color = if i == s.form.step { PINK } else if i < s.form.step { TEXT } else { DIM_TEXT };
        p.text(name, x, 50.0 * u, tok, color, false);
        if i == s.form.step {
            p.rect(Rect::new(x, 81.0 * u, widths[i], 3.0 * u), PINK, 0.0);
        }
        x += widths[i] + gap;
    }
    let count = format!("Étape {} sur {}", s.form.step + 1, STEP_NAMES.len());
    right_text(p, &count, w - 40.0 * u, 50.0 * u, token(18.0 * u, true), SOFT_TEXT);
}

fn go_button(p: &mut Painter, s: &State, w: f32, h: f32, u: f32) {
    let label = if s.form.step == 3 { "Créer le personnage" } else { "Continuer" };
    let tok = token(24.0 * u, true);
    let cap_tok = token(14.0 * u, true);
    let cap_w = p.measure("Entrée", cap_tok, false) + 16.0 * u;
    let bw = p.measure(label, tok, false) + cap_w + 58.0 * u;
    let btn = Rect::new(w - 40.0 * u - bw, h - 92.0 * u, bw, 52.0 * u);
    p.gradient(btn, [PINK_DEEP, PINK, ORANGE], 90.0, 0.0);
    p.text(label, btn.x + 22.0 * u, btn.y + 34.0 * u, tok, INK, false);
    let cap = Rect::new(btn.right() - 22.0 * u - cap_w, btn.y + 14.0 * u, cap_w, 24.0 * u);
    p.rect(cap, INK, 5.0 * u);
    menu::centered(p, "Entrée", cap.x + cap_w * 0.5, cap.y + 17.0 * u, cap_tok, TEXT);
    if let Some(e) = &s.error {
        right_text(p, e, w - 40.0 * u, btn.y - 14.0 * u, token(18.0 * u, true), BAD);
    }
}

fn field_box(p: &mut Painter, rect: Rect, u: f32, selected: bool) {
    p.rect(rect, TEXT.with_alpha(if selected { 36 } else { 20 }), 0.0);
    p.rect(Rect::new(rect.x, rect.bottom() - 2.0 * u, rect.w, 2.0 * u), if selected { PINK } else { TEXT.with_alpha(64) }, 0.0);
}

fn text_field(p: &mut Painter, label: &str, value: &str, hint: &str, rect: Rect, u: f32, selected: bool) {
    spaced(p, label, rect.x, rect.y - 8.0 * u, token(14.0 * u, true), SOFT_TEXT, 1.6 * u);
    field_box(p, rect, u, selected);
    let tok = token(21.0 * u, true);
    let base = rect.y + 30.0 * u;
    let tx = rect.x + 14.0 * u;
    let tw = if value.is_empty() { p.text(hint, tx, base, tok, DIM_TEXT, false) * 0.0 } else { p.text(value, tx, base, tok, TEXT, false) };
    let blink = (started().elapsed().as_secs_f32() * 2.0) as u32 % 2 == 0;
    if selected && blink {
        p.rect(Rect::new(tx + tw + 2.0 * u, rect.y + 10.0 * u, 2.0 * u, 24.0 * u), PINK, 0.0);
    }
}

fn row(p: &mut Painter, rect: Rect, u: f32, selected: bool, label: &str, value: &str, progress: Option<f32>) {
    if selected {
        p.rect(rect, TEXT, 0.0);
    }
    let (ink, accent) = if selected { (INK, PINK_DEEP) } else { (TEXT, PINK) };
    let tok = token(21.0 * u, true);
    let base = rect.y + 31.0 * u;
    p.text(label, rect.x + 14.0 * u, base, tok, ink, false);
    if !value.is_empty() {
        let arrow = token(22.0 * u, true);
        let right = rect.right() - 14.0 * u;
        let aw = p.measure("›", arrow, false);
        p.text("›", right - aw, base, arrow, accent, false);
        right_text(p, value, right - aw - 12.0 * u, base, tok, ink);
        let vw = p.measure(value, tok, false);
        let lw = p.measure("‹", arrow, false);
        p.text("‹", right - aw - 24.0 * u - vw - lw, base, arrow, accent, false);
    }
    if let Some(f) = progress {
        let bar = Rect::new(rect.x + 14.0 * u, rect.bottom() - 12.0 * u, rect.w - 28.0 * u, 4.0 * u);
        p.rect(bar, ink.with_alpha(40), 0.0);
        p.rect(Rect::new(bar.x, bar.y, bar.w * f, bar.h), accent, 0.0);
    }
}

fn swatches(p: &mut Painter, rect: Rect, u: f32, selected: bool, colors: &[u32], on: usize) {
    let d = 26.0 * u;
    let ring = if selected { PINK_DEEP } else { PINK };
    let gap_color = if selected { TEXT } else { Rgba::hex(0x140C18) };
    for (i, c) in colors.iter().enumerate() {
        let x = rect.x + 14.0 * u + i as f32 * (d + 9.0 * u);
        let y = rect.y + 44.0 * u;
        if i == on {
            p.rect(Rect::new(x - 4.0 * u, y - 4.0 * u, d + 8.0 * u, d + 8.0 * u), ring, (d + 8.0 * u) * 0.5);
            p.rect(Rect::new(x - 2.0 * u, y - 2.0 * u, d + 4.0 * u, d + 4.0 * u), gap_color, (d + 4.0 * u) * 0.5);
        }
        p.rect(Rect::new(x, y, d, d), Rgba::hex(*c), d * 0.5);
    }
}

fn dock_hints(p: &mut Painter, dock: Rect, vh: f32, u: f32, keys: &[(&str, &str)]) {
    p.rect(Rect::new(dock.x + 28.0 * u, dock.bottom() - 58.0 * u, dock.w - 56.0 * u, 1.0 * u), TEXT.with_alpha(26), 0.0);
    menu::hints(p, keys, dock.x + 28.0 * u, dock.bottom() - 30.0 * u, vh, false);
}

pub(super) fn draw(p: &mut Painter, s: &State, w: f32, h: f32, vh: f32) {
    let u = vh / 9.0;
    screens::backdrop(p, w, h);
    p.rect(Rect::new(0.0, 0.0, w * 0.6, h), Rgba::hex(0x000000).with_alpha(70), 0.0);
    top_bar(p, s, w, u);
    match s.form.step {
        0 => identity(p, s, h, vh, u),
        3 => recap(p, s, h, vh, u),
        step => look(p, s, step, h, vh, u),
    }
    go_button(p, s, w, h, u);
}

fn identity(p: &mut Painter, s: &State, h: f32, vh: f32, u: f32) {
    let f = &s.form;
    let dock = dock_frame(p, u, h, "Identité", "Ton nom apparaît sur ta carte d'identité.");
    let x = dock.x + 28.0 * u;
    let fw = dock.w - 56.0 * u;
    let mut y = dock.y + 168.0 * u;
    text_field(p, "PRÉNOM", &f.first, "John", Rect::new(x, y, fw, 44.0 * u), u, f.field == 0);
    y += 78.0 * u;
    text_field(p, "NOM", &f.last, "Doe", Rect::new(x, y, fw, 44.0 * u), u, f.field == 1);
    y += 78.0 * u;
    text_field(p, "DATE DE NAISSANCE", &birth_display(&f.birth), "JJ / MM / AAAA", Rect::new(x, y, fw, 44.0 * u), u, f.field == 2);
    y += 52.0 * u;
    row(p, Rect::new(dock.x + 14.0 * u, y, dock.w - 28.0 * u, 52.0 * u), u, f.field == 3, "Sexe", if f.female { "Femme" } else { "Homme" }, None);
    dock_hints(p, dock, vh, u, &[("↑ ↓", "Choisir"), ("Tab", "Suivant"), ("Échap", "Retour")]);
}

fn look(p: &mut Painter, s: &State, step: usize, h: f32, vh: f32, u: f32) {
    let f = &s.form;
    let (title, sub) = if step == 1 { ("Visage", "Forme, teint, yeux et pilosité.") } else { ("Tenue", "Haut, pantalon et chaussures.") };
    let dock = dock_frame(p, u, h, title, sub);
    let mut y = dock.y + 142.0 * u;
    let mut group = "";
    for (i, c) in controls(step).iter().enumerate() {
        if c.group != group {
            group = c.group;
            spaced(p, group, dock.x + 28.0 * u, y + 24.0 * u, token(15.0 * u, true), SOFT_TEXT, 2.0 * u);
            y += 34.0 * u;
        }
        let v = f.look[base(step) + i];
        let selected = f.field == i;
        let rect = Rect::new(dock.x + 14.0 * u, y, dock.w - 28.0 * u, if matches!(c.kind, Kind::Colors(_)) { 84.0 * u } else { 52.0 * u });
        let progress = (v + 1) as f32 / c.len() as f32;
        match &c.kind {
            Kind::Num(n) => row(p, rect, u, selected, c.label, &format!("{} / {n}", v + 1), Some(progress)),
            Kind::Names(names) => row(p, rect, u, selected, c.label, names[v], Some(progress)),
            Kind::Colors(colors) => {
                row(p, rect, u, selected, c.label, "", None);
                swatches(p, rect, u, selected, colors, v);
            }
        }
        y += rect.h + 2.0 * u;
    }
    dock_hints(p, dock, vh, u, &[("↑ ↓", "Choisir"), ("← →", "Modifier"), ("Retour", "Retour")]);
}

fn recap(p: &mut Painter, s: &State, h: f32, vh: f32, u: f32) {
    let f = &s.form;
    let x = 40.0 * u;
    spaced(p, "PRÊT À ENTRER EN VILLE", x, 150.0 * u, token(16.0 * u, true), PINK, 2.0 * u);
    let (first, last, birth) = menu::checked(f).unwrap_or_default();
    let big = token(104.0 * u, true);
    p.text(&first.to_uppercase(), x, 262.0 * u, big, TEXT, false);
    p.text(&last.to_uppercase(), x, 360.0 * u, big, TEXT, false);
    let date: Vec<&str> = birth.split('-').collect();
    let born = if let [y, m, d] = date[..] { format!("{d}/{m}/{y}") } else { String::new() };
    let l = &f.look;
    let rows = [
        ("Nom", format!("{first} {last}")),
        (if f.female { "Née le" } else { "Né le" }, born),
        ("Visage", format!("n° {}, teint {}", l[0] + 1, l[1] + 1)),
        ("Cheveux", format!("coupe {}, couleur {}", l[5] + 1, l[6] + 1)),
        ("Tenue", format!("haut {}, pantalon {}", l[7] + 1, l[11] + 1)),
        ("Chaussures", format!("modèle {}", l[13] + 1)),
    ];
    let width = 420.0 * u;
    let tok = token(19.0 * u, true);
    for (i, (label, value)) in rows.iter().enumerate() {
        let y = 420.0 * u + i as f32 * 38.0 * u;
        p.rect(Rect::new(x, y + 10.0 * u, width, 1.0 * u), TEXT.with_alpha(26), 0.0);
        p.text(label, x, y, tok, SOFT_TEXT, false);
        right_text(p, value, x + width, y, tok, TEXT);
    }
    let note = token(15.0 * u, true);
    p.text("L'identité et le visage ne pourront plus être modifiés.", x, 420.0 * u + 6.0 * 38.0 * u + 14.0 * u, note, SOFT_TEXT, false);
    p.text("Les vêtements se changent en boutique.", x, 420.0 * u + 6.0 * 38.0 * u + 34.0 * u, note, SOFT_TEXT, false);
    menu::hints(p, &[("Entrée", "Créer"), ("Retour", "Modifier")], x, h - 66.0 * u, vh, false);
}
