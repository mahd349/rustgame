// src/player.rs
use std::collections::VecDeque;
use std::f32::consts::TAU;

use macroquad::prelude::*;

use crate::content::{self, SPECIES};
use crate::render::Renderer;
use crate::util::{damp, hex, rand_f, unit, w2s};
use crate::world::World;
use crate::FrameInput;

struct TrailPoint {
    p: Vec2,
    life: f32,
}

pub struct Player {
    pub pos: Vec2,
    pub vel: Vec2,
    pub face: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub dash_t: f32,
    pub dash_cd: f32,
    dash_dir: Vec2,
    pub inv: f32,
    pub hurt: f32,
    pub alive: bool,
    pub atk_cd: f32,
    pub orbit_ang: f32,
    trail: VecDeque<TrailPoint>,
    pub species: usize,
}

impl Player {
    pub fn new(species: usize, pos: Vec2) -> Self {
        let def = &SPECIES[species];
        Self {
            pos,
            vel: vec2(0.0, 0.0),
            face: -std::f32::consts::FRAC_PI_2,
            hp: def.hp,
            max_hp: def.hp,
            dash_t: 0.0,
            dash_cd: 0.0,
            dash_dir: vec2(1.0, 0.0),
            inv: 1.0,
            hurt: 0.0,
            alive: true,
            atk_cd: 0.3,
            orbit_ang: rand_f(0.0, TAU),
            trail: VecDeque::new(),
            species,
        }
    }

    pub fn heal(&mut self, v: f32) {
        self.hp = (self.hp + v).min(self.max_hp);
    }

    pub fn take_damage(&mut self, dmg: f32, world: &mut World) -> bool {
        if !self.alive || self.inv > 0.0 || self.dash_t > 0.0 {
            return false;
        }
        self.hp -= dmg.max(1.0);
        self.inv = 0.62;
        self.hurt = 0.3;
        world.burst(self.pos, 14, content::RED, 180.0, 0.55, 5.0);
        if self.hp <= 0.0 {
            self.hp = 0.0;
            self.alive = false;
            world.burst(self.pos, 60, content::CYAN, 330.0, 1.2, 8.0);
            return true;
        }
        false
    }

    pub fn update(&mut self, dt: f32, input: &FrameInput, world: &mut World) -> bool {
        self.inv = (self.inv - dt).max(0.0);
        self.hurt = (self.hurt - dt).max(0.0);
        self.dash_cd = (self.dash_cd - dt).max(0.0);
        self.orbit_ang += 1.6 * dt;
        let def = &SPECIES[self.species];
        let mut dashed = false;
        if input.dash && self.dash_cd <= 0.0 && self.dash_t <= 0.0 && self.alive {
            let d = match input.dash_target {
                Some(target) => unit(target - self.pos),
                None if input.axis.length() > 0.05 => unit(input.axis),
                None => vec2(self.face.cos(), self.face.sin()),
            };
            self.dash_dir = d;
            self.dash_t = 0.19;
            self.dash_cd = def.dash_cd;
            self.inv = self.inv.max(0.26);
            world.burst(self.pos, 12, content::VIOLET, 150.0, 0.45, 4.0);
            dashed = true;
        }
        if self.dash_t > 0.0 {
            self.dash_t -= dt;
            self.pos += self.dash_dir * 760.0 * dt;
            world.burst(self.pos, 1, content::VIOLET, 30.0, 0.3, 3.0);
        } else {
            let target = input.axis * def.speed;
            self.vel.x = damp(self.vel.x, target.x, 7.0, dt);
            self.vel.y = damp(self.vel.y, target.y, 7.0, dt);
            self.pos += self.vel * dt;
            if self.vel.length() > 140.0 && rand_f(0.0, 1.0) < dt * 6.0 {
                let back = self.pos - vec2(self.face.cos(), self.face.sin()) * 16.0;
                world.burst(back, 1, content::SLATE, 20.0, 0.7, 1.6);
            }
        }
        if input.axis.length() > 0.1 {
            self.face = input.axis.y.atan2(input.axis.x);
        }
        self.trail.push_front(TrailPoint { p: self.pos, life: 0.34 });
        if self.trail.len() > 16 {
            self.trail.pop_back();
        }
        for tp in self.trail.iter_mut() {
            tp.life -= dt;
        }
        while self.trail.back().map_or(false, |tp| tp.life <= 0.0) {
            self.trail.pop_back();
        }
        dashed
    }

    pub fn draw(&self, r: &mut Renderer, cam: Vec2, zoom: f32, t: f32) {
        let pr = content::PLAYER_RADIUS * zoom;
        let s = w2s(self.pos, cam, zoom);
        let blink = if self.inv > 0.0 { 0.6 + 0.4 * (t * 30.0).sin().abs() } else { 1.0 };
        let n = self.trail.len().max(1);
        for (i, tp) in self.trail.iter().enumerate() {
            let k = 1.0 - i as f32 / n as f32;
            let p = w2s(tp.p, cam, zoom);
            r.glow(p.x, p.y, pr * (0.3 + 0.7 * k), content::TEAL, 0.14 * k * (tp.life / 0.34).max(0.0));
        }
        for i in 0..6 {
            let a = self.face + std::f32::consts::PI + (i as f32 - 2.5) * 0.28;
            let mut px = s.x + a.cos() * pr * 0.5;
            let mut py = s.y + a.sin() * pr * 0.5;
            for seg in 1..=4 {
                let f = seg as f32 / 4.0;
                let wob = (t * 7.0 + i as f32 * 1.1 + f * 4.0).sin() * 7.0 * zoom * f;
                let len = pr * 2.2 * f;
                let nx = s.x + a.cos() * (pr * 0.5 + len) + (a + std::f32::consts::FRAC_PI_2).cos() * wob;
                let ny = s.y + a.sin() * (pr * 0.5 + len) + (a + std::f32::consts::FRAC_PI_2).sin() * wob;
                draw_line(px, py, nx, ny, 2.0 * zoom, hex(content::CYAN, 0.5 * blink));
                px = nx;
                py = ny;
            }
        }
        let pu = 1.0 + (t * 4.2).sin() * 0.07;
        let accent = SPECIES[self.species].color;
        r.glow(s.x, s.y, pr * 3.4, accent, 0.4 * blink);
        draw_circle(s.x, s.y, pr * pu, hex(0x0a6c86, 0.55 * blink));
        draw_circle(s.x, s.y, pr * 0.72 * pu, hex(accent, 0.5 * blink));
        draw_circle(s.x - pr * 0.22, s.y - pr * 0.24, pr * 0.26, hex(0xffffff, 0.9 * blink));
        let ring = if self.hurt > 0.0 { 0xffffff } else { 0x7ef9ff };
        draw_circle_lines(s.x, s.y, pr * pu, 2.0 * zoom, hex(ring, 0.9 * blink));
        if self.dash_cd > 0.0 {
            let def = &SPECIES[self.species];
            let k = 1.0 - self.dash_cd / def.dash_cd;
            let start = -std::f32::consts::FRAC_PI_2;
            let segs = 20;
            let mut prev: Option<Vec2> = None;
            for i in 0..=segs {
                let a = start + TAU * k * i as f32 / segs as f32;
                let p = vec2(s.x + a.cos() * pr * 1.95, s.y + a.sin() * pr * 1.95);
                if let Some(q) = prev {
                    draw_line(q.x, q.y, p.x, p.y, 2.4 * zoom, hex(content::VIOLET, 0.55));
                }
                prev = Some(p);
            }
        }
    }
}
