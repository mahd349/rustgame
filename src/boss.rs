// src/boss.rs
use std::f32::consts::TAU;

use macroquad::prelude::*;

use crate::combat::{Blast, EBullet, Events, SpawnReq};
use crate::content::{self, ENEMIES, B_HYDRA, B_LEVIATHAN, B_MATRON, B_TYRANT, B_WARDEN, E_DRIFTER, E_DARTER, E_SPITTER, E_MINI};
use crate::enemy::Enemy;
use crate::render::Renderer;
use crate::util::{clampf, hex, rand_f, unit, w2s};

pub const P_CHARGE: u8 = 0;
pub const P_RADIAL: u8 = 1;
pub const P_SUMMON: u8 = 2;
pub const P_SPIRAL: u8 = 3;
pub const P_ROOTS: u8 = 4;
pub const P_SWEEP: u8 = 5;
pub const P_SHOTGUN: u8 = 6;
pub const P_VENTS: u8 = 7;
pub const P_ORBS: u8 = 8;
pub const P_SLAM: u8 = 9;

pub const ST_APPROACH: u8 = 0;
pub const ST_TELEGRAPH: u8 = 1;
pub const ST_EXECUTE: u8 = 2;
pub const ST_RECOVER: u8 = 3;

pub fn phase_of(e: &Enemy) -> u8 {
    let r = e.hp / e.max_hp.max(1.0);
    if r > 0.66 {
        1
    } else if r > 0.33 {
        2
    } else {
        3
    }
}

fn patterns(kind: usize, phase: u8) -> &'static [u8] {
    match kind {
        B_WARDEN => {
            if phase >= 2 {
                &[P_CHARGE, P_RADIAL, P_CHARGE]
            } else {
                &[P_CHARGE, P_RADIAL]
            }
        }
        B_MATRON => {
            if phase >= 3 {
                &[P_SUMMON, P_SPIRAL, P_ROOTS, P_SLAM]
            } else if phase == 2 {
                &[P_SUMMON, P_SPIRAL, P_ROOTS]
            } else {
                &[P_SUMMON, P_SPIRAL]
            }
        }
        B_TYRANT => {
            if phase >= 3 {
                &[P_SWEEP, P_SHOTGUN, P_CHARGE, P_RADIAL]
            } else if phase == 2 {
                &[P_SWEEP, P_SHOTGUN, P_CHARGE]
            } else {
                &[P_SHOTGUN, P_SWEEP]
            }
        }
        B_HYDRA => {
            if phase >= 3 {
                &[P_VENTS, P_ORBS, P_SPIRAL, P_SLAM]
            } else if phase == 2 {
                &[P_VENTS, P_ORBS, P_SPIRAL]
            } else {
                &[P_VENTS, P_ORBS]
            }
        }
        _ => {
            if phase >= 3 {
                &[P_CHARGE, P_SWEEP, P_RADIAL, P_SUMMON, P_SLAM, P_SHOTGUN]
            } else if phase == 2 {
                &[P_CHARGE, P_RADIAL, P_SUMMON, P_SWEEP]
            } else {
                &[P_CHARGE, P_RADIAL, P_SUMMON]
            }
        }
    }
}

fn shot(ev: &mut Events, pos: Vec2, ang: f32, speed: f32, dmg: f32, r: f32, life: f32, color: u32) {
    if ev.shots.len() >= 220 {
        return;
    }
    let d = vec2(ang.cos(), ang.sin());
    ev.shots.push(EBullet { pos: pos + d * 12.0, vel: d * speed, dmg, r, life, color });
}

fn blast(ev: &mut Events, pos: Vec2, r: f32, delay: f32, dmg: f32, color: u32) {
    if ev.blasts.len() >= 40 {
        return;
    }
    ev.blasts.push(Blast { pos, r, t: 0.0, delay, dmg, color });
}

/// Boss movement, telegraphs and attacks. Called on the mutable enemy after the flock pass.
pub fn update(e: &mut Enemy, player: Vec2, alive: bool, dt: f32, ev: &mut Events) {
    let def = &ENEMIES[e.kind];
    let ph = phase_of(e);
    if ph != e.phase {
        e.phase = ph;
        ev.shake += 12.0;
        ev.blasts.push(Blast { pos: e.pos, r: 150.0, t: 0.0, delay: 0.35, dmg: 0.0, color: def.color });
    }
    let haste = match ph {
        3 => 0.7,
        2 => 0.85,
        _ => 1.0,
    };
    let to = player - e.pos;
    let d = to.length().max(0.001);
    let u = to / d;
    e.timer -= dt;
    e.beam_tick -= dt;
    e.burst_t -= dt;
    e.scale += ((if e.state == ST_TELEGRAPH { 1.14 } else { 1.0 }) - e.scale) * (1.0 - (-7.0 * dt).exp());

    match e.state {
        ST_TELEGRAPH => {
            e.vel *= 0.86f32.powf(dt * 30.0);
            e.pos += e.vel * dt;
            if e.timer <= 0.0 {
                e.state = ST_EXECUTE;
                e.burst = 0;
                e.burst_t = 0.0;
                match e.sub {
                    P_CHARGE => {
                        e.timer = 0.75;
                        e.charge = e.aim;
                        ev.shake += 5.0;
                    }
                    P_RADIAL => {
                        e.timer = 0.35;
                        let n = 14 + ph as usize * 6 + (e.kind - content::B_WARDEN) * 2;
                        for k in 0..n {
                            let a = k as f32 / n as f32 * TAU + e.seed;
                            shot(ev, e.pos, a, 200.0 + ph as f32 * 26.0, e.dmg * 0.55, 7.0, 4.5, def.color);
                        }
                        ev.shake += 7.0;
                    }
                    P_SUMMON => {
                        e.timer = 0.5;
                        let pool: [usize; 4] = [E_DRIFTER, E_DARTER, E_SPITTER, E_MINI];
                        let n = 2 + ph as usize;
                        for k in 0..n {
                            let a = rand_f(0.0, TAU);
                            ev.spawns.push(SpawnReq {
                                kind: pool[(k + e.kind) % pool.len()],
                                pos: e.pos + vec2(a.cos(), a.sin()) * 120.0,
                                elite: ph >= 3 && k == 0,
                            });
                        }
                    }
                    P_SPIRAL => {
                        e.timer = 2.2 * haste;
                        e.beam_ang = e.seed;
                    }
                    P_ROOTS => {
                        e.timer = 1.1;
                        for k in 0..3 {
                            let off = vec2(rand_f(-120.0, 120.0), rand_f(-120.0, 120.0));
                            blast(ev, player + off, 92.0, 0.7 + k as f32 * 0.22, e.dmg * 0.7, def.color);
                        }
                    }
                    P_SWEEP => {
                        e.timer = 2.4 * haste;
                        e.beam_ang = u.y.atan2(u.x) - 1.1;
                        e.beam_dir = if rand_f(0.0, 1.0) < 0.5 { 1.0 } else { -1.0 };
                        e.beam_t = 1.0;
                    }
                    P_SHOTGUN => {
                        e.timer = 1.0;
                        e.burst = 3;
                        e.burst_t = 0.0;
                    }
                    P_VENTS => {
                        e.timer = 1.6;
                        e.burst = 5 + ph as u8;
                        e.burst_t = 0.0;
                    }
                    P_ORBS => {
                        e.timer = 0.6;
                        for k in 0..3 {
                            let a = u.y.atan2(u.x) + (k as f32 - 1.0) * 0.4;
                            shot(ev, e.pos, a, 130.0, e.dmg * 0.8, 13.0, 6.0, def.color);
                        }
                        ev.shake += 4.0;
                    }
                    P_SLAM => {
                        e.timer = 0.5;
                        blast(ev, e.pos, 340.0, 0.85, e.dmg * 1.1, def.color);
                        ev.shake += 14.0;
                    }
                    _ => e.timer = 0.4,
                }
            }
        }
        ST_EXECUTE => {
            match e.sub {
                P_CHARGE => {
                    e.vel = e.charge * (560.0 + ph as f32 * 70.0);
                    e.pos += e.vel * dt;
                    e.face = e.charge.y.atan2(e.charge.x);
                }
                P_SPIRAL => {
                    e.vel *= 0.9f32.powf(dt * 30.0);
                    e.pos += e.vel * dt;
                    e.beam_ang += dt * 3.4;
                    if e.burst_t <= 0.0 {
                        e.burst_t = 0.1;
                        let arms = 2 + (ph >= 2) as usize;
                        for k in 0..arms {
                            let a = e.beam_ang + k as f32 * TAU / arms as f32;
                            shot(ev, e.pos, a, 190.0, e.dmg * 0.45, 6.0, 5.0, def.color);
                        }
                    }
                }
                P_SWEEP => {
                    e.vel *= 0.9f32.powf(dt * 30.0);
                    e.pos += e.vel * dt;
                    e.beam_ang += dt * 1.15 * e.beam_dir;
                }
                P_SHOTGUN => {
                    e.vel = u * e.speed * 0.4;
                    e.pos += e.vel * dt;
                    if e.burst > 0 && e.burst_t <= 0.0 {
                        e.burst -= 1;
                        e.burst_t = 0.3;
                        let base = u.y.atan2(u.x);
                        for k in 0..7 {
                            let a = base + (k as f32 - 3.0) * 0.16;
                            shot(ev, e.pos, a, 300.0, e.dmg * 0.4, 5.5, 3.0, def.color);
                        }
                    }
                }
                P_VENTS => {
                    e.vel = u * e.speed * 0.5;
                    e.pos += e.vel * dt;
                    if e.burst > 0 && e.burst_t <= 0.0 {
                        e.burst -= 1;
                        e.burst_t = 0.24;
                        let off = vec2(rand_f(-260.0, 260.0), rand_f(-260.0, 260.0));
                        blast(ev, player + off, 84.0, 0.65, e.dmg * 0.6, def.color);
                    }
                }
                _ => {
                    e.vel *= 0.88f32.powf(dt * 30.0);
                    e.pos += e.vel * dt;
                }
            }
            if e.timer <= 0.0 {
                e.state = ST_RECOVER;
                e.timer = 0.85 * haste;
            }
        }
        ST_RECOVER => {
            e.vel *= 0.9f32.powf(dt * 30.0);
            e.pos += e.vel * dt;
            if e.timer <= 0.0 {
                e.state = ST_APPROACH;
                e.timer = 1.1 * haste;
            }
        }
        _ => {
            let want = 270.0;
            let dir = if d > want + 60.0 {
                u
            } else if d < want - 60.0 {
                -u
            } else {
                vec2(-u.y, u.x)
            };
            let target = dir * e.speed * (if ph == 3 { 1.2 } else { 1.0 });
            e.vel += (target - e.vel) * (1.0 - (-2.6 * dt).exp());
            e.pos += e.vel * dt;
            if e.vel.length() > 6.0 {
                e.face = e.vel.y.atan2(e.vel.x);
            }
            if e.timer <= 0.0 && alive {
                let list = patterns(e.kind, ph);
                e.sub = list[(rand_f(0.0, list.len() as f32) as usize).min(list.len() - 1)];
                e.state = ST_TELEGRAPH;
                e.aim = u;
                e.timer = match e.sub {
                    P_SLAM => 0.95,
                    P_SWEEP => 0.8,
                    P_CHARGE => 0.8,
                    _ => 0.6,
                } * haste;
            }
        }
    }
    if !alive {
        e.vel *= 0.94f32.powf(dt * 30.0);
    }
}

/// Sweep beam damage is resolved by the caller so the flock pass stays read-only.
pub fn beam_damage(e: &Enemy, player: Vec2) -> Option<f32> {
    if e.state != ST_EXECUTE || e.sub != P_SWEEP || e.beam_tick > 0.0 {
        return None;
    }
    let rel = player - e.pos;
    let d = rel.length();
    if d > 880.0 || d < 1.0 {
        return None;
    }
    let a = rel.y.atan2(rel.x);
    let mut diff = (a - e.beam_ang) % TAU;
    if diff > std::f32::consts::PI {
        diff -= TAU;
    }
    if diff < -std::f32::consts::PI {
        diff += TAU;
    }
    if diff.abs() < 0.14 {
        Some(e.dmg * 0.6)
    } else {
        None
    }
}

pub fn contact_mul(e: &Enemy) -> f32 {
    if e.state == ST_EXECUTE && e.sub == P_CHARGE {
        1.5
    } else {
        1.0
    }
}

pub fn draw(e: &Enemy, r: &mut Renderer, cam: Vec2, zoom: f32, t: f32) {
    let s = w2s(e.pos, cam, zoom);
    let def = &ENEMIES[e.kind];
    let rad = e.radius * zoom * e.scale;
    let col = def.color;
    let tele = e.state == ST_TELEGRAPH;
    let warn = if tele { 0.45 + (t * 16.0).sin().abs() * 0.4 } else { 0.0 };

    if tele && e.sub == P_CHARGE {
        let end = s + e.aim * 900.0 * zoom;
        draw_line(s.x, s.y, end.x, end.y, 26.0 * zoom, hex(content::RED, 0.1 + warn * 0.12));
        draw_line(s.x, s.y, end.x, end.y, 3.0, hex(content::RED, 0.35 + warn * 0.4));
    }
    if e.state == ST_EXECUTE && e.sub == P_SWEEP {
        let a = e.beam_ang;
        let dir = vec2(a.cos(), a.sin());
        let end = s + dir * 880.0 * zoom;
        let side = vec2(-dir.y, dir.x) * 110.0 * zoom;
        draw_triangle(s, end + side, end - side, hex(col, 0.16));
        draw_line(s.x, s.y, end.x, end.y, 9.0 * zoom, hex(col, 0.5));
        draw_line(s.x, s.y, end.x, end.y, 2.4, hex(0xffffff, 0.75));
        r.glow(end.x, end.y, 40.0 * zoom, col, 0.3);
    }
    if tele {
        draw_circle_lines(s.x, s.y, rad * 1.5, 3.0, hex(content::RED, warn));
    }

    r.glow(s.x, s.y, rad * 2.6, col, 0.34 + e.phase as f32 * 0.06);

    let arms = match e.kind {
        B_HYDRA => 3,
        B_LEVIATHAN => 9,
        _ => 6,
    };
    for k in 0..arms {
        let a = k as f32 / arms as f32 * TAU + t * 0.35 + e.seed;
        let base = s + vec2(a.cos(), a.sin()) * rad * 0.8;
        let mid = s + vec2(a.cos(), a.sin()) * rad * 1.5
            + vec2((t * 2.0 + k as f32).sin(), (t * 2.0 + k as f32).cos()) * 18.0 * zoom;
        let tip = s + vec2(a.cos(), a.sin()) * rad * 2.1
            + vec2((t * 2.4 + k as f32).sin(), (t * 2.4 + k as f32).cos()) * 30.0 * zoom;
        draw_line(base.x, base.y, mid.x, mid.y, 7.0 * zoom, hex(col, 0.5));
        draw_line(mid.x, mid.y, tip.x, tip.y, 4.0 * zoom, hex(col, 0.4));
        if e.kind == B_HYDRA {
            r.glow(tip.x, tip.y, 18.0 * zoom, col, 0.5);
            draw_circle(tip.x, tip.y, 9.0 * zoom, hex(col, 0.7));
        }
    }

    let n = 12;
    let mut prev = s + vec2(rad, 0.0);
    let first = prev;
    for k in 1..=n {
        let a = k as f32 / n as f32 * TAU;
        let rr = rad * if k % 2 == 0 { 1.0 } else { 0.84 };
        let p = s + vec2(a.cos(), a.sin()) * rr;
        draw_triangle(s, prev, p, hex(0x08202e, 0.94));
        draw_line(prev.x, prev.y, p.x, p.y, 3.0, hex(col, 0.9));
        prev = p;
    }
    draw_line(prev.x, prev.y, first.x, first.y, 3.0, hex(col, 0.9));

    let core = rad * (0.3 + (t * 3.0).sin() * 0.03) * (1.0 + e.phase as f32 * 0.1);
    let core_col = if e.phase >= 3 { content::RED } else { col };
    draw_circle(s.x, s.y, core, hex(core_col, 0.75));
    draw_circle(s.x, s.y, core * 0.5, hex(0xffffff, 0.7));
    r.glow(s.x, s.y, core * 2.4, core_col, 0.5);

    let eyes = if e.kind == B_LEVIATHAN { 5 } else { 3 };
    for k in 0..eyes {
        let off = (k as f32 - (eyes as f32 - 1.0) * 0.5) * rad * 0.3;
        let ex = s.x + rad * 0.45;
        let ey = s.y + off;
        draw_circle(ex, ey, rad * 0.1, hex(content::AMBER, 0.95));
        draw_circle(ex + rad * 0.02, ey, rad * 0.045, hex(0x02060d, 1.0));
    }
    for k in 0..6 {
        let x = s.x - rad * 0.4 + k as f32 * rad * 0.16;
        let y = s.y + rad * 0.6;
        draw_triangle(vec2(x, y), vec2(x + rad * 0.08, y + rad * 0.26), vec2(x + rad * 0.16, y), hex(content::PEARL, 0.85));
    }
    if e.flash > 0.0 {
        draw_circle(s.x, s.y, rad, hex(0xffffff, (e.flash * 4.0).min(0.6)));
    }
    let _ = clampf(0.0, 0.0, 1.0);
    let _ = unit(vec2(1.0, 0.0));
}
