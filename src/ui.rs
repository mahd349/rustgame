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
