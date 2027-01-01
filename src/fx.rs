// src/fx.rs
use std::sync::Mutex;

use macroquad::prelude::*;

use crate::content;
use crate::render::Renderer;
use crate::ui;
use crate::util::{clampf, hex, rand_f, w2s};

struct Float {
    pos: Vec2,
    vy: f32,
    life: f32,
    max: f32,
    text: String,
    rgb: u32,
    size: u16,
}

static FLOATS: Mutex<Vec<Float>> = Mutex::new(Vec::new());
static FLASH: Mutex<(u32, f32)> = Mutex::new((0xffffff, 0.0));
static SHAKE: Mutex<f32> = Mutex::new(0.0);
static STOP: Mutex<f32> = Mutex::new(0.0);
static BEAT: Mutex<f32> = Mutex::new(0.0);
static CAP: Mutex<usize> = Mutex::new(44);

pub fn set_cap(quality: u8) {
    if let Ok(mut c) = CAP.lock() {
        *c = if quality == 0 { 24 } else { 44 };
    }
}

pub fn clear() {
    if let Ok mut_f @ mut g = FLOATS.lock() {
        let _ = mut_f;
        g.clear();
    }
}

pub fn text(pos: Vec2, txt: &str, rgb: u32, size: u16) {
    let cap = *CAP.lock().unwrap_or_else(|e| e.into_inner());
    if let Ok(mut g) = FLOATS.lock() {
        if g.len() >= cap {
            g.remove(0);
        }
        g.push(Float { pos, vy: -46.0, life: 0.72, max: 0.72, text: txt.to_string(), rgb, size });
    }
}

pub fn number(pos: Vec2, value: f32, crit: bool) {
    text(
        pos,
        &format!("{:.0}", value.max(1.0)),
        if crit { content::AMBER } else { content::PEARL },
        if crit { 20 } else { 14 },
    );
}

pub fn flash(rgb: u32, a: f32) {
    if let Ok(mut f) = FLASH.lock() {
        if a > f.1 {
            *f = (rgb, a);
        }
    }
}

pub fn shake(v: f32) {
    if let Ok(mut s) = SHAKE.lock() {
        *s = (*s + v).min(30.0);
    }
}

pub fn shake_offset(enabled: bool) -> Vec2 {
    if !enabled {
        return vec2(0.0, 0.0);
    }
    let s = *SHAKE.lock().unwrap_or_else(|e| e.into_inner());
    if s < 0.2 {
        return vec2(0.0, 0.0);
    }
    vec2(rand_f(-s, s), rand_f(-s, s))
}

pub fn hit_stop(t: f32) {
    if let Ok(mut s) = STOP.lock() {
        *s = s.max(t);
    }
}

pub fn beat(intensity: f32) {
    if let Ok(mut b) = BEAT.lock() {
        *b = (0.25 + intensity * 0.5).min(1.0);
    }
}

fn decay_screen(dt: f32) {
    if let Ok(mut f) = FLASH.lock() {
        f.1 = (f.1 - dt * 2.2).max(0.0);
    }
    if let Ok(mut s) = SHAKE.lock() {
        *s *= (-6.0 * dt).exp();
    }
    if let Ok(mut b) = BEAT.lock() {
        *b = (*b - dt * 3.4).max(0.0);
    }
}

/// Advances the freeze timer; returns true while the simulation must stay frozen.
pub fn tick_stop(dt: f32) -> bool {
    decay_screen(dt);
    let mut s = STOP.lock().unwrap_or_else(|e| e.into_inner());
    *s = (*s - dt).max(0.0);
    *s > 0.0
}

pub fn update(dt: f32) {
    decay_screen(dt);
    if let Ok(mut g) = FLOATS.lock() {
        let mut i = 0;
        while i < g.len() {
            let f = &mut g[i];
            f.life -= dt;
            f.pos.y += f.vy * dt;
            f.vy *= 0.06f32.powf(dt);
            if f.life <= 0.0 {
                g.swap_remove(i);
            } else {
                i += 1;
            }
        }
    }
}

pub fn draw_world(r: &mut Renderer, cam: Vec2, zoom: f32) {
    let Ok(g) = FLOATS.lock() else { return };
    let sw = screen_width();
    let sh = screen_height();
    for f in g.iter() {
        let s = w2s(f.pos, cam, zoom);
        if s.x < -60.0 || s.x > sw + 60.0 || s.y < -40.0 || s.y > sh + 40.0 {
            continue;
        }
        let a = clampf(f.life / f.max * 1.7, 0.0, 1.0);
        let size = ((f.size as f32) * zoom.max(0.8)) as u16;
        ui::text_center(&f.text, s.x + 1.5, s.y + 1.5, size, hex(0x01050a, a * 0.85));
        ui::text_center(&f.text, s.x, s.y, size, hex(f.rgb, a));
        if f.size >= 20 {
            r.glow(s.x, s.y, 22.0 * zoom, f.rgb, a * 0.25);
        }
    }
}

pub fn draw_screen(r: &mut Renderer, hp_ratio: f32, t: f32) {
    let sw = screen_width();
    let sh = screen_height();
    let danger = hp_ratio > 0.0 && hp_ratio < 0.3;
    if danger {
        r.danger(0.16 + (t * 5.0).sin() * 0.06);
    }
    let b = *BEAT.lock().unwrap_or_else(|e| e.into_inner());
    if b > 0.01 {
        let col = if danger { content::RED } else { content::CYAN };
        draw_rectangle_lines(0.0, 0.0, sw, sh, 6.0, hex(col, b * 0.22));
    }
    let (rgb, a) = *FLASH.lock().unwrap_or_else(|e| e.into_inner());
    if a > 0.005 {
        draw_rectangle(0.0, 0.0, sw, sh, hex(rgb, a * 0.55));
    }
}
