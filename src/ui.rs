// src/ui.rs
use macroquad::prelude::*;

use crate::content::{self, DiffDef, SpeciesDef};
use crate::render::Renderer;
use crate::util::hex;

pub type Rect = (f32, f32, f32, f32);

pub struct MenuLayout {
    pub species: Vec<Rect>,
    pub diff: Vec<Rect>,
    pub start: Rect,
    pub records: Vec<Rect>,
}

pub struct PauseLayout {
    pub panel: Rect,
    pub resume: Rect,
    pub quit: Rect,
    pub shake: Rect,
    pub quality: Rect,
}

pub fn contains(r: Rect, p: Vec2) -> bool {
    p.x >= r.0 && p.x <= r.0 + r.2 && p.y >= r.1 && p.y <= r.1 + r.3
}

// src/ui.rs — append these items (existing items stay unchanged)

pub fn slider_row(rc: Rect, label: &str, value: f32, accent: u32, mouse: Vec2) -> Rect {
    draw_rectangle(rc.0, rc.1, rc.2, rc.3, hex(0x061a26, 0.78));
    draw_rectangle_lines(rc.0, rc.1, rc.2, rc.3, 1.0, hex(content::CYAN, 0.14));
    draw_text(label, rc.0 + 12.0, rc.1 + rc.3 * 0.5 + 5.0, 13, hex(content::PEARL, 0.92));
    let tw = 138.0f32.min(rc.2 * 0.42);
    let tx = rc.0 + rc.2 - tw - 52.0;
    let ty = rc.1 + rc.3 * 0.5;
    let track = (tx, rc.1 + 4.0, tw, rc.3 - 8.0);
    let hover = contains(track, mouse);
    let v = value.clamp(0.0, 1.0);
    draw_rectangle(tx, ty - 3.0, tw, 6.0, hex(0x0a2130, 0.95));
    draw_rectangle(tx, ty - 3.0, tw * v, 6.0, hex(accent, 0.9));
    draw_rectangle_lines(tx, ty - 3.0, tw, 6.0, 1.0, hex(accent, 0.35));
    let kx = tx + tw * v;
    draw_circle(kx, ty, if hover { 9.0 } else { 7.5 }, hex(0xffffff, 0.92));
    draw_circle(kx, ty, if hover { 6.0 } else { 5.0 }, hex(accent, 0.95));
    text_right(&format!("{:.0}", v * 100.0), rc.0 + rc.2 - 12.0, ty + 5.0, 12, hex(content::SLATE, 0.95));
    track
}

pub fn toggle(rc: Rect, label: &str, on: bool, accent: u32, hover: bool) {
    draw_rectangle(rc.0, rc.1, rc.2, rc.3, hex(0x061a26, 0.78));
    draw_rectangle_lines(rc.0, rc.1, rc.2, rc.3, 1.0, hex(if on { accent } else { content::DIM }, if hover { 0.7 } else { 0.25 }));
    draw_text(label, rc.0 + 12.0, rc.1 + rc.3 * 0.5 + 5.0, 12, hex(if on { content::PEARL } else { content::DIM }, 0.95));
    let w = 40.0;
    let x = rc.0 + rc.2 - w - 12.0;
    let y = rc.1 + rc.3 * 0.5 - 9.0;
    draw_rectangle(x, y, w, 18.0, hex(if on { accent } else { 0x2a4356 }, 0.35));
    draw_rectangle_lines(x, y, w, 18.0, 1.0, hex(if on { accent } else { content::DIM }, 0.6));
    draw_circle(if on { x + w - 9.0 } else { x + 9.0 }, y + 9.0, 7.0, hex(if on { accent } else { content::DIM }, 0.95));
}

/// glyph: 0 speaker, 1 muted speaker, 2 question mark
pub fn icon_button(rc: Rect, glyph: u8, accent: u32, hover: bool) {
    draw_rectangle(rc.0, rc.1, rc.2, rc.3, hex(0x08202e, if hover { 0.96 } else { 0.82 }));
    draw_rectangle_lines(rc.0, rc.1, rc.2, rc.3, if hover { 2.0 } else { 1.0 }, hex(accent, if hover { 0.9 } else { 0.35 }));
    let cx = rc.0 + rc.2 * 0.5;
    let cy = rc.1 + rc.3 * 0.5;
    let c = hex(if hover { accent } else { content::SLATE }, 0.95);
    if glyph == 2 {
        text_center("?", cx, cy + 7.0, 19, c);
        return;
    }
    draw_rectangle(cx - 11.0, cy - 4.0, 5.0, 8.0, c);
    draw_triangle(vec2(cx - 6.0, cy - 4.0), vec2(cx - 6.0, cy + 4.0), vec2(cx + 1.0, cy + 9.0), c);
    draw_triangle(vec2(cx - 6.0, cy - 4.0), vec2(cx + 1.0, cy + 9.0), vec2(cx + 1.0, cy - 9.0), c);
    if glyph == 0 {
        for k in 0..2 {
            let r = 5.0 + k as f32 * 4.0;
            let mut prev: Option<Vec2> = None;
            for i in 0..=6 {
                let a = -0.7 + i as f32 * 1.4 / 6.0;
                let p = vec2(cx + 2.0 + a.cos() * r, cy + a.sin() * r);
                if let Some(q) = prev {
                    draw_line(q.x, q.y, p.x, p.y, 1.6, c);
                }
                prev = Some(p);
            }
        }
    } else {
        let red = hex(content::RED, 0.95);
        draw_line(cx + 5.0, cy - 5.0, cx + 12.0, cy + 5.0, 2.0, red);
        draw_line(cx + 12.0, cy - 5.0, cx + 5.0, cy + 5.0, 2.0, red);
    }
}

pub fn scrollbar(track: Rect, visible_frac: f32, pos_frac: f32, hover: bool) {
    draw_rectangle(track.0, track.1, track.2, track.3, hex(0x0a2130, 0.9));
    draw_rectangle_lines(track.0, track.1, track.2, track.3, 1.0, hex(content::CYAN, 0.16));
    let th = (track.3 * visible_frac.clamp(0.06, 1.0)).max(20.0);
    let ty = track.1 + (track.3 - th) * pos_frac.clamp(0.0, 1.0);
    draw_rectangle(track.0, ty, track.2, th, hex(if hover { content::AMBER } else { content::CYAN }, 0.85));
    draw_rectangle_lines(track.0, ty, track.2, th, 1.0, hex(0xffffff, 0.2));
}

pub fn section(title: &str, x: f32, y: f32, accent: u32) {
    draw_text(title, x, y, 13, hex(accent, 0.95));
    let w = measure_text(title, None, 13, 1.0).width;
    draw_line(x + w + 8.0, y - 4.0, x + w + 70.0, y - 4.0, 1.0, hex(accent, 0.3));
}

pub fn key_row(rc: Rect, key: &str, desc: &str) {
    draw_rectangle(rc.0, rc.1, rc.2, rc.3, hex(0x061a26, 0.7));
    draw_rectangle_lines(rc.0, rc.1, rc.2, rc.3, 1.0, hex(content::CYAN, 0.12));
    let kw = measure_text(key, None, 11, 1.0).width + 14.0;
    draw_rectangle(rc.0 + 8.0, rc.1 + 5.0, kw, rc.3 - 10.0, hex(content::CYAN, 0.12));
    draw_rectangle_lines(rc.0 + 8.0, rc.1 + 5.0, kw, rc.3 - 10.0, 1.0, hex(content::CYAN, 0.35));
    draw_text(key, rc.0 + 15.0, rc.1 + rc.3 * 0.5 + 4.0, 11, hex(content::CYAN, 0.95));
    draw_text(desc, rc.0 + 18.0 + kw, rc.1 + rc.3 * 0.5 + 4.0, 12, hex(content::SLATE, 0.95));
}

/// Keeps the whole menu inside short viewports instead of pushing buttons off-screen.
pub fn fit_menu(mut l: MenuLayout, sh: f32) -> MenuLayout {
    let last = l.records[2];
    let needed = last.1 + last.3 + 62.0;
    let limit = sh - 14.0;
    if needed <= limit {
        return l;
    }
    let k = (limit / needed).max(0.5);
    for r in l.species.iter_mut() {
        r.1 *= k;
        r.3 = (r.3 * k).max(96.0);
    }
    for r in l.diff.iter_mut() {
        r.1 *= k;
        r.3 = (r.3 * k).max(56.0);
    }
    l.start.1 *= k;
    l.start.3 = (l.start.3 * k).max(42.0);
    for r in l.records.iter_mut() {
        r.1 *= k;
        r.3 = (r.3 * k).max(48.0);
    }
    l
}

pub fn menu_layout(sw: f32, sh: f32) -> MenuLayout {
    let narrow = sw < 760.0;
    let cw = if narrow { sw * 0.86 } else { (sw * 0.86).min(920.0) };
    let x0 = (sw - cw) * 0.5;
    let mut species = Vec::new();
    if narrow {
        let h = 86.0;
        let mut y = sh * 0.26;
        for _ in 0..3 {
            species.push((x0, y, cw, h));
            y += h + 10.0;
        }
    } else {
        let gap = 14.0;
        let w = (cw - gap * 2.0) / 3.0;
        let y = sh * 0.30;
        for i in 0..3 {
            species.push((x0 + i as f32 * (w + gap), y, w, 168.0));
        }
    }
    let last = species.last().unwrap();
    let dy = last.1 + last.3 + 18.0;
    let dw = 120.0;
    let dgap = 10.0;
    let dx0 = sw * 0.5 - (dw * 3.0 + dgap * 2.0) * 0.5;
    let diff = (0..3).map(|i| (dx0 + i as f32 * (dw + dgap), dy, dw, 58.0)).collect();
    let start = (sw * 0.5 - 130.0, dy + 74.0, 260.0, 52.0);
    let ry = start.1 + 68.0;
    let rw = 132.0;
    let rgap = 12.0;
    let rx0 = sw * 0.5 - (rw * 3.0 + rgap * 2.0) * 0.5;
    let records = (0..3).map(|i| (rx0 + i as f32 * (rw + rgap), ry, rw, 54.0)).collect();
    MenuLayout { species, diff, start, records }
}

pub fn pause_layout(sw: f32, sh: f32) -> PauseLayout {
    let w = 460.0f32.min(sw * 0.9);
    let h = 340.0;
    let x = (sw - w) * 0.5;
    let y = (sh - h) * 0.5;
    let bw = w - 60.0;
    PauseLayout {
        panel: (x, y, w, h),
        resume: (x + 30.0, y + 92.0, bw, 46.0),
        quit: (x + 30.0, y + 148.0, bw, 46.0),
        shake: (x + 30.0, y + 212.0, bw, 40.0),
        quality: (x + 30.0, y + 260.0, bw, 40.0),
    }
}

pub fn panel(rc: Rect, accent: u32) {
    draw_rectangle(rc.0, rc.1, rc.2, rc.3, hex(0x04101b, 0.94));
    draw_rectangle_lines(rc.0, rc.1, rc.2, rc.3, 1.5, hex(accent, 0.28));
    let t = 9.0;
    let c = hex(accent, 0.7);
    draw_line(rc.0, rc.1, rc.0 + t, rc.1, 2.0, c);
    draw_line(rc.0, rc.1, rc.0, rc.1 + t, 2.0, c);
    draw_line(rc.0 + rc.2 - t, rc.1, rc.0 + rc.2, rc.1, 2.0, c);
    draw_line(rc.0 + rc.2, rc.1, rc.0 + rc.2, rc.1 + t, 2.0, c);
    draw_line(rc.0, rc.1 + rc.3 - t, rc.0, rc.1 + rc.3, 2.0, c);
    draw_line(rc.0, rc.1 + rc.3, rc.0 + t, rc.1 + rc.3, 2.0, c);
    draw_line(rc.0 + rc.2 - t, rc.1 + rc.3, rc.0 + rc.2, rc.1 + rc.3, 2.0, c);
    draw_line(rc.0 + rc.2, rc.1 + rc.3 - t, rc.0 + rc.2, rc.1 + rc.3, 2.0, c);
}

pub fn button(rc: Rect, label: &str, accent: u32, hover: bool, primary: bool) {
    let fill = if primary {
        hex(0x0fb9cf, if hover { 1.0 } else { 0.88 })
    } else {
        hex(0x0c2130, if hover { 0.95 } else { 0.8 })
    };
    draw_rectangle(rc.0, rc.1, rc.2, rc.3, fill);
    draw_rectangle_lines(rc.0, rc.1, rc.2, rc.3, if hover { 2.0 } else { 1.0 }, hex(accent, if hover { 0.9 } else { 0.35 }));
    let w = measure_text(label, None, 16, 1.0).width;
    let col = if primary { hex(0x03202a, 1.0) } else { hex(content::PEARL, 0.95) };
    draw_text(label, rc.0 + (rc.2 - w) * 0.5, rc.1 + rc.3 * 0.5 + 6.0, 16, col);
}

pub fn bar(x: f32, y: f32, w: f32, h: f32, ratio: f32, rgb: u32, label: &str, value: &str) {
    draw_text(label, x, y - 3.0, 11, hex(content::DIM, 1.0));
    let vw = measure_text(value, None, 11, 1.0).width;
    draw_text(value, x + w - vw, y - 3.0, 11, hex(content::PEARL, 0.95));
    draw_rectangle(x, y, w, h, hex(0x05141e, 0.9));
    draw_rectangle(x, y, w * ratio.clamp(0.0, 1.0), h, hex(rgb, 0.9));
    draw_rectangle_lines(x, y, w, h, 1.0, hex(content::CYAN, 0.25));
}

pub fn text_center(txt: &str, cx: f32, y: f32, size: u16, color: Color) {
    let w = measure_text(txt, None, size, 1.0).width;
    draw_text(txt, cx - w * 0.5, y, size, color);
}

pub fn text_right(txt: &str, x: f32, y: f32, size: u16, color: Color) {
    let w = measure_text(txt, None, size, 1.0).width;
    draw_text(txt, x - w, y, size, color);
}

pub fn title(text: &str, cx: f32, y: f32, size: f32) {
    let spacing = size * 0.12;
    let mut total = 0.0;
    for ch in text.chars() {
        total += measure_text(&ch.to_string(), None, size as u16, 1.0).width + spacing;
    }
    total -= spacing;
    let mut x = cx - total * 0.5;
    for ch in text.chars() {
        let s = ch.to_string();
        let w = measure_text(&s, None, size as u16, 1.0).width;
        draw_text(&s, x + 2.0, y + 2.0, size as u16, hex(0x02060d, 0.85));
        draw_text(&s, x, y, size as u16, hex(content::CYAN, 0.95));
        x += w + spacing;
    }
}

pub fn wrap(text: &str, max_w: f32, size: u16) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in text.split_whitespace() {
        let trial = if cur.is_empty() { word.to_string() } else { format!("{} {}", cur, word) };
        if measure_text(&trial, None, size, 1.0).width > max_w && !cur.is_empty() {
            lines.push(cur);
            cur = word.to_string();
        } else {
            cur = trial;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

pub fn species_card(r: &mut Renderer, rc: Rect, def: &SpeciesDef, selected: bool, hover: bool) {
    panel(rc, if selected { def.color } else { content::CYAN });
    if selected || hover {
        r.glow(rc.0 + rc.2 * 0.5, rc.1 + rc.3 * 0.5, rc.2 * 0.5, def.color, if selected { 0.1 } else { 0.05 });
    }
    let x = rc.0 + 14.0;
    let mut y = rc.1 + 26.0;
    draw_text(def.name, x, y, 19, hex(def.color, 1.0));
    draw_text(def.tag, x + measure_text(def.name, None, 19, 1.0).width + 10.0, y, 12, hex(content::DIM, 1.0));
    y += 18.0;
    let max_lines = if rc.3 < 120.0 { 1 } else { 3 };
    for line in wrap(def.desc, rc.2 - 28.0, 13).iter().take(max_lines) {
        draw_text(line, x, y, 13, hex(content::SLATE, 0.95));
        y += 16.0;
    }
    let stats = format!("HP {}   SPD {}   DASH {:.1}s", def.hp as i32, def.speed as i32, def.dash_cd);
    draw_text(&stats, x, rc.1 + rc.3 - 26.0, 12, hex(content::PEARL, 0.85));
    draw_text(&format!("Weapon: {}", def.weapon), x, rc.1 + rc.3 - 10.0, 12, hex(content::AMBER, 0.9));
    if selected {
        draw_rectangle_lines(rc.0, rc.1, rc.2, rc.3, 2.0, hex(def.color, 0.9));
    }
}

pub fn diff_button(rc: Rect, def: &DiffDef, selected: bool, hover: bool) {
    let accent = if selected { content::CYAN } else { content::DIM };
    draw_rectangle(rc.0, rc.1, rc.2, rc.3, hex(0x05121b, if hover { 0.95 } else { 0.8 }));
    draw_rectangle_lines(rc.0, rc.1, rc.2, rc.3, if selected { 2.0 } else { 1.0 }, hex(accent, if selected { 0.9 } else { 0.35 }));
    let cx = rc.0 + rc.2 * 0.5;
    text_center(def.name, cx, rc.1 + 19.0, 15, hex(if selected { content::CYAN } else { content::PEARL }, 0.95));
    text_center(&format!("HP x{:.2}  DMG x{:.2}", def.hp, def.dmg), cx, rc.1 + 35.0, 10, hex(content::DIM, 1.0));
    text_center(&format!("CNT x{:.2}  SCORE x{:.2}", def.count, def.score), cx, rc.1 + 49.0, 10, hex(content::DIM, 1.0));
}

pub fn record(rc: Rect, label: &str, value: &str) {
    panel(rc, content::CYAN);
    let cx = rc.0 + rc.2 * 0.5;
    text_center(label, cx, rc.1 + 18.0, 10, hex(content::DIM, 1.0));
    text_center(value, cx, rc.1 + 42.0, 20, hex(content::AMBER, 0.95));
}
