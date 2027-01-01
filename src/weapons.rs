// src/weapons.rs
use std::f32::consts::TAU;

use macroquad::prelude::*;

use crate::combat::{damage, BoltFx, Bullet, Mine, NovaFx};
use crate::content::{self, WEAPONS, W_BEAM, W_CHAIN, W_DARTS, W_LANCE, W_MINES, W_NOVA, W_ORBIT, W_SPARK, MAX_BULLETS};
use crate::enemy::Enemy;
use crate::player::{Player, Stats};
use crate::render::Renderer;
use crate::util::{clampf, dist2, hex, rand_f, unit, w2s};
use crate::world::World;

pub const MAX_MINES: usize = 40;
pub const MAX_NOVAS: usize = 24;
pub const MAX_BOLTS: usize = 24;

#[derive(Clone, Copy, Default)]
pub struct WeaponState {
    pub lvl: u8,
    pub cd: f32,
    pub ang: f32,
    pub dir: f32,
}

pub fn orbit_pos(center: Vec2, ang: f32, rad: f32, k: usize, n: usize) -> Vec2 {
    let a = ang + k as f32 * TAU / n as f32;
    center + vec2(a.cos(), a.sin()) * rad
}

fn nearest_skip(enemies: &[Enemy], p: Vec2, max_r: f32, skip: &[u32]) -> Option<usize> {
    let mut best = None;
    let mut bd = max_r * max_r;
    for (i, e) in enemies.iter().enumerate() {
        if e.dead || skip.contains(&e.id) {
            continue;
        }
        let d = dist2(e.pos, p);
        if d < bd {
            bd = d;
            best = Some(i);
        }
    }
    best
}

fn push_bullet(bullets: &mut Vec<Bullet>, pos: Vec2, dir: Vec2, speed: f32, dmg: f32, r: f32, life: f32, pierce: u8, color: u32, homing: f32, crit: f32, kb: f32) {
    if bullets.len() >= MAX_BULLETS {
        return;
    }
    bullets.push(Bullet {
        pos, vel: dir * speed, dmg, r, life, pierce, color, homing,
        retarget: 0.0, hits: Vec::new(), crit, kb,
    });
}

fn fire(id: usize, w: &WeaponState, p: &Player, st: &Stats, enemies: &mut [Enemy], bullets: &mut Vec<Bullet>, mines: &mut Vec<Mine>, novas: &mut Vec<NovaFx>, bolts: &mut Vec<BoltFx>, world: &mut World) -> f32 {
    let l = w.lvl as f32;
    let rate = st.rate_mul;
    match id {
        W_SPARK => {
            let Some(ti) = crate::enemy::nearest(enemies, p.pos, 980.0) else { return 0.12 };
            let base = unit(enemies[ti].pos - p.pos).y.atan2(unit(enemies[ti].pos - p.pos).x);
            let n = 1 + (w.lvl >= 3) as usize + (w.lvl >= 5) as usize;
            for i in 0..n {
                let a = base + (i as f32 - (n as f32 - 1.0) * 0.5) * 0.15;
                let dir = vec2(a.cos(), a.sin());
                push_bullet(bullets, p.pos + dir * content::PLAYER_RADIUS, dir, (540.0 + 26.0 * l) * st.proj_spd, (11.0 + 4.0 * l) * st.dmg_mul, 5.2, 1.25, st.pierce, WEAPONS[id].color, 0.0, st.crit, 90.0);
            }
            world.burst(p.pos, 2, WEAPONS[id].color, 60.0, 0.2, 2.2);
            0.62 * 0.88f32.powf(l - 1.0) * rate
        }
        W_NOVA => {
            if novas.len() < MAX_NOVAS {
                novas.push(NovaFx {
                    pos: p.pos, max_r: 110.0 + 26.0 * l, t: 0.0, dur: 0.46,
                    dmg: (16.0 + 8.0 * l) * st.dmg_mul, color: WEAPONS[id].color,
                    crit: st.crit, hits: Vec::new(),
                });
            }
            3.2 * 0.9f32.powf(l - 1.0) * rate
        }
        W_CHAIN => {
            let Some(first) = crate::enemy::nearest(enemies, p.pos, 300.0) else { return 0.15 };
            let mut seen: Vec<u32> = Vec::new();
            let mut pts = vec![p.pos];
            let mut cur = Some(first);
            let mut dmg = (14.0 + 6.0 * l) * st.dmg_mul;
            for _ in 0..(2 + w.lvl as usize) {
                let Some(ci) = cur else { break };
                seen.push(enemies[ci].id);
                pts.push(enemies[ci].pos);
                let from = enemies[ci].pos;
                damage(&mut enemies[ci], dmg, unit(from - p.pos), 60.0, world, st.crit);
                dmg *= 0.9;
                cur = nearest_skip(enemies, from, 205.0, &seen);
            }
            if bolts.len() < MAX_BOLTS {
                bolts.push(BoltFx { pts, t: 0.0, dur: 0.2 });
            }
            1.9 * 0.9f32.powf(l - 1.0) * rate
        }
        W_DARTS => {
            let n = 1 + (w.lvl / 2) as usize;
            for i in 0..n {
                let a = p.face + (i as f32 - (n as f32 - 1.0) * 0.5) * 0.5 + rand_f(-0.15, 0.15);
                let dir = vec2(a.cos(), a.sin());
                push_bullet(bullets, p.pos, dir, 330.0 * st.proj_spd, (10.0 + 5.0 * l) * st.dmg_mul, 4.6, 2.6, st.pierce, WEAPONS[id].color, 5.2, st.crit, 70.0);
            }
            1.5 * 0.88f32.powf(l - 1.0) * rate
        }
        W_MINES => {
            let n = 1 + (w.lvl >= 4) as usize;
            for _ in 0..n {
                if mines.len() >= MAX_MINES {
                    break;
                }
                mines.push(Mine {
                    pos: p.pos + vec2(rand_f(-30.0, 30.0), rand_f(-30.0, 30.0)),
                    t: 0.0, arm: 0.7, life: 10.0,
                    dmg: (30.0 + 14.0 * l) * st.dmg_mul, radius: 78.0 + 6.0 * l, crit: st.crit,
                });
            }
            2.6 * 0.9f32.powf(l - 1.0) * rate
        }
        W_LANCE => {
            let Some(ti) = crate::enemy::nearest(enemies, p.pos, 900.0) else { return 0.12 };
            let dir = unit(enemies[ti].pos - p.pos);
            push_bullet(bullets, p.pos + dir * content::PLAYER_RADIUS, dir, 700.0 * st.proj_spd, (26.0 + 10.0 * l) * st.dmg_mul, 7.0, 1.1, 2 + w.lvl + st.pierce, WEAPONS[id].color, 0.0, st.crit, 260.0);
            world.burst(p.pos, 4, WEAPONS[id].color, 90.0, 0.25, 3.0);
            1.35 * 0.9f32.powf(l - 1.0) * rate
        }
        _ => 1.0,
    }
}

pub fn update(p: &mut Player, enemies: &mut [Enemy], bullets: &mut Vec<Bullet>, mines: &mut Vec<Mine>, novas: &mut Vec<NovaFx>, bolts: &mut Vec<BoltFx>, world: &mut World, dt: f32) {
    if !p.alive {
        return;
    }
    let st = p.stats;
    for id in 0..content::WEAPON_COUNT {
        let mut w = p.weapons[id];
        if w.lvl == 0 {
            continue;
        }
        let l = w.lvl as f32;
        match id {
            W_ORBIT => {
                w.ang += (1.5 + 0.14 * l) * dt;
                let n = 1 + w.lvl as usize;
                let rad = 78.0 + 8.0 * l;
                let dmg = (8.0 + 4.0 * l) * st.dmg_mul;
                for k in 0..n {
                    let o = orbit_pos(p.pos, w.ang, rad, k, n);
                    for e in enemies.iter_mut() {
                        if e.dead || e.hit_cd > 0.0 {
                            continue;
                        }
                        if dist2(e.pos, o) < (e.radius + 10.0).powi(2) {
                            e.hit_cd = 0.42;
                            damage(e, dmg, unit(e.pos - p.pos), 150.0, world, st.crit);
                        }
                    }
                }
            }
            W_BEAM => {
                w.ang += (0.75 + 0.06 * l) * dt * w.dir;
                let n = 1 + (w.lvl >= 3) as usize + (w.lvl >= 5) as usize;
                let len = 300.0 + 40.0 * l;
                let tick = (26.0 + 12.0 * l) * st.dmg_mul * 0.14;
                for k in 0..n {
                    let a = w.ang + k as f32 * TAU / n as f32;
                    let dir = vec2(a.cos(), a.sin());
                    for e in enemies.iter_mut() {
                        if e.dead || e.beam_cd > 0.0 {
                            continue;
                        }
                        let rel = e.pos - p.pos;
                        let t = clampf(rel.dot(dir) / len, 0.0, 1.0);
                        let close = p.pos + dir * (t * len);
                        if dist2(e.pos, close) < (e.radius + 8.0).powi(2) {
                            e.beam_cd = 0.14;
                            damage(e, tick, dir, 20.0, world, st.crit);
                        }
                    }
                }
            }
            _ => {
                w.cd -= dt;
                if w.cd <= 0.0 {
                    w.cd = fire(id, &w, p, &st, enemies, bullets, mines, novas, bolts, world);
                }
            }
        }
        p.weapons[id] = w;
    }
}

pub fn draw(p: &Player, r: &mut Renderer, cam: Vec2, zoom: f32, _t: f32) {
    if !p.alive {
        return;
    }
    let ow = p.weapons[W_ORBIT];
    if ow.lvl > 0 {
        let n = 1 + ow.lvl as usize;
        let rad = 78.0 + 8.0 * ow.lvl as f32;
        for k in 0..n {
            let s = w2s(orbit_pos(p.pos, ow.ang, rad, k, n), cam, zoom);
            let pr = 9.0 * zoom;
            r.glow(s.x, s.y, pr * 2.2, content::OK, 0.5);
            draw_circle(s.x, s.y, pr, hex(content::OK, 0.4));
            draw_circle_lines(s.x, s.y, pr, 1.8, hex(0xc9ffe4, 0.9));
        }
    }
    let bw = p.weapons[W_BEAM];
    if bw.lvl > 0 {
        let n = 1 + (bw.lvl >= 3) as usize + (bw.lvl >= 5) as usize;
        let len = 300.0 + 40.0 * bw.lvl as f32;
        let s = w2s(p.pos, cam, zoom);
        for k in 0..n {
            let a = bw.ang + k as f32 * TAU / n as f32;
            let e = w2s(p.pos + vec2(a.cos(), a.sin()) * len, cam, zoom);
            draw_line(s.x, s.y, e.x, e.y, 12.0 * zoom, hex(content::MAGENTA, 0.28));
            draw_line(s.x, s.y, e.x, e.y, 2.6 * zoom, hex(0xffffff, 0.6));
            r.glow(e.x, e.y, 16.0 * zoom, content::MAGENTA, 0.35);
        }
    }
}
