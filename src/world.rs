// src/world.rs
use std::collections::HashMap;

use macroquad::prelude::*;

use crate::content::{self, CHUNK};
use crate::render::Renderer;
use crate::util::{hex, rand_f, w2s, HashRng};

pub struct Particle {
    p: Vec2,
    v: Vec2,
    life: f32,
    max: f32,
    r: f32,
    rgb: u32,
}

struct Kelp { x: f32, y: f32, h: f32, w: f32, ph: f32, sp: f32 }
struct Rock { c: Vec2, pts: Vec<Vec2> }
struct Vent { x: f32, y: f32, r: f32, rgb: u32, ph: f32 }
struct Chunk { kelp: Vec<Kelp>, rocks: Vec<Rock>, vents: Vec<Vent> }
struct Snow { x: f32, y: f32, z: f32, r: f32, ph: f32, sw: f32 }
struct Whale { active: bool, x: f32, y: f32, dir: f32, next: f32 }

pub struct World {
    chunks: HashMap<(i32, i32), Chunk>,
    snow: Vec<Snow>,
    particles: Vec<Particle>,
    whale: Whale,
    quality: u8,
}

impl World {
    pub fn new(quality: u8) -> Self {
        let mut w = Self {
            chunks: HashMap::new(),
            snow: Vec::new(),
            particles: Vec::new(),
            whale: Whale { active: false, x: 0.0, y: 0.0, dir: 1.0, next: rand_f(14.0, 30.0) },
            quality,
        };
        w.set_quality(quality);
        w
    }
// src/world.rs  — add this method inside `impl World` (rest of the file unchanged)
    pub fn particle_count(&self) -> usize {
        self.particles.len()
    }
    pub fn set_quality(&mut self, quality: u8) {
        self.quality = quality;
        let count = if quality == 0 { 70 } else { 130 };
        self.snow.clear();
        for _ in 0..count {
            self.snow.push(Snow {
                x: rand_f(0.0, screen_width()),
                y: rand_f(0.0, screen_height()),
                z: rand_f(0.25, 1.0),
                r: rand_f(0.6, 2.3),
                ph: rand_f(0.0, std::f32::consts::TAU),
                sw: rand_f(0.2, 0.9),
            });
        }
    }

    fn cap(&self) -> usize {
        if self.quality == 0 { 160 } else { 320 }
    }

    pub fn clear_particles(&mut self) {
        self.particles.clear();
    }

    pub fn burst(&mut self, p: Vec2, n: usize, rgb: u32, speed: f32, life: f32, r: f32) {
        let room = self.cap().saturating_sub(self.particles.len());
        for _ in 0..n.min(room) {
            let a = rand_f(0.0, std::f32::consts::TAU);
            let s = rand_f(speed * 0.25, speed);
            self.particles.push(Particle {
                p,
                v: vec2(a.cos() * s, a.sin() * s),
                life: rand_f(life * 0.55, life),
                max: life,
                r: rand_f(r * 0.45, r),
                rgb,
            });
        }
    }

    pub fn update(&mut self, dt: f32, cam: Vec2, t: f32) {
        let cx = (cam.x / CHUNK).floor() as i32;
        let cy = (cam.y / CHUNK).floor() as i32;
        for dy in -2..=2 {
            for dx in -2..=2 {
                let key = (cx + dx, cy + dy);
                self.chunks.entry(key).or_insert_with(|| gen_chunk(key.0, key.1));
            }
        }
        // Keep a margin beyond the streamed ring so revisits do not regenerate immediately.
        self.chunks.retain(|k, _| (k.0 - cx).abs() <= 3 && (k.1 - cy).abs() <= 3);
        let mut vents = Vec::new();
        for dy in -1..=1 {
            for dx in -1..=1 {
                if let Some(ch) = self.chunks.get(&(cx + dx, cy + dy)) {
                    for v in &ch.vents {
                        vents.push((v.x, v.y, v.rgb));
                    }
                }
            }
        }
        for (x, y, rgb) in vents {
            if rand_f(0.0, 1.0) < dt * 0.5 {
                self.burst(vec2(x, y), 1, rgb, 26.0, 1.4, 2.2);
            }
        }
        self.update_ambient(dt, t);
    }

    pub fn update_ambient(&mut self, dt: f32, t: f32) {
        let sw = screen_width();
        let sh = screen_height();
        for s in &mut self.snow {
            s.y += (5.0 + s.z * 26.0) * dt;
            s.x += (t * 0.4 + s.ph).sin() * s.sw * dt * 10.0;
            if s.y > sh + 6.0 {
                s.y = -6.0;
                s.x = rand_f(0.0, sw);
            }
            if s.x < -6.0 { s.x = sw + 6.0; }
            if s.x > sw + 6.0 { s.x = -6.0; }
        }
        let wl = &mut self.whale;
        if wl.active {
            wl.x += wl.dir * 26.0 * dt;
            if wl.x < -420.0 || wl.x > sw + 420.0 {
                wl.active = false;
                wl.next = rand_f(35.0, 70.0);
            }
        } else {
            wl.next -= dt;
            if wl.next <= 0.0 {
                wl.active = true;
                wl.dir = if rand_f(0.0, 1.0) < 0.5 { 1.0 } else { -1.0 };
                wl.x = if wl.dir > 0.0 { -360.0 } else { sw + 360.0 };
                wl.y = rand_f(sh * 0.2, sh * 0.8);
            }
        }
        let mut i = 0;
        while i < self.particles.len() {
            let p = &mut self.particles[i];
            p.life -= dt;
            if p.life <= 0.0 {
                self.particles.swap_remove(i);
                continue;
            }
            let drag = (-3.0 * dt).exp();
            p.v = p.v * drag;
            p.v.y -= 6.0 * dt;
            p.p += p.v * dt;
            i += 1;
        }
    }

    pub fn draw(&self, r: &mut Renderer, cam: Vec2, zoom: f32, t: f32) {
        let sw = screen_width();
        let sh = screen_height();
        for ch in self.chunks.values() {
            for rock in &ch.rocks {
                let c = w2s(rock.c, cam, zoom);
                if c.x < -200.0 || c.x > sw + 200.0 || c.y < -200.0 || c.y > sh + 200.0 {
                    continue;
                }
                let n = rock.pts.len();
                for i in 0..n {
                    let a = w2s(rock.pts[i], cam, zoom);
                    let b = w2s(rock.pts[(i + 1) % n], cam, zoom);
                    draw_triangle(c, a, b, hex(0x07202f, 0.92));
                }
            }
            for k in &ch.kelp {
                let base = w2s(vec2(k.x, k.y), cam, zoom);
                if base.x < -120.0 || base.x > sw + 120.0 || base.y < -k.h * zoom - 100.0 || base.y > sh + 100.0 {
                    continue;
                }
                let sway = (t * k.sp + k.ph).sin() * 30.0 * zoom;
                let mut px = base.x;
                let mut py = base.y;
                for s in 1..=4 {
                    let f = s as f32 / 4.0;
                    let nx = base.x + sway * f * f;
                    let ny = base.y - k.h * zoom * f;
                    draw_line(px, py, nx, ny, k.w * (1.0 - f * 0.4) * zoom, hex(0x0e3a4a, 0.85));
                    px = nx;
                    py = ny;
                }
                if self.quality == 1 {
                    r.glow(px, py, 14.0 * zoom, content::CYAN, 0.12);
                }
            }
            for v in &ch.vents {
                let p = w2s(vec2(v.x, v.y), cam, zoom);
                if p.x < -80.0 || p.x > sw + 80.0 || p.y < -80.0 || p.y > sh + 80.0 {
                    continue;
                }
                let pulse = 0.28 + 0.12 * (t * 2.0 + v.ph).sin();
                r.glow(p.x, p.y, v.r * 3.5 * zoom, v.rgb, pulse);
                draw_circle(p.x, p.y, v.r * 0.4 * zoom, hex(v.rgb, 0.8));
            }
        }
    }

    pub fn draw_whale(&self, r: &mut Renderer) {
        let wl = &self.whale;
        if !wl.active {
            return;
        }
        let col = hex(0x03151f, 0.55);
        let mut outline: Vec<Vec2> = Vec::with_capacity(26);
        for i in 0..=12 {
            let a = std::f32::consts::PI * i as f32 / 12.0;
            outline.push(vec2(wl.x + a.cos() * 170.0 * wl.dir, wl.y - a.sin() * 46.0));
        }
        for i in (0..=12).rev() {
            let a = std::f32::consts::PI * i as f32 / 12.0;
            outline.push(vec2(wl.x + a.cos() * 170.0 * wl.dir, wl.y + a.sin() * 38.0));
        }
        let c = vec2(wl.x, wl.y);
        for i in 0..outline.len() {
            draw_triangle(c, outline[i], outline[(i + 1) % outline.len()], col);
        }
        let tx = wl.x - 170.0 * wl.dir;
        draw_triangle(vec2(tx, wl.y), vec2(tx - 45.0 * wl.dir, wl.y - 34.0), vec2(tx - 28.0 * wl.dir, wl.y), col);
        draw_triangle(vec2(tx, wl.y), vec2(tx - 45.0 * wl.dir, wl.y + 34.0), vec2(tx - 28.0 * wl.dir, wl.y), col);
        if self.quality == 1 {
            for i in 0..7 {
                r.glow(wl.x + (-120.0 + i as f32 * 40.0) * wl.dir, wl.y + (i as f32).sin() * 10.0, 9.0, content::CYAN, 0.25);
            }
        }
    }

    pub fn draw_snow(&self, near: bool) {
        for s in &self.snow {
            if (s.z > 0.5) != near {
                continue;
            }
            let a = 0.1 + s.z * 0.25;
            draw_circle(s.x, s.y, s.r * if near { 1.2 } else { 1.0 }, hex(0xbfeaff, a));
        }
    }

    pub fn draw_particles(&self, r: &mut Renderer, cam: Vec2, zoom: f32) {
        let sw = screen_width();
        let sh = screen_height();
        for p in &self.particles {
            let k = p.life / p.max;
            let s = w2s(p.p, cam, zoom);
            if s.x < -40.0 || s.x > sw + 40.0 || s.y < -40.0 || s.y > sh + 40.0 {
                continue;
            }
            let rad = p.r * (0.4 + 0.6 * k) * zoom;
            draw_circle(s.x, s.y, rad, hex(p.rgb, 0.62 * k));
            if p.r > 2.5 {
                r.glow(s.x, s.y, rad * 2.4, p.rgb, 0.3 * k);
            }
        }
    }
}

fn gen_chunk(cx: i32, cy: i32) -> Chunk {
    let mut rng = HashRng::new(cx, cy, 0x5A48_4152);
    let bx = cx as f32 * CHUNK;
    let by = cy as f32 * CHUNK;
    let mut kelp = Vec::new();
    for _ in 0..rng.i(3, 6) {
        kelp.push(Kelp {
            x: bx + rng.f(0.0, CHUNK),
            y: by + rng.f(CHUNK * 0.3, CHUNK),
            h: rng.f(170.0, 430.0),
            w: rng.f(5.0, 12.0),
            ph: rng.f(0.0, std::f32::consts::TAU),
            sp: rng.f(0.25, 0.6),
        });
    }
    let mut rocks = Vec::new();
    for _ in 0..rng.i(1, 3) {
        let c = vec2(bx + rng.f(60.0, CHUNK - 60.0), by + rng.f(CHUNK * 0.3, CHUNK - 40.0));
        let rad = rng.f(60.0, 140.0);
        let mut pts = Vec::new();
        for i in 0..6 {
            let a = std::f32::consts::PI + i as f32 / 5.0 * std::f32::consts::PI;
            pts.push(vec2(c.x + a.cos() * rad * rng.f(0.75, 1.1), c.y + a.sin() * rad * 0.55 * rng.f(0.7, 1.1)));
        }
        rocks.push(Rock { c, pts });
    }
    let mut vents = Vec::new();
    for _ in 0..rng.i(0, 2) {
        let rgb = [content::CYAN, content::AMBER, content::VIOLET][rng.i(0, 2) as usize];
        vents.push(Vent {
            x: bx + rng.f(40.0, CHUNK - 40.0),
            y: by + rng.f(40.0, CHUNK - 40.0),
            r: rng.f(9.0, 16.0),
            rgb,
            ph: rng.f(0.0, std::f32::consts::TAU),
        });
    }
    Chunk { kelp, rocks, vents }
}
