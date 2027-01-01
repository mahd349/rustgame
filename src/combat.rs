// src/combat.rs
use std::f32::consts::TAU;

use macroquad::prelude::*;

use crate::content::{self, Starter, ENEMIES, PLAYER_RADIUS, SPECIES};
use crate::enemy::{self, Enemy};
use crate::player::Player;
use crate::render::Renderer;
use crate::spatial::Spatial;
use crate::util::{clampf, dist2, hex, rand_f, turn_to, unit, w2s};
use crate::world::World;

pub struct Bullet {
    pub pos: Vec2,
    pub vel: Vec2,
    pub dmg: f32,
    pub r: f32,
    pub life: f32,
    pub pierce: u8,
    pub color: u32,
    pub homing: f32,
    pub retarget: f32,
    pub hits: Vec<u32>,
}

pub struct EBullet {
    pub pos: Vec2,
    pub vel: Vec2,
    pub dmg: f32,
    pub r: f32,
    pub life: f32,
    pub color: u32,
}

pub struct Blast {
    pub pos: Vec2,
    pub r: f32,
    pub t: f32,
    pub delay: f32,
    pub dmg: f32,
    pub color: u32,
}

pub struct SpawnReq {
    pub kind: usize,
    pub pos: Vec2,
    pub elite: bool,
}

pub struct Events {
    pub shots: Vec<EBullet>,
    pub spawns: Vec<SpawnReq>,
    pub blasts: Vec<Blast>,
    pub shake: f32,
}

impl Events {
    pub fn new() -> Self {
        Self { shots: Vec::new(), spawns: Vec::new(), blasts: Vec::new(), shake: 0.0 }
    }

    pub fn clear(&mut self) {
        self.shots.clear();
        self.spawns.clear();
        self.blasts.clear();
        self.shake = 0.0;
    }
}

pub fn damage(e: &mut Enemy, dmg: f32, dir: Vec2, kb: f32, world: &mut World) {
    if e.dead {
        return;
    }
    let def = &ENEMIES[e.kind];
    e.hp -= (dmg * (1.0 - def.armor)).max(1.0);
    e.flash = 0.14;
    e.vel += dir * kb * def.kb;
    world.burst(e.pos, 3, def.color, 90.0, 0.22, 2.6);
    if e.hp <= 0.0 {
        e.dead = true;
    }
}

pub fn starter_fire(p: &mut Player, enemies: &[Enemy], bullets: &mut Vec<Bullet>, world: &mut World, dt: f32) {
    if !p.alive {
        return;
    }
    p.atk_cd -= dt;
    if p.atk_cd > 0.0 || bullets.len() > 140 {
        return;
    }
    let def = &SPECIES[p.species];
    match def.starter {
        Starter::Orbit => {
            p.atk_cd = def.starter_cd;
        }
        Starter::Bolt => match enemy::nearest(enemies, p.pos, 950.0) {
            None => p.atk_cd = 0.12,
            Some(i) => {
                let dir = unit(enemies[i].pos - p.pos);
                bullets.push(Bullet {
                    pos: p.pos + dir * PLAYER_RADIUS,
                    vel: dir * 560.0,
                    dmg: def.starter_dmg,
                    r: 5.2,
                    life: 1.3,
                    pierce: 0,
                    color: def.color,
                    homing: 0.0,
                    retarget: 0.0,
                    hits: Vec::new(),
                });
                p.atk_cd = def.starter_cd;
                world.burst(p.pos + dir * PLAYER_RADIUS, 2, def.color, 60.0, 0.2, 2.2);
            }
        },
        Starter::Darts => {
            for k in 0..2 {
                let a = p.face + (k as f32 - 0.5) * 0.5 + rand_f(-0.12, 0.12);
                let dir = vec2(a.cos(), a.sin());
                bullets.push(Bullet {
                    pos: p.pos,
                    vel: dir * 330.0,
                    dmg: def.starter_dmg,
                    r: 4.6,
                    life: 2.6,
                    pierce: 0,
                    color: def.color,
                    homing: 5.2,
                    retarget: 0.0,
                    hits: Vec::new(),
                });
            }
            p.atk_cd = def.starter_cd;
        }
    }
}

pub fn orbit_pos(p: &Player, k: usize) -> Vec2 {
    let a = p.orbit_ang + k as f32 * TAU / 3.0;
    p.pos + vec2(a.cos(), a.sin()) * 78.0
}

pub fn orbit_hits(p: &Player, enemies: &mut [Enemy], world: &mut World) {
    let def = &SPECIES[p.species];
    if !p.alive || def.starter != Starter::Orbit {
        return;
    }
    for k in 0..3 {
        let o = orbit_pos(p, k);
        for e in enemies.iter_mut() {
            if e.dead || e.hit_cd > 0.0 {
                continue;
            }
            if dist2(e.pos, o) < (e.radius + 11.0).powi(2) {
                e.hit_cd = 0.42;
                damage(e, def.starter_dmg, unit(e.pos - p.pos), 150.0, world);
            }
        }
    }
}

pub fn dash_hits(p: &Player, enemies: &mut [Enemy], world: &mut World) {
    if !p.alive || p.dash_t <= 0.0 {
        return;
    }
    for e in enemies.iter_mut() {
        if e.dead || e.hit_cd > 0.0 {
            continue;
        }
        if dist2(e.pos, p.pos) < (e.radius + PLAYER_RADIUS + 6.0).powi(2) {
            e.hit_cd = 0.4;
            damage(e, content::DASH_DAMAGE, unit(e.pos - p.pos), 240.0, world);
        }
    }
}

pub fn update_bullets(
    bullets: &mut Vec<Bullet>,
    enemies: &mut [Enemy],
    grid: &Spatial,
    world: &mut World,
    dt: f32,
    nb: &mut Vec<usize>,
) {
    let mut i = 0;
    while i < bullets.len() {
        let b = &mut bullets[i];
        b.life -= dt;
        if b.homing > 0.0 {
            b.retarget -= dt;
            if b.retarget <= 0.0 {
                b.retarget = 0.16;
                if let Some(ti) = enemy::nearest(enemies, b.pos, 620.0) {
                    let want = (enemies[ti].pos - b.pos).y.atan2(enemies[ti].pos.x - b.pos.x);
                    let cur = b.vel.y.atan2(b.vel.x);
                    let na = turn_to(cur, want, b.homing * dt);
                    let sp = b.vel.length();
                    b.vel = vec2(na.cos(), na.sin()) * sp;
                }
            }
        }
        b.pos += b.vel * dt;
        let mut gone = b.life <= 0.0;
        if !gone {
            // Grid is built at step start; the margin covers one step of enemy motion.
            grid.query(b.pos, b.r + 34.0, nb);
            for &j in nb.iter() {
                if j >= enemies.len() {
                    continue;
                }
                let e = &mut enemies[j];
                if e.dead || b.hits.contains(&e.id) {
                    continue;
                }
                if dist2(e.pos, b.pos) < (e.radius + b.r).powi(2) {
                    b.hits.push(e.id);
                    damage(e, b.dmg, unit(b.vel), 110.0, world);
                    world.burst(b.pos, 4, b.color, 110.0, 0.28, 3.0);
                    if b.pierce > 0 {
                        b.pierce -= 1;
                    } else {
                        gone = true;
                    }
                    break;
                }
            }
        }
        if gone {
            bullets.swap_remove(i);
        } else {
            i += 1;
        }
    }
}

pub fn update_ebullets(list: &mut Vec<EBullet>, p: &mut Player, world: &mut World, dt: f32) {
    let mut i = 0;
    while i < list.len() {
        let b = &mut list[i];
        b.life -= dt;
        b.pos += b.vel * dt;
        let mut gone = b.life <= 0.0;
        if !gone && p.alive && dist2(p.pos, b.pos) < (PLAYER_RADIUS + b.r).powi(2) {
            p.take_damage(b.dmg, world);
            gone = true;
        }
        if gone {
            world.burst(b.pos, 5, b.color, 120.0, 0.3, 3.4);
            list.swap_remove(i);
        } else {
            i += 1;
        }
    }
}

pub fn update_blasts(list: &mut Vec<Blast>, p: &mut Player, world: &mut World, ev_shake: &mut f32, dt: f32) {
    let mut i = 0;
    while i < list.len() {
        let b = &mut list[i];
        b.t += dt;
        if b.t >= b.delay {
            world.burst(b.pos, 24, b.color, 260.0, 0.65, 6.0);
            *ev_shake += 8.0;
            if p.alive && dist2(p.pos, b.pos) < b.r * b.r {
                p.take_damage(b.dmg, world);
            }
            list.swap_remove(i);
        } else {
            i += 1;
        }
    }
}

pub fn draw_bullets(list: &[Bullet], r: &mut Renderer, cam: Vec2, zoom: f32) {
    for b in list {
        let s = w2s(b.pos, cam, zoom);
        let rad = b.r * zoom;
        r.glow(s.x, s.y, rad * 2.8, b.color, 0.6);
        let a = b.vel.y.atan2(b.vel.x);
        let dir = vec2(a.cos(), a.sin());
        let side = vec2(-dir.y, dir.x);
        let nose = s + dir * rad * 1.7;
        let tail = s - dir * rad * 1.7;
        draw_triangle(nose, tail + side * rad * 0.7, tail - side * rad * 0.7, hex(b.color, 0.95));
        draw_circle(s.x + dir.x * rad * 0.4, s.y + dir.y * rad * 0.4, rad * 0.42, hex(0xffffff, 0.9));
    }
}

pub fn draw_ebullets(list: &[EBullet], r: &mut Renderer, cam: Vec2, zoom: f32) {
    for b in list {
        let s = w2s(b.pos, cam, zoom);
        let rad = b.r * zoom;
        r.glow(s.x, s.y, rad * 2.6, b.color, 0.55);
        draw_circle(s.x, s.y, rad, hex(b.color, 0.95));
        draw_circle(s.x, s.y, rad * 0.42, hex(0xffffff, 0.85));
    }
}

pub fn draw_blasts(list: &[Blast], r: &mut Renderer, cam: Vec2, zoom: f32) {
    for b in list {
        let s = w2s(b.pos, cam, zoom);
        let k = clampf(b.t / b.delay, 0.0, 1.0);
        let rad = b.r * zoom;
        draw_circle_lines(s.x, s.y, rad, 2.4, hex(b.color, 0.35 + k * 0.5));
        draw_circle(s.x, s.y, rad * k, hex(b.color, 0.09 + k * 0.16));
        r.glow(s.x, s.y, rad * 0.6, b.color, 0.12 + k * 0.2);
    }
}

pub fn draw_orbit(p: &Player, r: &mut Renderer, cam: Vec2, zoom: f32) {
    if SPECIES[p.species].starter != Starter::Orbit {
        return;
    }
    for k in 0..3 {
        let s = w2s(orbit_pos(p, k), cam, zoom);
        let rad = 9.0 * zoom;
        r.glow(s.x, s.y, rad * 2.2, content::OK, 0.5);
        draw_circle(s.x, s.y, rad, hex(content::OK, 0.4));
        draw_circle_lines(s.x, s.y, rad, 1.8, hex(0xc9ffe4, 0.9));
    }
}
