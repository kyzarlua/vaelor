use super::*;

const PINK: Rgba = Rgba::hex(0xFF5FA2);
const SHOW_M: f32 = 30.0;
const VK_E: usize = 0x45;

struct Point {
    id: String,
    label: String,
    pos: [f32; 3],
    radius: f32,
}

static POINTS: Mutex<Vec<Point>> = Mutex::new(Vec::new());

fn points() -> MutexGuard<'static, Vec<Point>> {
    POINTS.lock().unwrap_or_else(|e| e.into_inner())
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    let d = sub(a, b);
    dot(d, d).sqrt()
}

pub(crate) fn event_in(name: &str, payload: &str) {
    if name != "points:liste" {
        return;
    }
    let a = jobs::args(payload);
    let num = |l: &[String], i: usize| l.get(i).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
    *points() = jobs::lines(a.first())
        .into_iter()
        .filter(|l| l.len() >= 6)
        .map(|l| Point { id: l[0].clone(), label: l[1].clone(), pos: [num(&l, 2), num(&l, 3), num(&l, 4)], radius: num(&l, 5) })
        .collect();
}

pub(crate) fn press() -> bool {
    let mut s = lock();
    let Some(view) = s.view else {
        return false;
    };
    if s.screen != Screen::Playing {
        return false;
    }
    let near = points().iter().find(|p| distance(view.pos, p.pos) <= p.radius).map(|p| p.id.clone());
    match near {
        Some(id) => {
            s.outbox.push(format!("EVENT points:utiliser\t[\"{}\"]", id.replace('\\', "\\\\").replace('"', "\\\"")));
            true
        }
        None => false,
    }
}

pub(crate) fn is_key(vk: usize) -> bool {
    vk == VK_E
}

pub(crate) fn paint(p: &mut Painter, view: &View, w: f32, h: f32, vh: f32) {
    let label_tok = token(1.25 * vh, true);
    let key_tok = token(1.15 * vh, true);
    for point in points().iter() {
        let d = distance(view.pos, point.pos);
        if d > SHOW_M {
            continue;
        }
        let Some((x, y, _)) = project(view, point.pos, w, h) else {
            continue;
        };
        p.set_opacity(1.0 - ((d - SHOW_M * 0.6) / (SHOW_M * 0.4)).clamp(0.0, 1.0));
        let size = (2.6 * vh / (1.0 + d * 0.08)).max(0.7 * vh);
        let ring = Rect::new(x - size * 0.5, y - size * 0.5, size, size);
        p.rect(ring, PINK.with_alpha(60), size * 0.5);
        p.border(ring, PINK, 0.12 * vh, size * 0.5, None);
        if d <= point.radius {
            let (pad, gap) = (1.0 * vh, 0.8 * vh);
            let key_w = 2.4 * vh;
            let label_w = p.measure(&point.label, label_tok, false);
            let bw = pad * 2.0 + key_w + gap + label_w;
            let bh = 3.2 * vh;
            let r = Rect::new(x - bw * 0.5, y - size * 0.5 - bh - 0.8 * vh, bw, bh);
            framed(p, r, 0.82 * vh, 0.09 * vh, GLASS);
            let mid = r.y + bh * 0.5;
            let key = Rect::new(r.x + pad, mid - key_w * 0.5, key_w, key_w);
            p.rect(key, PINK, 0.5 * vh);
            let kw = p.measure("E", key_tok, true);
            p.text("E", key.x + (key_w - kw) * 0.5, mid + key_tok.size * 0.36, key_tok, WHITE, true);
            p.text(&point.label, key.right() + gap, mid + label_tok.size * 0.36, label_tok, WHITE, false);
        }
    }
    p.set_opacity(1.0);
}
