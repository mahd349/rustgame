// src/player.rs
use std::collections::VecDeque;
use std::f32::consts::TAU;

use macroquad::prelude::*;

use crate::content::{self, NEST_COUNT, N_BLINK, N_CURRENT, N_FORTUNE, N_FURY, N_HULL, N_LURE,
    P_ARMOR, P_CRIT, P_DASH, P_GREED, P_HASTE, P_MAGNET, P_MIGHT, P_PIERCE, P_REGEN, P_SWIFT, P_THORNS, P_VITAL, SPECIES};
use crate::render::Renderer;
use crate::util::{clampf, damp, hex, rand_f, unit, w2s};
use crate::weapons::WeaponState;
use crate::world::World;
use crate::FrameInput;

struct TrailPoint {
    p: Vec2,
    life: f32,
}

#[derive(Clone, Copy)]
pub struct Stats {
    pub dmg_mul: f32,
    pub rate_mul: f32,
    pub speed: f32,
    pub regen: f32,
    pub magnet: f32,
    pub crit: f32,
    pub armor: f32,
    pub dash_cd: f32,
    pub dash_dmg: f32,
    pub pierce: u8,
    pub proj_spd: f32,
    pub greed: f32,
    pub thorns: u8,
}

impl Default for Stats {
    fn default() -> Self {
        Self {
            dmg_mul: 1.0, rate_mul: 1.0, speed: 236.0, regen: 0.0, magnet: 96.0,
            crit: 0.0, armor: 0.0, dash_cd: 1.7, dash_dmg: 0.0, pierce: 0,
            proj_spd: 1.0, greed: 0.0, thorns: 0,
        }
    }
}

pub fn xp_need(level: u32) -> f32 {
    let l = level as f32;
    (6.0 + l * 4.6 + l.powf(1.62)).round()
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
    pub species: usize,
    pub weapons: [WeaponState; content::WEAPON_COUNT],
    pub passives: [u8; content::PASSIVE_COUNT],
    pub nest: [u8; NEST_COUNT],
    pub potions: [u8; 3],
    pub relics: u32,
    pub rage_t: f32,
    pub ward_t: f32,
    pub slow_t: f32,
    pub stats: Stats,
    pub level: u32,
    pub xp: f32,
    pub need: f32,
    pub polish: u32,
    pub bonus_hp: f32,
    pub shield: u32,
    pub thorns_pending: bool,
    trail: VecDeque<TrailPoint>,
}

impl Player {
    pub fn new(species: usize, pos: Vec2, nest: [u8; NEST_COUNT]) -> Self {
        let def = &SPECIES[species];
        let mut weapons = [WeaponState::default(); content::WEAPON_COUNT];
        weapons[def.weapon_id] = WeaponState {
            lvl: 1,
            cd: 0.3,
            ang: rand_f(0.0, TAU),
            dir: if rand_f(0.0, 1.0) < 0.5 { 1.0 } else { -1.0 },
        };
        let mut p = Self {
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
            species,
            weapons,
            passives: [0; content::PASSIVE_COUNT],
            nest,
            potions: [1, 0, 0],
            relics: 0,
            rage_t: 0.0,
            ward_t: 0.0,
            slow_t: 0.0,
            stats: Stats::default(),
            level: 1,
            xp: 0.0,
            need: xp_need(1),
            polish: 0,
            bonus_hp: 0.0,
            shield: 0,
            thorns_pending: false,
            trail: VecDeque::new(),
        };
        p.recalc();
        p.hp = p.max_hp;
        p
    }

    pub fn weapon_count(&self) -> usize {
        self.weapons.iter().filter(|w| w.lvl > 0).count()
    }

    pub fn passive_count(&self) -> usize {
        self.passives.iter().filter(|&&l| l > 0).count()
    }

    pub fn recalc(&mut self) {
        let def = &SPECIES[self.species];
        let lv = |id: usize| self.passives[id] as f32;
        let nv = |id: usize| self.nest[id] as f32;
        let prev = self.max_hp;
        let rage = if self.rage_t > 0.0 { 1.4 } else { 1.0 };
        self.stats = Stats {
            dmg_mul: (1.0 + 0.12 * lv(P_MIGHT) + 0.05 * nv(N_FURY))
                * (1.0 + 0.06 * self.polish as f32)
                * (1.0 + content::RELIC_DMG * self.relics as f32)
                * rage,
            rate_mul: 1.0 / (1.0 + 0.09 * lv(P_HASTE)),
            speed: def.speed * (1.0 + 0.07 * lv(P_SWIFT) + 0.04 * nv(N_CURRENT))
                * if self.rage_t > 0.0 { 1.15 } else { 1.0 },
            regen: 0.55 * lv(P_REGEN),
            magnet: def.magnet * (1.0 + 0.28 * lv(P_MAGNET) + 0.14 * nv(N_LURE)),
            crit: (def.crit + 0.07 * lv(P_CRIT)).min(0.8),
            armor: clampf(1.0 - (1.0 - def.armor) * (1.0 - 0.07 * lv(P_ARMOR)), 0.0, 0.66),
            dash_cd: def.dash_cd * 0.86f32.powf(lv(P_DASH)) * 0.93f32.powf(nv(N_BLINK)),
            dash_dmg: 22.0 * lv(P_DASH),
            pierce: self.passives[P_PIERCE],
            proj_spd: 1.0 + 0.08 * lv(P_PIERCE),
            greed: 0.18 * lv(P_GREED) + 0.09 * nv(N_FORTUNE),
            thorns: self.passives[P_THORNS],
        };
        self.max_hp = (def.hp + 22.0 * lv(P_VITAL) + 10.0 * nv(N_HULL)
            + content::RELIC_HP * self.relics as f32 + self.bonus_hp).round();
        if self.max_hp > prev {
            self.hp += self.max_hp - prev;
        }
        self.hp = self.hp.min(self.max_hp);
    }

    pub fn heal(&mut self, v: f32) {
        self.hp = (self.hp + v).min(self.max_hp);
    }

    pub fn add_xp(&mut self, v: f32) -> u32 {
        self.xp += v * (1.0 + self.stats.greed);
        let mut levels = 0;
        while self.xp >= self.need {
            self.xp -= self.need;
            self.level += 1;
            self.need = xp_need(self.level);
            levels += 1;
        }
        levels
    }

    pub fn take_damage(&mut self, dmg: f32, world: &mut World) -> bool {
        if !self.alive || self.inv > 0.0 || self.dash_t > 0.0 || dmg <= 0.0 {
            return false;
        }
        if self.shield > 0 {
            self.shield -= 1;
            self.inv = 0.8;
            world.burst(self.pos, 22, content::VIOLET, 180.0, 0.6, 5.0);
            if self.shield == 0 {
                self.ward_t = 0.0;
            }
            return false;
        }
        let d = (dmg * (1.0 - self.stats.armor)).max(1.0);
        self.hp -= d;
        self.inv = 0.62;
        self.hurt = 0.3;
        self.thorns_pending = self.stats.thorns > 0;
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
        self.slow_t = (self.slow_t - dt).max(0.0);
        if self.rage_t > 0.0 {
            self.rage_t -= dt;
            if self.rage_t <= 0.0 {
                self.rage_t = 0.0;
                self.recalc();
            } else if rand_f(0.0, 1.0) < dt * 12.0 {
                world.burst(self.pos, 1, content::MAGENTA, 40.0, 0.4, 2.6);
            }
        }
        if self.ward_t > 0.0 {
            self.ward_t -= dt;
            if self.ward_t <= 0.0 {
                self.ward_t = 0.0;
                self.shield = 0;
            }
        }
        if self.stats.regen > 0.0 && self.hp < self.max_hp {
            self.heal(self.stats.regen * dt);
        }
        let mut dashed = false;
        if input.dash && self.dash_cd <= 0.0 && self.dash_t <= 0.0 && self.alive {
            let d = match input.dash_target {
                Some(target) => unit(target - self.pos),
                None if input.axis.length() > 0.05 => unit(input.axis),
                None => vec2(self.face.cos(), self.face.sin()),
            };
            self.dash_dir = d;
            self.dash_t = 0.19;
            self.dash_cd = self.stats.dash_cd;
            self.inv = self.inv.max(0.26);
            world.burst(self.pos, 12, content::VIOLET, 150.0, 0.45, 4.0);
            dashed = true;
        }
        if self.dash_t > 0.0 {
            self.dash_t -= dt;
            self.pos += self.dash_dir * 760.0 * dt;
            world.burst(self.pos, 1, content::VIOLET, 30.0, 0.3, 3.0);
        } else {
            let slow = if self.slow_t > 0.0 { 0.6 } else { 1.0 };
            let target = input.axis * self.stats.speed * slow;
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
        if self.rage_t > 0.0 {
            draw_circle_lines(s.x, s.y, pr * 1.35, 2.0 * zoom, hex(content::MAGENTA, 0.4 + (t * 8.0).sin() * 0.2));
        }
        if self.shield > 0 {
            for k in 0..self.shield.min(3) {
                draw_circle_lines(s.x, s.y, pr * (1.6 + k as f32 * 0.16), 2.2 * zoom,
                    hex(content::VIOLET, 0.55 + (t * 6.0 + k as f32).sin() * 0.2));
            }
        }
        if self.slow_t > 0.0 {
            draw_circle_lines(s.x, s.y, pr * 2.1, 1.6, hex(content::LIME, 0.35));
        }
        if self.dash_cd > 0.0 {
            let k = 1.0 - self.dash_cd / self.stats.dash_cd;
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
