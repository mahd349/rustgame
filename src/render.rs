// src/render.rs
use std::collections::HashMap;

use macroquad::prelude::*;

// src/render.rs — patch 1: struct fields
pub struct Renderer {
    glow_cache: HashMap<(u32, u32), Texture2D>,
    bg: Texture2D,
    ray: Texture2D,
    vignette: Texture2D,
    danger: Texture2D,
    quality: u8,
}

impl Renderer {
// src/render.rs — patch 2: replace `new`
    pub fn new() -> Self {
        Self {
            glow_cache: HashMap::new(),
            bg: make_bg(),
            ray: make_ray(),
            vignette: make_vignette(),
            danger: make_danger(),
            quality: 1,
        }
    }

    pub fn set_quality(&mut self, quality: u8) {
        self.quality = quality.min(1);
    }

    pub fn danger(&self, alpha: f32) {
        if alpha <= 0.004 {
            return;
        }
        draw_texture_ex(
            &self.danger,
            0.0,
            0.0,
            Color::new(1.0, 1.0, 1.0, alpha.min(1.0)),
            DrawTextureParams { dest_size: Some(vec2(screen_width(), screen_height())), ..Default::default() },
        );
    }

// src/render.rs — patch 3: first lines of `glow`
    pub fn glow(&mut self, x: f32, y: f32, radius: f32, rgb: u32, alpha: f32) {
        if alpha <= 0.01 || (self.quality == 0 && alpha < 0.18) {
            return;
        }
        let step = if self.quality == 0 { 10.0 } else { 6.0 };
        let bucket = (((radius / step).round() as i32).max(1) as u32) * step as u32;
        let bucket = (((radius / 6.0).round() as i32).max(1) as u32) * 6;
        let key = (rgb, bucket);
        if !self.glow_cache.contains_key(&key) {
            // Bound the cache so long sessions cannot grow GPU memory without limit.
            if self.glow_cache.len() > 240 {
                self.glow_cache.clear();
            }
            self.glow_cache.insert(key, make_glow(rgb, bucket));
        }
        let tex = &self.glow_cache[&key];
        let d = bucket as f32;
        draw_texture_ex(
            tex,
            x - d,
            y - d,
            Color::new(1.0, 1.0, 1.0, alpha.min(1.0)),
            DrawTextureParams { dest_size: Some(vec2(d * 2.0, d * 2.0)), ..Default::default() },
        );
    }

    pub fn background(&self) {
        draw_texture_ex(
            &self.bg,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams { dest_size: Some(vec2(screen_width(), screen_height())), ..Default::default() },
        );
    }

    pub fn rays(&self, t: f32, count: usize) {
        let sw = screen_width();
        let sh = screen_height();
        for i in 0..count {
            let x = sw * (0.08 + i as f32 * 0.21) + (t * 0.13 + i as f32).sin() * 40.0;
            let a = 0.30 + (t * 0.3 + i as f32 * 2.0).sin() * 0.08;
            draw_texture_ex(
                &self.ray,
                x - 70.0,
                -30.0,
                Color::new(1.0, 1.0, 1.0, a),
                DrawTextureParams { dest_size: Some(vec2(140.0, sh * 1.15)), ..Default::default() },
            );
        }
    }

    pub fn vignette(&self) {
        draw_texture_ex(
            &self.vignette,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams { dest_size: Some(vec2(screen_width(), screen_height())), ..Default::default() },
        );
    }
}

fn make_glow(rgb: u32, radius: u32) -> Texture2D {
    let size = radius * 2;
    let mut bytes = vec![0u8; (size * size * 4) as usize];
    let c = hex(rgb, 1.0);
    let r = radius as f32;
    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 + 0.5 - r;
            let dy = y as f32 + 0.5 - r;
            let d = (dx * dx + dy * dy).sqrt() / r;
            let a = if d >= 1.0 { 0.0 } else { (1.0 - d).powf(2.2) };
            let idx = ((y * size + x) * 4) as usize;
            bytes[idx] = (c.r * 255.0) as u8;
            bytes[idx + 1] = (c.g * 255.0) as u8;
            bytes[idx + 2] = (c.b * 255.0) as u8;
            bytes[idx + 3] = (a * 235.0) as u8;
        }
    }
    let t = Texture2D::from_rgba8(size as u16, size as u16, &bytes);
    t.set_filter(FilterMode::Linear);
    t
}

fn make_bg() -> Texture2D {
    let h = 256u16;
    let w = 2u16;
    let stops: [(f32, u32); 4] = [(0.0, 0x02060d), (0.32, 0x04121e), (0.68, 0x062231), (1.0, 0x03101c)];
    let mut bytes = vec![0u8; w as usize * h as usize * 4];
    for y in 0..h {
        let v = y as f32 / (h - 1) as f32;
        let mut seg = 0;
        while seg < stops.len() - 2 && v > stops[seg + 1].0 {
            seg += 1;
        }
        let (p0, c0) = stops[seg];
        let (p1, c1) = stops[seg + 1];
        let t = clampf((v - p0) / (p1 - p0), 0.0, 1.0);
        let a = hex(c0, 1.0);
        let b = hex(c1, 1.0);
        let r = mix(a.r, b.r, t);
        let g = mix(a.g, b.g, t);
        let bl = mix(a.b, b.b, t);
        for x in 0..w {
            let idx = ((y * w + x) * 4) as usize;
            bytes[idx] = (r * 255.0) as u8;
            bytes[idx + 1] = (g * 255.0) as u8;
            bytes[idx + 2] = (bl * 255.0) as u8;
            bytes[idx + 3] = 255;
        }
    }
    let t = Texture2D::from_rgba8(w, h, &bytes);
    t.set_filter(FilterMode::Linear);
    t
}

fn make_ray() -> Texture2D {
    let w = 128u16;
    let h = 512u16;
    let mut bytes = vec![0u8; w as usize * h as usize * 4];
    for y in 0..h {
        let v = y as f32 / h as f32;
        let half = 26.0 + v * 38.0;
        for x in 0..w {
            let dx = (x as f32 - 64.0).abs();
            let fall = clampf(1.0 - dx / half, 0.0, 1.0).powf(1.5);
            let a = fall * (1.0 - v).powf(1.8) * 0.5;
            let idx = ((y * w + x) * 4) as usize;
            bytes[idx] = 140;
            bytes[idx + 1] = 220;
            bytes[idx + 2] = 255;
            bytes[idx + 3] = (a * 255.0) as u8;
        }
    }
    let t = Texture2D::from_rgba8(w, h, &bytes);
    t.set_filter(FilterMode::Linear);
    t
}

fn make_vignette() -> Texture2D {
    let s = 256u16;
    let mut bytes = vec![0u8; s as usize * s as usize * 4];
    for y in 0..s {
        for x in 0..s {
            let nx = (x as f32 - 128.0) / 128.0;
            let ny = (y as f32 - 128.0) / 128.0;
            let d = (nx * nx + ny * ny).sqrt() / std::f32::consts::SQRT_2;
            let a = smoothstep(0.42, 1.0, d) * 0.78;
            let idx = ((y * s + x) * 4) as usize;
            bytes[idx] = 1;
            bytes[idx + 1] = 4;
            bytes[idx + 2] = 10;
            bytes[idx + 3] = (a * 255.0) as u8;
        }
    }
    let t = Texture2D::from_rgba8(s, s, &bytes);
    t.set_filter(FilterMode::Linear);
    t
}
// src/render.rs — patch 4: append this function next to `make_vignette`
fn make_danger() -> Texture2D {
    let s = 192u16;
    let mut bytes = vec![0u8; s as usize * s as usize * 4];
    for y in 0..s {
        for x in 0..s {
            let nx = (x as f32 - 96.0) / 96.0;
            let ny = (y as f32 - 96.0) / 96.0;
            let d = (nx * nx + ny * ny).sqrt() / std::f32::consts::SQRT_2;
            let a = smoothstep(0.34, 1.0, d);
            let idx = ((y * s + x) * 4) as usize;
            bytes[idx] = 255;
            bytes[idx + 1] = 40;
            bytes[idx + 2] = 72;
            bytes[idx + 3] = (a * 255.0) as u8;
        }
    }
    let t = Texture2D::from_rgba8(s, s, &bytes);
    t.set_filter(FilterMode::Linear);
    t
}
