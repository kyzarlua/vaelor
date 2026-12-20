use super::*;

const NIGHT: [Rgba; 3] = [Rgba::hex(0x1B3442), Rgba::hex(0x0D1A22), Rgba::hex(0x060C10)];
const SPARK: Rgba = Rgba::hex(0xA0D7FF);
const TOAST_BG: Rgba = Rgba::hex(0x08080C).with_alpha(158);
const TOAST_MAX: usize = 4;
const TIPS: [&str; 5] = [
    "Reste dans ton personnage à tout moment.",
    "Appuie sur T pour ouvrir le chat, /me et /do pour décrire tes actions.",
    "Maintiens la touche micro pour parler aux joueurs proches.",
    "F2 rouvre le choix du personnage.",
    "Un problème ? Ouvre un ticket sur le Discord.",
];

pub(super) struct Toast {
    title: String,
    kind: &'static str,
    msg: String,
    color: Rgba,
    at: Instant,
    life: f32,
    count: u32,
}

impl Toast {
    fn age(&self) -> f32 {
        self.at.elapsed().as_secs_f32()
    }
}

pub(super) fn toast(s: &mut State, title: &str, kind: &'static str, msg: &str, color: Rgba, life: f32) {
    super::console::note(kind, &format!("{title}  {msg}"), color == DANGER);
    s.toasts.retain(|t| t.age() < t.life);
    if let Some(t) = s.toasts.iter_mut().find(|t| t.title == title && t.kind == kind && t.msg == msg) {
        t.count += 1;
        t.at = Instant::now();
        return;
    }
    if s.toasts.len() >= TOAST_MAX {
        s.toasts.pop_front();
    }
    s.toasts.push_back(Toast { title: title.to_string(), kind, msg: msg.to_string(), color, at: Instant::now(), life, count: 1 });
}

pub(super) fn accent_fill(p: &mut Painter, r: Rect, radius: f32) {
    p.gradient(r, [ACCENT_DEEP, ACCENT, ACCENT_LIGHT], 120.0, radius);
}

pub(super) fn backdrop(p: &mut Painter, w: f32, h: f32) {
    p.gradient(Rect::new(0.0, 0.0, w, h), NIGHT, 160.0, 0.0);
}

fn glow(p: &mut Painter, cx: f32, cy: f32, d: f32, color: Rgba, alpha: u8) {
    for i in 0..20 {
        let k = d * (1.0 - i as f32 * 0.045);
        p.rect(Rect::new(cx - k * 0.5, cy - k * 0.5, k, k), color.with_alpha(alpha.div_ceil(2)), k * 0.5);
    }
}

fn spark(i: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

fn wrap(p: &mut Painter, text: &str, tok: TypeToken, max_w: f32, max_lines: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    for word in text.split_whitespace() {
        let next = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
        if p.measure(&next, tok, false) <= max_w || cur.is_empty() {
            cur = next;
        } else {
            lines.push(std::mem::replace(&mut cur, word.to_string()));
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    if lines.len() > max_lines {
        lines.truncate(max_lines);
        let last = lines.pop().unwrap_or_default();
        lines.push(fit(p, &format!("{last}…"), tok, max_w));
    }
    lines.into_iter().map(|l| fit(p, &l, tok, max_w)).collect()
}

pub(super) fn connecting(p: &mut Painter, s: &State, w: f32, h: f32, vh: f32) {
    let t = started().elapsed().as_secs_f32();
    let intro = (t / 1.6).clamp(0.0, 1.0);
    backdrop(p, w, h);
    let (cx, cy) = (w * 0.5, h * 0.44);
    let drift = (t * 0.05).sin() * 6.0 * vh;
    glow(p, w * 0.18 + drift, h * 0.2, 70.0 * vh, ACCENT, 4);
    glow(p, w * 0.84 - drift, h * 0.82, 70.0 * vh, ACCENT, 4);
    glow(p, cx, cy, 50.0 * vh, Rgba::hex(0x785AFF), 3);
    for i in 0..70u32 {
        let speed = 1.2 + spark(i * 3) * 4.0;
        let x = spark(i) * w + (t * 0.6 + i as f32).sin() * 1.2 * vh;
        let y = h + 2.0 * vh - (spark(i * 7) * (h + 4.0 * vh) + t * speed * vh) % (h + 4.0 * vh);
        let d = (0.15 + spark(i * 11) * 0.35) * vh;
        let a = (0.35 + 0.65 * (t * (0.8 + spark(i * 5)) + i as f32).sin().abs()) * intro;
        p.rect(Rect::new(x - d * 2.5, y - d * 2.5, d * 5.0, d * 5.0), SPARK.alpha(a * 0.12), d * 2.5);
        p.rect(Rect::new(x - d * 0.5, y - d * 0.5, d, d), SPARK.alpha(a * 0.9), d * 0.5);
    }
    if t > 1.2 {
        for k in 0..3 {
            let phase = ((t - 1.2 + k as f32 * 2.0) % 6.0) / 6.0;
            let d = 36.0 * vh * (0.9 + 0.7 * phase);
            let a = (1.0 - phase) * 0.55 * ((t - 1.2) / 1.0).clamp(0.0, 1.0);
            p.border(Rect::new(cx - d * 0.5, cy - d * 0.5, d, d), ACCENT.alpha(a), 0.2 * vh, d * 0.5, Some((ACCENT.alpha(a * 0.6), 1.2 * vh)));
        }
    }
    glow(p, cx, cy, 34.0 * vh * (0.6 + 0.4 * intro), ACCENT, 7);

    let breathe = 0.92 + 0.08 * (t * 0.9).sin().abs();
    let float = (t * 0.8).sin() * 0.6 * vh;
    let title = server_title(s).to_uppercase();
    let title_tok = token(7.5 * vh * (0.7 + 0.3 * intro), true);
    let gap = 0.6 * vh;
    let tw = title.chars().count() as f32 * gap + p.measure(&title, title_tok, false);
    let base = cy + title_tok.size * 0.36 + float;
    p.set_opacity(intro * breathe);
    for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (-0.7, -0.7), (0.7, 0.7), (0.7, -0.7), (-0.7, 0.7)] {
        let o = 0.35 * vh;
        spaced(p, &title, cx - tw * 0.5 + dx * o, base + dy * o, title_tok, ACCENT.with_alpha(60), gap);
    }
    spaced(p, &title, cx - tw * 0.5, base, title_tok, WHITE, gap);
    let sub_tok = token(1.3 * vh, true);
    let sub = "SERVEUR ROLEPLAY";
    let sw = sub.chars().count() as f32 * 0.35 * vh + p.measure(sub, sub_tok, false);
    spaced(p, sub, cx - sw * 0.5, base + 4.0 * vh, sub_tok, ACCENT_LIGHT, 0.35 * vh);
    p.set_opacity(1.0);

    for i in 0..10 {
        let k = i as f32 / 9.0;
        p.rect(Rect::new(0.0, k * 14.0 * vh, w, 1.5 * vh), Rgba::hex(0x000000).alpha(0.35 * (1.0 - k) / 4.0), 0.0);
        p.rect(Rect::new(0.0, h - k * 24.0 * vh - 2.5 * vh, w, 2.5 * vh), Rgba::hex(0x000000).alpha(0.6 * (1.0 - k) / 4.0), 0.0);
    }

    let fade_in = ((t - 1.2) / 0.8).clamp(0.0, 1.0);
    p.set_opacity(fade_in);
    let loading = s.screen == Screen::Playing;
    let target = if s.full || s.denied.is_some() { 0.35 } else if loading { 0.95 } else { 0.92 * (1.0 - (-t / 7.0).exp()) };
    let step = if loading {
        "Chargement de la ville".to_string()
    } else if let Some(reason) = &s.denied {
        format!("Connexion refusée : {reason}")
    } else if let Some(line) = s.queue.as_ref().filter(|_| s.full) {
        line.clone()
    } else if s.full {
        "Serveur complet : en attente d'une place".to_string()
    } else if t < 2.0 {
        "Initialisation".to_string()
    } else if t > 12.0 {
        "Le serveur ne répond pas, nouvelle tentative…".to_string()
    } else {
        "Connexion au serveur".to_string()
    };
    let (px, pb) = (5.4 * vh, 3.1 * vh);
    let bar = Rect::new(px, h - pb - 0.37 * vh, w - 2.0 * px, 0.37 * vh);
    let head = bar.y - 1.2 * vh;
    let name_tok = token(1.4 * vh, true);
    let mut nx = px;
    for (n, word) in title.split(' ').enumerate() {
        let color = if n == 0 { WHITE } else { ACCENT_LIGHT };
        nx += spaced(p, word, nx, head, name_tok, color, 0.3 * vh) + 0.8 * vh;
    }
    let pct = format!("{} %", (target * 100.0) as u32);
    let pct_tok = token(1.4 * vh, true);
    let pct_w = p.measure(&pct, pct_tok, true);
    p.text(&pct, bar.right() - pct_w, head, pct_tok, WHITE, true);
    let step_tok = token(1.1 * vh, false);
    let dot = 0.55 * vh;
    let sx = nx + 1.6 * vh;
    let blink = 0.4 + 0.6 * (t * std::f32::consts::PI / 1.2).sin().abs();
    p.rect(Rect::new(sx, head - step_tok.size * 0.36 - dot * 0.5, dot, dot), ACCENT_LIGHT.alpha(blink), dot * 0.5);
    let room = bar.right() - pct_w - 2.0 * vh - (sx + dot + 0.8 * vh);
    let step = fit(p, &step, step_tok, room);
    let step_color = if s.denied.is_some() { DANGER_LIGHT } else { WHITE.with_alpha(140) };
    p.text(&step, sx + dot + 0.8 * vh, head, step_tok, step_color, false);
    p.rect(bar, WHITE.with_alpha(31), bar.h * 0.5);
    let fw = (bar.w * target).max(bar.h);
    p.rect(Rect::new(bar.x, bar.y - 0.5 * vh, fw, bar.h + 1.0 * vh), ACCENT.with_alpha(30), bar.h + 0.5 * vh);
    p.gradient(Rect::new(bar.x, bar.y, fw, bar.h), [ACCENT.with_alpha(90), ACCENT, ACCENT_LIGHT], 90.0, bar.h * 0.5);
    let shine = (t % 1.8) / 1.8;
    p.push_clip(Rect::new(bar.x, bar.y, fw, bar.h));
    p.gradient(Rect::new(bar.x - 8.0 * vh + (fw + 8.0 * vh) * shine, bar.y, 8.0 * vh, bar.h), [WHITE.with_alpha(0), WHITE.with_alpha(150), WHITE.with_alpha(0)], 90.0, 0.0);
    p.pop_clip();
    let hd = 0.9 * vh;
    p.rect(Rect::new(bar.x + fw - hd, bar.y + bar.h * 0.5 - hd, hd * 2.0, hd * 2.0), ACCENT.with_alpha(70), hd);
    p.rect(Rect::new(bar.x + fw - hd * 0.5, bar.y + bar.h * 0.5 - hd * 0.5, hd, hd), WHITE, hd * 0.5);

    let tip_n = ((t / 9.0) as usize + config().map_or(0, |c| c.id.len())) % TIPS.len();
    let tip_t = t % 9.0;
    let tip_a = (tip_t / 0.6).min((9.0 - tip_t) / 0.6).clamp(0.0, 1.0);
    let tip_tok = token(1.3 * vh, false);
    let lines = wrap(p, TIPS[tip_n], tip_tok, 30.0 * vh, 2);
    let tip_h = 3.4 * vh + lines.len() as f32 * 1.9 * vh;
    let tip_w = lines.iter().map(|l| p.measure(l, tip_tok, false)).fold(8.0 * vh, f32::max) + 3.2 * vh;
    let slide = (1.0 - tip_a) * 1.5 * vh;
    let tip = Rect::new(w - px - tip_w, h - 8.9 * vh - tip_h + slide, tip_w, tip_h);
    p.set_opacity(fade_in * tip_a);
    p.gradient(tip, [Rgba::hex(0x0A161E).with_alpha(0), Rgba::hex(0x0A161E).with_alpha(70), Rgba::hex(0x0A161E).with_alpha(140)], 90.0, 0.0);
    p.rect(Rect::new(tip.right() - 0.2 * vh, tip.y, 0.2 * vh, tip.h), ACCENT_LIGHT, 0.0);
    let label_tok = token(0.95 * vh, true);
    let lw = 6.0 * 0.2 * vh + p.measure("ASTUCE", label_tok, false);
    spaced(p, "ASTUCE", tip.right() - 1.6 * vh - lw, tip.y + 2.2 * vh, label_tok, ACCENT_LIGHT, 0.2 * vh);
    for (n, line) in lines.iter().enumerate() {
        let lw = p.measure(line, tip_tok, false);
        p.text(line, tip.right() - 1.6 * vh - lw, tip.y + 4.2 * vh + n as f32 * 1.9 * vh, tip_tok, WHITE.with_alpha(204), false);
    }
    p.set_opacity(if loading { 0.0 } else { fade_in });
    let hint = "ÉCHAP  MASQUER";
    let hint_tok = token(1.0 * vh, true);
    let hw = hint.chars().count() as f32 * 0.2 * vh + p.measure(hint, hint_tok, false);
    let pill_r = Rect::new(cx - hw * 0.5 - 1.8 * vh, 2.6 * vh, hw + 3.6 * vh, 3.0 * vh);
    p.rect(pill_r, Rgba::hex(0x0A161E).with_alpha(140), 0.0);
    p.rect(Rect::new(pill_r.x, pill_r.bottom() - 0.2 * vh, pill_r.w, 0.2 * vh), ACCENT_LIGHT, 0.0);
    spaced(p, hint, cx - hw * 0.5, pill_r.y + 1.9 * vh, hint_tok, WHITE.with_alpha(200), 0.2 * vh);

    p.set_opacity((1.0 - t / 1.2).clamp(0.0, 1.0));
    p.rect(Rect::new(0.0, 0.0, w, h), Rgba::hex(0x000000), 0.0);
    p.set_opacity(1.0);
}

fn ring(p: &mut Painter, cx: f32, cy: f32, d: f32, vh: f32, color: Rgba) {
    let r = Rect::new(cx - d * 0.5, cy - d * 0.5, d, d);
    p.rect(r, Rgba::hex(0x000000).with_alpha(60), d * 0.5);
    p.border(r, color, 0.3 * vh, d * 0.5, None);
}

fn mic(p: &mut Painter, cx: f32, cy: f32, vh: f32, color: Rgba) {
    let (mw, mh) = (0.6 * vh, 1.0 * vh);
    p.rect(Rect::new(cx - mw * 0.5, cy - mh * 0.65, mw, mh), color, mw * 0.5);
    p.border(Rect::new(cx - mw, cy - mh * 0.35, mw * 2.0, mh * 0.75), color, 0.12 * vh, mw, None);
    p.rect(Rect::new(cx - 0.06 * vh, cy + mh * 0.38, 0.12 * vh, 0.3 * vh), color, 0.0);
}

pub(super) fn hud(p: &mut Painter, s: &State, w: f32, h: f32, vh: f32) {
    let edge = 2.2 * vh;
    let gauge = 3.4 * vh;
    let (pad_x, pad_y, gap) = (1.1 * vh, 0.8 * vh, 1.0 * vh);
    let name_tok = token(1.25 * vh, true);
    let job_tok = token(0.9 * vh, true);
    let me = s.chars[s.chosen].as_ref();
    let name = me.map_or_else(|| config().map_or(String::new(), |c| c.name.clone()), |c| format!("{} {}", c.first, c.last));
    let job = s.job.clone().or_else(|| me.map(|c| c.job.clone())).filter(|j| !j.is_empty()).unwrap_or_else(|| "Citoyen".to_string()).to_uppercase();
    let info_w = p.measure(&name, name_tok, false).max(job.chars().count() as f32 * 0.08 * vh + p.measure(&job, job_tok, false));
    let cap_w = pad_x * 2.0 + gauge * 3.0 + gap * 4.0 + 0.1 * vh + info_w;
    let cap_h = gauge + pad_y * 2.0 + 1.2 * vh;
    let cap = Rect::new(w - edge - cap_w, h - edge - cap_h, cap_w, cap_h);
    bordered(p, cap, 1.2 * vh, 0.1 * vh, WHITE.with_alpha(41), Rgba::hex(0x08080C).with_alpha(140));
    let gy = cap.y + pad_y + gauge * 0.5;
    let label_tok = token(0.75 * vh, true);
    let value_tok = token(1.15 * vh, true);
    let mut gx = cap.x + pad_x + gauge * 0.5;
    let players = format!("{}", s.remotes.len() + 1);
    let id = s.me.map_or("–".to_string(), |v| v.to_string());
    for (label, value, color) in [("ID", id.as_str(), ACCENT), ("EN VILLE", players.as_str(), VERT)] {
        ring(p, gx, gy, gauge, vh, color);
        p.text_center(value, gx, gy + value_tok.size * 0.36, value_tok, WHITE);
        p.text_center(label, gx, cap.bottom() - pad_y + 0.1 * vh, label_tok, WHITE.with_alpha(128));
        gx += gauge + gap;
    }
    let talking = voice::talking();
    ring(p, gx, gy, gauge, vh, if talking { ACCENT_LIGHT } else { WHITE.with_alpha(31) });
    mic(p, gx, gy, vh, if talking { ACCENT_LIGHT } else { WHITE });
    for k in 0..3 {
        let d = 0.42 * vh;
        let dx = gx + (k as f32 - 1.0) * 0.7 * vh;
        p.rect(Rect::new(dx - d * 0.5, cap.bottom() - pad_y - 0.5 * vh, d, d), WHITE.with_alpha(if k < 2 { 180 } else { 40 }), d * 0.5);
    }
    gx += gauge * 0.5 + gap;
    p.rect(Rect::new(gx, cap.y + pad_y + 0.3 * vh, 0.1 * vh, cap_h - pad_y * 2.0 - 0.6 * vh), WHITE.with_alpha(51), 0.0);
    let ix = gx + 0.1 * vh + gap;
    p.text(&name, ix, cap.y + cap_h * 0.5 - 0.1 * vh, name_tok, WHITE, false);
    spaced(p, &job, ix, cap.y + cap_h * 0.5 + 1.5 * vh, job_tok, ACCENT_LIGHT, 0.08 * vh);

    if let Some((cash, bank)) = s.money {
        let amount_tok = token(1.9 * vh, true);
        let tag_tok = token(0.8 * vh, true);
        let mut y = edge + amount_tok.size;
        for (tag, value, color) in [("LIQUIDE", cash, VERT), ("BANQUE", bank, ACCENT_LIGHT)] {
            let digits = value.unsigned_abs().to_string();
            let mut grouped = String::new();
            for (i, c) in digits.chars().enumerate() {
                if i > 0 && (digits.len() - i) % 3 == 0 {
                    grouped.push(' ');
                }
                grouped.push(c);
            }
            let text = format!("{}{grouped} $", if value < 0 { "-" } else { "" });
            let tw = p.measure(&text, amount_tok, true);
            let x = w - edge - tw;
            p.text(&text, x + 0.1 * vh, y + 0.1 * vh, amount_tok, SHADOW, true);
            p.text(&text, x, y, amount_tok, color, true);
            let lw = p.measure(tag, tag_tok, false) + tag.chars().count() as f32 * 0.08 * vh;
            spaced(p, tag, x - 1.0 * vh - lw, y - 0.2 * vh, tag_tok, WHITE.with_alpha(150), 0.08 * vh);
            y += amount_tok.size * 1.3;
        }
    }

    if let Some((weekday, hour, minute)) = clock::now() {
        let days = ["DIM.", "LUN.", "MAR.", "MER.", "JEU.", "VEN.", "SAM."];
        let time = format!("{hour:02}:{minute:02}");
        let time_tok = token(2.7 * vh, true);
        let tw = p.measure(&time, time_tok, true);
        let base = cap.y - 1.0 * vh;
        let night = !(6..21).contains(&hour);
        let sky = 2.2 * vh;
        let sky_x = cap.right() - sky;
        let sky_color = if night { Rgba::hex(0xDFE6FF) } else { Rgba::hex(0xFFC21A) };
        p.rect(Rect::new(sky_x, base - time_tok.size * 0.7, sky, sky), sky_color, sky * 0.5);
        if night {
            p.rect(Rect::new(sky_x + sky * 0.35, base - time_tok.size * 0.78, sky, sky), Rgba::hex(0x08080C).with_alpha(235), sky * 0.5);
        }
        let tx = sky_x - 1.2 * vh - tw;
        p.text(&time, tx + 0.1 * vh, base + 0.1 * vh, time_tok, SHADOW, true);
        p.text(&time, tx, base, time_tok, WHITE, true);
        let day_tok = token(1.05 * vh, true);
        p.text(days[weekday.rem_euclid(7) as usize], tx, base - time_tok.size * 0.95, day_tok, WHITE.with_alpha(180), false);
    }
}

pub(super) fn toasts(p: &mut Painter, s: &State, vh: f32, h: f32) {
    let (left, width) = (2.2 * vh, 28.0 * vh);
    let mut bottom = h - 21.3 * vh;
    let title_tok = token(1.25 * vh, true);
    let kind_tok = token(0.85 * vh, true);
    let msg_tok = token(1.1 * vh, false);
    let badge_tok = token(0.9 * vh, true);
    let icon = 3.4 * vh;
    let (pt, pr, pb, pl, gap) = (1.0 * vh, 1.1 * vh, 1.15 * vh, 1.3 * vh, 1.0 * vh);
    let body_x = pl + icon + gap;
    let body_w = width - body_x - pr;
    for t in s.toasts.iter().rev() {
        let age = t.age();
        if age >= t.life {
            continue;
        }
        let enter = (age / 0.25).clamp(0.0, 1.0);
        let exit = ((t.life - age) / 0.2).clamp(0.0, 1.0);
        let shown = enter.min(exit);
        let lines = wrap(p, &t.msg, msg_tok, body_w, 3);
        let msg_h = lines.len() as f32 * 1.6 * vh;
        let ch = (pt + 1.6 * vh + 1.3 * vh + if lines.is_empty() { 0.0 } else { 0.3 * vh + msg_h } + pb).max(icon + pt + pb);
        let x = left - (1.0 - shown) * 2.0 * vh;
        let card = Rect::new(x, bottom - ch, width, ch);
        p.set_opacity(shown);
        bordered(p, card, 0.7 * vh, 0.1 * vh, WHITE.with_alpha(31), TOAST_BG);
        p.rect(Rect::new(card.x, card.y + 1.0 * vh, 0.25 * vh, ch - 2.0 * vh), t.color, 0.12 * vh);
        let ic = Rect::new(card.x + pl, card.y + pt, icon, icon);
        p.rect(ic, t.color.with_alpha(38), 0.5 * vh);
        let glyph_tok = token(1.5 * vh, true);
        let glyph: String = t.kind.chars().take(1).collect();
        p.text_center(&glyph, ic.x + icon * 0.5, ic.y + icon * 0.5 + glyph_tok.size * 0.36, glyph_tok, t.color);
        let bx = card.x + body_x;
        let mut right = card.right() - pr;
        if t.count > 1 {
            let badge = format!("x{}", t.count);
            let bw = p.measure(&badge, badge_tok, false) + 0.9 * vh;
            let br = Rect::new(right - bw, card.y + pt, bw, 1.7 * vh);
            p.rect(br, t.color.with_alpha(46), 0.4 * vh);
            p.text_center(&badge, br.x + bw * 0.5, br.y + 1.2 * vh, badge_tok, t.color);
            right = br.x - 0.6 * vh;
        }
        let title = fit(p, &t.title, title_tok, right - bx);
        p.text(&title, bx, card.y + pt + 1.25 * vh, title_tok, WHITE, false);
        spaced(p, t.kind, bx, card.y + pt + 2.6 * vh, kind_tok, t.color, 0.08 * vh);
        for (n, line) in lines.iter().enumerate() {
            p.text(line, bx, card.y + pt + 4.3 * vh + n as f32 * 1.6 * vh, msg_tok, WHITE.with_alpha(191), false);
        }
        let left_frac = 1.0 - age / t.life;
        p.rect(Rect::new(card.x + 0.7 * vh, card.bottom() - 0.2 * vh, (width - 1.4 * vh) * left_frac, 0.2 * vh), t.color.with_alpha(179), 0.0);
        bottom -= ch + 0.6 * vh;
    }
    p.set_opacity(1.0);
}
