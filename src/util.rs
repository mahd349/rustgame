// src/util.rs
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

pub fn clampf(v: f32, lo: f32, hi: f32) -> f32 {
    v.max(lo).min(hi)
}

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn damp(current: f32, target: f32, rate: f32, dt: f32) -> f32 {
    mix(current, target, 1.0 - (-rate * dt).exp())
}

pub fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = clampf((x - e0) / (e1 - e0), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn hex(rgb: u32, a: f32) -> Color {
    Color::new(
        ((rgb >> 16) & 255) as f32 / 255.0,
        ((rgb >> 8) & 255) as f32 / 255.0,
        (rgb & 255) as f32 / 255.0,
        a,
    )
}

pub fn rand_f(lo: f32, hi: f32) -> f32 {
    macroquad::rand::gen_range(lo, hi)
}

pub fn w2s(p: Vec2, cam: Vec2, zoom: f32) -> Vec2 {
    vec2(
        (p.x - cam.x) * zoom + screen_width() * 0.5,
        (p.y - cam.y) * zoom + screen_height() * 0.5,
    )
}

// Zero-length input must never produce NaN velocities.
pub fn unit(v: Vec2) -> Vec2 {
    let l = v.length();
    if l > 1e-4 {
        v / l
    } else {
        vec2(1.0, 0.0)
    }
}

pub fn dist2(a: Vec2, b: Vec2) -> f32 {
    let d = a - b;
    d.x * d.x + d.y * d.y
}

pub fn ang_diff(target: f32, current: f32) -> f32 {
    let mut d = (target - current) % TAU;
    if d > PI {
        d -= TAU;
    }
    if d < -PI {
        d += TAU;
    }
    d
}

pub fn turn_to(current: f32, target: f32, max_step: f32) -> f32 {
    current + ang_diff(target, current).clamp(-max_step, max_step)
}

// Deterministic per-chunk RNG so streamed decor is stable when revisited.
pub struct HashRng(u32);

impl HashRng {
    pub fn new(x: i32, y: i32, seed: u32) -> Self {
        let mut h = (x as u32).wrapping_mul(0x9E37_79B9) ^ (y as u32).wrapping_mul(0x85EB_CA6B) ^ seed;
        h ^= h >> 16;
        h = h.wrapping_mul(0x7FEB_352D);
        h ^= h >> 15;
        Self(h)
    }

    pub fn next_u32(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x6D2B_79F5);
        let mut z = self.0;
        z = (z ^ (z >> 15)).wrapping_mul(z | 1);
        z ^= z.wrapping_add((z ^ (z >> 7)).wrapping_mul(z | 61));
        z ^ (z >> 14)
    }

    pub fn f(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (self.next_u32() as f32 / u32::MAX as f32) * (hi - lo)
    }

    pub fn i(&mut self, lo: i32, hi: i32) -> i32 {
        lo + (self.next_u32() % (hi - lo + 1) as u32) as i32
    }
}
