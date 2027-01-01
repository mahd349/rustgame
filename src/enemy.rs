// src/enemy.rs
use std::f32::consts::TAU;

use macroquad::prelude::*;

use crate::boss;
use crate::combat::{Blast, EBullet, Events, SpawnReq};
use crate::content::{self, ENEMIES, E_BLOOMER, E_DARTER, E_DRIFTER, E_HERDER, E_LURKER, E_MINI, E_SPLITTER, E_SPITTER};
use crate::items;
use crate::pickups::{self, Pickup, PickupKind};
use crate::render::Renderer;
use crate::spatial::Spatial;
use crate::util::{clampf, dist2, hex, rand_f, unit, w2s};
use crate::Run;

pub struct Enemy {
    pub id: u32,
    pub kind: usize,
    pub pos: Vec2,
    pub vel: Vec2,
    pub hp: f32,
    pub max_hp: f32,
    pub radius: f32,
    pub speed: f32,
    pub dmg: f32,
    pub elite: bool,
    pub face: f32,
    pub flash: f32,
    pub touch_cd: f32,
    pub hit_cd: f32,
    pub beam_cd: f32,
    pub state: u8,
    pub timer: f32,
    pub atk: f32,
    pub aim: Vec2,
    pub aura: f32,
    pub age: f32,
    pub seed: f32,
    pub dead: bool,
    pub phase: u8,
    pub sub: u8,
    pub burst: u8,
    pub burst_t: f32,
    pub beam_ang: f32,
    pub beam_dir: f32,
    pub beam_t: f32,
    pub beam_tick: f32,
    pub charge: Vec2,
    pub scale: f32,
}

#[derive(Clone, Copy)]
pub struct Intent {
    pub vel: Vec2,
    pub face: f32,
    pub state: u8,
    pub timer: f32,
    pub atk: f32,
    pub aim: Vec2,
    pub aura: f32,
}

fn blank(id: u32, kind: usize, pos: Vec2) -> Enemy {
    Enemy {
        id, kind, pos,
        vel: vec2(0.0, 0.0),
        hp: 1.0, max_hp: 1.0,
        radius: ENEMIES[kind].radius,
        speed: ENEMIES[kind].speed,
        dmg: ENEMIES[kind].dmg,
        elite: false,
        face: rand_f(0.0, TAU),
        flash: 0.0, touch_cd: 0.0, hit_cd: 0.0, beam_cd: 0.0,
        state: 0, timer: rand_f(0.3, 1.4), atk: rand_f(0.8, 2.4),
        aim: vec2(1.0, 0.0),
        aura: if kind == E_LURKER { 0.12 } else { 0.0 },
        age: 0.0, seed: rand_f(0.0, TAU), dead: false,
        phase: 1, sub: 0, burst: 0, burst_t: 0.0,
        beam_ang: 0.0, beam_dir: 1.0, beam_t: 0.0, beam_tick: 0.0,
        charge: vec2(1.0, 0.0), scale: 1.0,
    }
}

pub fn make(id: u32, kind: usize, pos: Vec2, wave_n: usize, hp_mul: f32, dmg_mul: f32, elite: bool) -> Enemy {
    let def = &ENEMIES[kind];
    let mut e = blank(id, kind, pos);
    let hp = (def.hp * content::hp_scale(wave_n) * hp_mul * if elite { 2.6 } else { 1.0 }).round().max(1.0);
    e.hp = hp;
    e.max_hp = hp;
    e.radius = def.radius * if elite { 1.25 } else { 1.0 };
    e.speed = def.speed * if elite { 0.92 } else { 1.0 };
    e.dmg = def.dmg * dmg_mul * content::dmg_scale(wave_n) * if elite { 1.3 } else { 1.0 };
    e.elite = elite;
    e
}

pub fn make_boss(id: u32, kind: usize, pos: Vec2, wave_n: usize, hp_mul: f32, dmg_mul: f32) -> Enemy {
    let def = &ENEMIES[kind];
    let mut e = blank(id, kind, pos);
    let growth = 1.0 + 0.12 * (wave_n / content::BOSS_EVERY).saturating_sub(5) as f32;
    let hp = (def.hp * hp_mul * growth).round().max(1.0);
    e.hp = hp;
    e.max_hp = hp;
    e.dmg = def.dmg * dmg_mul;
    e.timer = 2.0;
    e.state = boss::ST_APPROACH;
    e
}

pub fn nearest(list: &[Enemy], p: Vec2, max_r: f32) -> Option<usize> {
    let mut best = None;
    let mut bd = max_r * max_r;
    for (i, e) in list.iter().enumerate() {
        if e.dead {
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

// Read-only phase: neighbour reads stay valid while every intent is computed.
pub fn think(
    list: &[Enemy],
    grid: &Spatial,
    player: Vec2,
    alive: bool,
    dt: f32,
    out: &mut Vec<Intent>,
    ev: &mut Events,
    nb: &mut Vec<usize>,
) {
    out.clear();
    for (i, e) in list.iter().enumerate() {
        let def = &ENEMIES[e.kind];
        if def.boss {
            // Bosses are advanced separately on the mutable enemy.
            out.push(Intent { vel: e.vel, face: e.face, state: e.state, timer: e.timer, atk: e.atk, aim: e.aim, aura: e.aura });
            continue;
        }
        let to = player - e.pos;
        let d = to.length().max(0.001);
        let u = to / d;
        let mut state = e.state;
        let mut timer = e.timer - dt;
        let mut atk = e.atk - dt;
        let mut aim = e.aim;
        let mut aura = 0.0f32;
        let mut face = e.face;

        let mut sep = vec2(0.0, 0.0);
        let mut coh = vec2(0.0, 0.0);
        let mut ali = vec2(0.0, 0.0);
        let mut flock = 0.0f32;
        let mut rally = false;
        grid.query(e.pos, 160.0, nb);
        let mut seen = 0;
        for &j in nb.iter() {
            if j == i || j >= list.len() {
                continue;
            }
            let o = &list[j];
            if o.dead {
                continue;
            }
            let dv = e.pos - o.pos;
            let dd = dv.length();
            let rr = (e.radius + o.radius) * 0.95;
            if dd > 0.001 && dd < rr {
                sep += dv / dd * (1.0 - dd / rr);
            }
            if o.kind == E_HERDER && dd < 230.0 {
                rally = true;
            }
            if e.kind == E_DRIFTER && o.kind == E_DRIFTER && dd < 150.0 && flock < 8.0 {
                coh += o.pos;
                ali += o.vel;
                flock += 1.0;
            }
            seen += 1;
            if seen >= 18 {
                break;
            }
        }

        let sp = e.speed * if rally { 1.25 } else { 1.0 };
        if rally {
            aura = 1.0;
        }

        let mut desired;
        match e.kind {
            E_DARTER => match state {
                0 => {
                    desired = u * sp * 0.3;
                    face = u.y.atan2(u.x);
                    if timer <= 0.0 && alive {
                        state = 1;
                        timer = 0.55;
                        aim = u;
                    }
                }
                1 => {
                    desired = -u * sp * 0.12;
                    face = aim.y.atan2(aim.x);
                    if timer <= 0.0 {
                        state = 2;
                        timer = 0.42;
                    }
                }
                _ => {
                    desired = aim * sp * 2.0;
                    face = aim.y.atan2(aim.x);
                    if timer <= 0.0 {
                        state = 0;
                        timer = rand_f(0.5, 1.1);
                    }
                }
            },
            E_SPITTER => {
                let want = 260.0;
                desired = if d < want - 40.0 { -u * sp } else if d > want + 40.0 { u * sp } else { vec2(-u.y, u.x) * sp * 0.8 };
                if atk <= 0.0 && d < 620.0 && alive && ev.shots.len() < 200 {
                    atk = if e.elite { 1.9 } else { 2.3 };
                    let base = u.y.atan2(u.x);
                    let n = if e.elite { 3 } else { 1 };
                    for k in 0..n {
                        let a = base + (k as f32 - (n as f32 - 1.0) * 0.5) * 0.22;
                        let dir = vec2(a.cos(), a.sin());
                        ev.shots.push(EBullet { pos: e.pos + dir * e.radius, vel: dir * 235.0, dmg: e.dmg, r: 5.5, life: 4.0, color: def.color });
                    }
                }
            }
            E_LURKER => match state {
                0 => {
                    aura = (e.aura - dt * 1.5).max(0.12);
                    desired = u * sp * 0.12;
                    if d < 240.0 && alive {
                        state = 1;
                        timer = 0.42;
                        aim = u;
                    }
                }
                1 => {
                    aura = (e.aura + dt * 2.4).min(1.0);
                    desired = vec2(0.0, 0.0);
                    face = aim.y.atan2(aim.x);
                    if timer <= 0.0 {
                        state = 2;
                        timer = 0.45;
                    }
                }
                2 => {
                    aura = 1.0;
                    desired = aim * sp * 2.4;
                    face = aim.y.atan2(aim.x);
                    if timer <= 0.0 {
                        state = 3;
                        timer = 0.8;
                    }
                }
                _ => {
                    aura = (e.aura - dt).max(0.12);
                    desired = -u * sp * 0.7;
                    if timer <= 0.0 {
                        state = 0;
                        timer = 0.0;
                    }
                }
            },
            E_HERDER => {
                desired = if d < 200.0 { -u * sp } else if d > 390.0 { u * sp } else { vec2(-u.y, u.x) * sp * 0.9 };
                aura = 1.0;
                if atk <= 0.0 && alive {
                    atk = 6.5;
                    ev.spawns.push(SpawnReq { kind: E_DRIFTER, pos: e.pos + vec2(rand_f(-40.0, 40.0), rand_f(-40.0, 40.0)), elite: false });
                }
            }
            _ => {
                let wob = (e.age * 2.2 + e.seed).sin() * 0.34;
                let c = wob.cos();
                let s = wob.sin();
                desired = vec2(u.x * c - u.y * s, u.x * s + u.y * c) * sp;
                if e.kind == E_DRIFTER && flock > 0.0 {
                    desired += unit(coh / flock - e.pos) * sp * 0.35;
                    desired += unit(ali / flock) * sp * 0.25;
                }
            }
        }

        if !alive {
            desired *= 0.25;
        }
        if d > content::LEASH {
            desired = u * sp * 1.8;
        }
        desired += sep * 210.0;
        if e.kind != E_DARTER && e.kind != E_LURKER && desired.length() > 1.0 {
            face = desired.y.atan2(desired.x);
        }
        out.push(Intent { vel: desired, face, state, timer, atk, aim, aura });
    }
}

pub fn apply(list: &mut [Enemy], intents: &[Intent], dt: f32) {
    let k = 1.0 - (-3.4 * dt).exp();
    for (e, it) in list.iter_mut().zip(intents.iter()) {
        e.flash = (e.flash - dt).max(0.0);
        e.touch_cd = (e.touch_cd - dt).max(0.0);
        e.hit_cd = (e.hit_cd - dt).max(0.0);
        e.beam_cd = (e.beam_cd - dt).max(0.0);
        e.age += dt;
        if ENEMIES[e.kind].boss {
            continue;
        }
        e.state = it.state;
        e.timer = it.timer;
        e.atk = it.atk;
        e.aim = it.aim;
        e.aura = it.aura;
        e.face = it.face;
        e.vel += (it.vel - e.vel) * k;
        e.pos += e.vel * dt;
    }
}

pub fn reap(list: &mut Vec<Enemy>, run: &mut Run, world: &mut crate::world::World, ev: &mut Events, score_mul: f32, drops: &mut Vec<Pickup>) {
    let low_hp = run.low_hp;
    let mercy = run.mercy;
    let mut i = 0;
    while i < list.len() {
        if !list[i].dead {
            i += 1;
            continue;
        }
        let e = list.swap_remove(i);
        let def = &ENEMIES[e.kind];
        run.kills += 1;
        run.wave_kills += 1;
        run.combo += 1;
        run.combo_t = content::COMBO_WINDOW;
        run.best_combo = run.best_combo.max(run.combo);
        let elite_mul = if e.elite { 2.5 } else { 1.0 };
        run.score += (def.score as f32 * run.mult() * score_mul * elite_mul).round() as u32;
        world.burst(e.pos, if def.boss { 90 } else if e.elite { 22 } else { 10 }, def.color, if def.boss { 380.0 } else { 190.0 }, if def.boss { 1.3 } else { 0.6 }, 5.0);
        ev.shake += if def.boss { 26.0 } else if e.elite { 5.0 } else { 1.4 };

        let xp_total = def.xp as f32 * (1.0 + 0.05 * run.wave.saturating_sub(1) as f32) * if e.elite { 3.0 } else { 1.0 };
        let gems = if def.boss { 14 } else if e.elite { 4 } else { 1 };
        for _ in 0..gems {
            pickups::spawn(drops, e.pos + vec2(rand_f(-16.0, 16.0), rand_f(-16.0, 16.0)), PickupKind::Xp, xp_total / gems as f32);
        }
        if e.elite {
            for _ in 0..2 {
                pickups::spawn(drops, e.pos + vec2(rand_f(-14.0, 14.0), rand_f(-14.0, 14.0)), PickupKind::Pearl, 1.0);
            }
        } else if !def.boss && rand_f(0.0, 1.0) < 0.05 {
            pickups::spawn(drops, e.pos, PickupKind::Pearl, 1.0);
        }
        items::roll_drop(drops, e.pos, e.elite, def.boss, mercy, low_hp);

        if def.boss {
            run.boss_down += 1;
            run.boss_name = def.name;
        }
        if e.kind == E_SPLITTER {
            for _ in 0..2 {
                let a = rand_f(0.0, TAU);
                ev.spawns.push(SpawnReq { kind: E_MINI, pos: e.pos + vec2(a.cos(), a.sin()) * 16.0, elite: false });
            }
        }
        if e.kind == E_BLOOMER {
            ev.blasts.push(Blast { pos: e.pos, r: 96.0, t: 0.0, delay: 0.55, dmg: e.dmg * 1.1, color: def.color });
        }
    }
}

pub fn draw(e: &Enemy, r: &mut Renderer, cam: Vec2, zoom: f32, t: f32) {
    let s = w2s(e.pos, cam, zoom);
    let rad = e.radius * zoom;
    let sw = screen_width();
    let sh = screen_height();
    let def = &ENEMIES[e.kind];
    if def.boss {
        if s.x < -rad * 3.0 - 200.0 || s.x > sw + rad * 3.0 + 200.0 || s.y < -rad * 3.0 - 200.0 || s.y > sh + rad * 3.0 + 200.0 {
            return;
        }
        boss::draw(e, r, cam, zoom, t);
        return;
    }
    if s.x < -rad - 70.0 || s.x > sw + rad + 70.0 || s.y < -rad - 70.0 || s.y > sh + rad + 70.0 {
        return;
    }
    let col = if e.elite { content::AMBER } else { def.color };
    let alpha = if e.kind == E_LURKER { 0.22 + 0.78 * e.aura } else { 1.0 };
    let fill = hex(col, 0.26 * alpha);
    let line = hex(col, 0.95 * alpha);
    r.glow(s.x, s.y, rad * 2.2, col, 0.26 * alpha);

    match e.kind {
        E_DARTER => {
            let dir = vec2(e.face.cos(), e.face.sin());
            let side = vec2(-dir.y, dir.x);
            let nose = s + dir * rad * 1.6;
            let b1 = s - dir * rad * 0.85 + side * rad * 0.9;
            let b2 = s - dir * rad * 0.85 - side * rad * 0.9;
            if e.state == 1 {
                draw_line(s.x, s.y, s.x + e.aim.x * 420.0 * zoom, s.y + e.aim.y * 420.0 * zoom, 1.6, hex(content::RED, 0.4));
            }
            draw_triangle(nose, b1, b2, if e.state == 2 { hex(0xffffff, 0.5) } else { fill });
            draw_line(nose.x, nose.y, b1.x, b1.y, 1.8, line);
            draw_line(b1.x, b1.y, b2.x, b2.y, 1.8, line);
            draw_line(b2.x, b2.y, nose.x, nose.y, 1.8, line);
            draw_circle(s.x + dir.x * rad * 0.5, s.y + dir.y * rad * 0.5, rad * 0.2, hex(0xffffff, alpha));
        }
        E_SPLITTER => {
            for k in 0..3 {
                let a = k as f32 * TAU / 3.0 + t * 0.6;
                let o = s + vec2(a.cos(), a.sin()) * rad * 0.42;
                draw_circle(o.x, o.y, rad * 0.62, fill);
                draw_circle_lines(o.x, o.y, rad * 0.62, 1.8, line);
            }
            draw_circle(s.x, s.y, rad * 0.25, line);
        }
        E_SPITTER => {
            for k in 0..11 {
                let a = k as f32 / 11.0 * TAU + t * 0.4;
                let d = vec2(a.cos(), a.sin());
                draw_line(s.x + d.x * rad * 0.7, s.y + d.y * rad * 0.7, s.x + d.x * rad * 1.35, s.y + d.y * rad * 1.35, 1.6, line);
            }
            draw_circle(s.x, s.y, rad * 0.78, fill);
            draw_circle_lines(s.x, s.y, rad * 0.78, 1.8, line);
            let ch = clampf(1.0 - e.atk / 2.3, 0.0, 1.0);
            draw_circle(s.x, s.y, rad * (0.22 + ch * 0.26), hex(0xffffff, (0.35 + ch * 0.6) * alpha));
        }
        E_SHELLBACK => {
            let mut prev = s + vec2(rad, 0.0);
            let first = prev;
            for k in 1..=6 {
                let a = k as f32 / 6.0 * TAU;
                let p = s + vec2(a.cos(), a.sin()) * rad;
                draw_triangle(s, prev, p, hex(0x22415c, 0.88 * alpha));
                draw_line(prev.x, prev.y, p.x, p.y, 2.6, line);
                prev = p;
            }
            draw_line(prev.x, prev.y, first.x, first.y, 2.6, line);
            draw_circle_lines(s.x, s.y, rad * 0.58, 2.0, hex(content::RED, 0.8 * alpha));
            draw_circle(s.x, s.y, rad * 0.24, hex(content::RED, (0.6 + (t * 4.0 + e.seed).sin() * 0.25) * alpha));
        }
        E_BLOOMER => {
            let pu = 1.0 + (t * 6.0 + e.seed).sin() * 0.12;
            draw_circle(s.x, s.y, rad * pu, fill);
            draw_circle_lines(s.x, s.y, rad * pu, 1.8, line);
            for k in 0..5 {
                let a = k as f32 / 5.0 * TAU + t * 1.2;
                draw_circle(s.x + a.cos() * rad * 0.45, s.y + a.sin() * rad * 0.45, rad * 0.16, hex(0xffffff, 0.6 * alpha));
            }
            draw_circle_lines(s.x, s.y, rad * 1.5, 1.2, hex(col, 0.3 * alpha));
        }
        E_LURKER => {
            let pts = [s + vec2(0.0, -rad * 1.3), s + vec2(rad, 0.0), s + vec2(0.0, rad * 1.3), s + vec2(-rad, 0.0)];
            draw_triangle(pts[0], pts[1], pts[2], fill);
            draw_triangle(pts[0], pts[2], pts[3], fill);
            for k in 0..4 {
                let a = pts[k];
                let b = pts[(k + 1) % 4];
                draw_line(a.x, a.y, b.x, b.y, 1.8, line);
            }
            draw_circle(s.x, s.y, rad * 0.22, hex(content::RED, alpha));
            if e.state == 1 {
                draw_circle_lines(s.x, s.y, rad * 1.8, 2.0, hex(content::RED, 0.5));
            }
        }
        E_HERDER => {
            draw_circle_lines(s.x, s.y, rad, 2.2, line);
            draw_circle(s.x, s.y, rad * 0.4, fill);
            for k in 0..3 {
                let a = t * 1.6 + k as f32 * TAU / 3.0;
                let o = s + vec2(a.cos(), a.sin()) * rad * 1.5;
                draw_circle(o.x, o.y, rad * 0.22, line);
            }
            draw_circle_lines(s.x, s.y, 230.0 * zoom, 1.0, hex(col, 0.1));
        }
        _ => {
            let n = 10;
            let mut first = s;
            let mut prev = s;
            for k in 0..=n {
                let a = k as f32 / n as f32 * TAU;
                let rr = rad * (1.0 + (t * 3.0 + k as f32 * 1.7 + e.seed).sin() * 0.13);
                let p = s + vec2(a.cos(), a.sin()) * rr;
                if k == 0 {
                    first = p;
                } else {
                    draw_triangle(s, prev, p, fill);
                    draw_line(prev.x, prev.y, p.x, p.y, 1.4, line);
                }
                prev = p;
            }
            draw_line(prev.x, prev.y, first.x, first.y, 1.4, line);
            draw_circle(s.x, s.y, rad * 0.34, line);
        }
    }

    if e.elite {
        draw_circle_lines(s.x, s.y, rad + 7.0 * zoom, 1.6, hex(content::AMBER, 0.55));
    }
    if e.flash > 0.0 {
        draw_circle(s.x, s.y, rad * 0.95, hex(0xffffff, (e.flash * 5.0).min(0.8)));
    }
    if e.hp < e.max_hp {
        let w = rad * 2.0;
        let y = s.y - rad - 10.0;
        draw_rectangle(s.x - w * 0.5, y, w, 3.4, hex(0x02080e, 0.7));
        draw_rectangle(s.x - w * 0.5, y, w * clampf(e.hp / e.max_hp, 0.0, 1.0), 3.4, hex(if e.elite { content::AMBER } else { content::RED }, 0.9));
    }
}
