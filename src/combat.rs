// src/combat.rs
use macroquad::prelude::*;

use crate::content::{self, ENEMIES, CRIT_MULT, DASH_DAMAGE, PLAYER_RADIUS};
use crate::enemy::{self, Enemy};
use crate::player::Player;
use crate::render::Renderer;
use crate::spatial::Spatial;
use crate::util::{clampf, dist2, hex, rand_f, turn_to, unit, w2s};
use crate::weapons::{MAX_MINES, MAX_NOVAS};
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
    pub crit: f32,
    pub kb: f32,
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

pub struct NovaFx {
    pub pos: Vec2,
    pub max_r: f32,
    pub t: f32,
    pub dur: f32,
    pub dmg: f32,
    pub color: u32,
    pub crit: f32,
    pub hits: Vec<u32>,
}

pub struct Mine {
    pub pos: Vec2,
    pub t: f32,
    pub arm: f32,
    pub life: f32,
    pub dmg: f32,
    pub radius: f32,
    pub crit: f32,
}

pub struct BoltFx {
    pub pts: Vec<Vec2>,
    pub t: f32,
    pub dur: f32,
}

// src/combat.rs — replace the whole `damage` function
pub fn damage(e: &mut Enemy, dmg: f32, dir: Vec2, kb: f32, world: &mut World, crit_chance: f32) -> bool {
    if e.dead {
        return false;
    }
    let def = &ENEMIES[e.kind];
    let crit = rand_f(0.0, 1.0) < crit_chance;
    let d = (dmg * if crit { CRIT_MULT } else { 1.0 } * (1.0 - def.armor)).max(1.0);
    e.hp -= d;
    e.flash = 0.14;
    e.vel += dir * kb * def.kb;
    world.burst(e.pos, if crit { 7 } else { 3 }, if crit { content::AMBER } else { def.color }, if crit { 170.0 } else { 90.0 }, 0.24, 2.8);
    crate::fx::number(e.pos + vec2(rand_f(-6.0, 6.0), -e.radius - 6.0), d, crit);
    crate::audio::play(if crit { crate::audio::Sfx::Crit } else { crate::audio::Sfx::Hit });
    if crit {
        crate::fx::shake(1.6);
    }
    if e.hp <= 0.0 {
        e.dead = true;
    }
    crit
}

pub fn dash_hits(p: &Player, enemies: &mut [Enemy], world: &mut World) {
    if !p.alive || p.dash_t <= 0.0 {
        return;
    }
    let dmg = (DASH_DAMAGE + p.stats.dash_dmg) * p.stats.dmg_mul;
    for e in enemies.iter_mut() {
        if e.dead || e.hit_cd > 0.0 {
            continue;
        }
        if dist2(e.pos, p.pos) < (e.radius + PLAYER_RADIUS + 6.0).powi(2) {
            e.hit_cd = 0.4;
            damage(e, dmg, unit(e.pos - p.pos), 240.0, world, p.stats.crit);
        }
    }
}

pub fn update_bullets(bullets: &mut Vec<Bullet>, enemies: &mut [Enemy], grid: &Spatial, world: &mut World, dt: f32, nb: &mut Vec<usize>) {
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
                    damage(e, b.dmg, unit(b.vel), b.kb, world, b.crit);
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
            world.burst(b.pos, 3, b.color, 90.0, 0.25, 2.6);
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
            crate::audio::play(crate::audio::Sfx::Boom);
            if p.alive && dist2(p.pos, b.pos) < b.r * b.r {
                p.take_damage(b.dmg, world);
            }
            list.swap_remove(i);
        } else {
            i += 1;
        }
    }
}

pub fn update_novas(list: &mut Vec<NovaFx>, enemies: &mut [Enemy], world: &mut World, dt: f32) {
    let mut i = 0;
    while i < list.len() {
        let n = &mut list[i];
        n.t += dt;
        let k = clampf(n.t / n.dur, 0.0, 1.0);
        let r = n.max_r * (1.0 - (1.0 - k).powf(2.2));
        for e in enemies.iter_mut() {
            if e.dead || n.hits.contains(&e.id) {
                continue;
            }
            if dist2(e.pos, n.pos) < (r + e.radius).powi(2) {
                n.hits.push(e.id);
                damage(e, n.dmg, unit(e.pos - n.pos), 200.0, world, n.crit);
            }
        }
        if n.t >= n.dur {
            list.swap_remove(i);
        } else {
            i += 1;
        }
    }
}

pub fn update_mines(list: &mut Vec<Mine>, enemies: &[Enemy], novas: &mut Vec<NovaFx>, world: &mut World, ev: &mut Events, dt: f32) {
    let mut i = 0;
    while i < list.len() {
        let m = &mut list[i];
        m.t += dt;
        m.life -= dt;
        let mut boom = m.life <= 0.0;
        if !boom && m.t >= m.arm {
            for e in enemies {
                if !e.dead && dist2(e.pos, m.pos) < (e.radius + 26.0).powi(2) {
                    boom = true;
                    break;
                }
            }
        }
        if boom {
            if novas.len() < MAX_NOVAS {
                novas.push(NovaFx {
                    pos: m.pos, max_r: m.radius, t: 0.0, dur: 0.36,
                    dmg: m.dmg, color: content::LIME, crit: m.crit, hits: Vec::new(),
                });
            }
            world.burst(m.pos, 20, content::LIME, 220.0, 0.6, 5.0);
            ev.shake += 5.0;
        if def.boss {
            crate::audio::play(crate::audio::Sfx::Boom);
            crate::fx::hit_stop(0.14);
            crate::fx::flash(content::AMBER, 0.34);
        } else if e.elite {
            crate::audio::play(crate::audio::Sfx::EliteKill);
            crate::fx::hit_stop(0.045);
        } else {
            crate::audio::play(crate::audio::Sfx::Kill);
        }
            crate::audio::play(crate::audio::Sfx::Boom);
            list.swap_remove(i);
        } else {
            i += 1;
        }
    }
    let _ = MAX_MINES;
}

pub fn update_bolts(list: &mut Vec<BoltFx>, dt: f32) {
    let mut i = 0;
    while i < list.len() {
        list[i].t += dt;
        if list[i].t >= list[i].dur {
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

pub fn draw_novas(list: &[NovaFx], r: &mut Renderer, cam: Vec2, zoom: f32) {
    for n in list {
        let s = w2s(n.pos, cam, zoom);
        let k = clampf(n.t / n.dur, 0.0, 1.0);
        let rad = n.max_r * (1.0 - (1.0 - k).powf(2.2)) * zoom;
        draw_circle_lines(s.x, s.y, rad, 10.0 * (1.0 - k) + 2.0, hex(n.color, 0.75 * (1.0 - k)));
        draw_circle_lines(s.x, s.y, rad, 2.2, hex(0xffffff, 0.5 * (1.0 - k)));
        r.glow(s.x, s.y, rad * 0.5, n.color, 0.2 * (1.0 - k));
    }
}

pub fn draw_mines(list: &[Mine], r: &mut Renderer, cam: Vec2, zoom: f32, t: f32) {
    for m in list {
        let s = w2s(m.pos, cam, zoom);
        let armed = m.t >= m.arm;
        let col = if armed { content::LIME } else { 0x4a7a3a };
        let pu = 1.0 + (t * if armed { 9.0 } else { 4.0 }).sin() * 0.16;
        r.glow(s.x, s.y, 15.0 * zoom * pu, col, 0.5);
        let rad = 9.0 * zoom;
        let a = t * 0.8;
        let d = vec2(a.cos(), a.sin());
        let p1 = s + d * rad;
        let p2 = s + vec2(-d.y, d.x) * rad * 0.75;
        let p3 = s - d * rad;
        let p4 = s - vec2(-d.y, d.x) * rad * 0.75;
        draw_triangle(p1, p2, p3, hex(col, 0.85));
        draw_triangle(p1, p3, p4, hex(col, 0.85));
    }
}

pub fn draw_bolts(list: &[BoltFx], r: &mut Renderer, cam: Vec2, zoom: f32) {
    for b in list {
        let k = 1.0 - b.t / b.dur;
        for pair in b.pts.windows(2) {
            let a = w2s(pair[0], cam, zoom);
            let c = w2s(pair[1], cam, zoom);
            let mut prev = a;
            for s in 1..=4 {
                let f = s as f32 / 4.0;
                let jx = if s < 4 { rand_f(-9.0, 9.0) * zoom } else { 0.0 };
                let jy = if s < 4 { rand_f(-9.0, 9.0) * zoom } else { 0.0 };
                let p = vec2(a.x + (c.x - a.x) * f + jx, a.y + (c.y - a.y) * f + jy);
                draw_line(prev.x, prev.y, p.x, p.y, 3.2, hex(content::YELLOW, 0.9 * k));
                draw_line(prev.x, prev.y, p.x, p.y, 1.2, hex(0xffffff, 0.7 * k));
                prev = p;
            }
        }
        for p in &b.pts {
            let s = w2s(*p, cam, zoom);
            r.glow(s.x, s.y, 15.0 * zoom, content::YELLOW, 0.45 * k);
        }
    }
}
