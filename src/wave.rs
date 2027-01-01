// src/wave.rs
use std::f32::consts::TAU;

use macroquad::prelude::*;

use crate::combat::SpawnReq;
use crate::content::{self, DiffDef, ENEMIES};
use crate::render::Renderer;
use crate::util::{hex, rand_f, w2s};

pub struct Portal {
    pub pos: Vec2,
    pub t: f32,
    pub dur: f32,
    pub kind: usize,
    pub elite: bool,
}

struct Sched {
    t: f32,
    kind: usize,
    elite: bool,
}

pub struct Wave {
    pub n: usize,
    pub t: f32,
    pub boss_kind: Option<usize>,
    cursor: usize,
    sched: Vec<Sched>,
    pub portals: Vec<Portal>,
}

pub fn build(n: usize, diff: &DiffDef) -> Wave {
    let boss_kind = content::boss_kind_for_wave(n);
    let mut sched = Vec::new();
    if let Some(bk) = boss_kind {
        sched.push(Sched { t: 1.4, kind: bk, elite: false });
        let escort = ((n / content::BOSS_EVERY) * 2).min(10);
        for i in 0..escort {
            sched.push(Sched { t: 3.0 + i as f32 * 1.6, kind: content::E_DRIFTER + (i % 4), elite: false });
        }
    } else {
        let count = content::wave_count(n, diff.count);
        let dur = content::wave_duration(n);
        let pool: Vec<usize> = (0..ENEMIES.len())
            .filter(|&k| !ENEMIES[k].child && !ENEMIES[k].boss && ENEMIES[k].min_wave <= n)
            .collect();
        let total_w: f32 = pool.iter().map(|&k| ENEMIES[k].weight).sum();
        for i in 0..count {
            let mut roll = rand_f(0.0, total_w);
            let mut kind = pool[0];
            for &k in &pool {
                roll -= ENEMIES[k].weight;
                if roll <= 0.0 {
                    kind = k;
                    break;
                }
            }
            let t = (0.4 + (i as f32 / count as f32) * dur + rand_f(-0.3, 0.3)).max(0.2);
            let elite = rand_f(0.0, 1.0) < content::elite_chance(n);
            sched.push(Sched { t, kind, elite });
        }
    }
    sched.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
    Wave { n, t: 0.0, boss_kind, cursor: 0, sched, portals: Vec::new() }
}

pub fn update(w: &mut Wave, dt: f32, player: Vec2, alive: usize, out: &mut Vec<SpawnReq>) -> bool {
    w.t += dt;
    while w.cursor < w.sched.len() && w.sched[w.cursor].t <= w.t {
        let s = &w.sched[w.cursor];
        let boss = ENEMIES[s.kind].boss;
        let a = rand_f(0.0, TAU);
        let r = if boss { 460.0 } else { rand_f(content::SPAWN_MIN, content::SPAWN_MAX) };
        w.portals.push(Portal {
            pos: player + vec2(a.cos(), a.sin()) * r,
            t: 0.0,
            dur: if boss { 1.5 } else { 0.55 },
            kind: s.kind,
            elite: s.elite,
        });
        w.cursor += 1;
    }
    let mut i = 0;
    while i < w.portals.len() {
        let p = &mut w.portals[i];
        p.t += dt;
        if p.t >= p.dur {
            let p = w.portals.swap_remove(i);
            out.push(SpawnReq { kind: p.kind, pos: p.pos, elite: p.elite });
        } else {
            i += 1;
        }
    }
    w.cursor >= w.sched.len() && w.portals.is_empty() && alive == 0
}

pub fn draw_portals(w: &Wave, r: &mut Renderer, cam: Vec2, zoom: f32, t: f32) {
    for p in &w.portals {
        let s = w2s(p.pos, cam, zoom);
        let k = (p.t / p.dur).clamp(0.0, 1.0);
        let boss = ENEMIES[p.kind].boss;
        let col = if boss { content::RED } else if p.elite { content::AMBER } else { ENEMIES[p.kind].color };
        let scale = if boss { 3.2 } else { 1.0 };
        r.glow(s.x, s.y, 26.0 * zoom * scale * (0.4 + k), col, 0.4);
        draw_circle_lines(s.x, s.y, (10.0 + k * 24.0) * zoom * scale, 2.0 * scale, hex(col, 0.75));
        draw_circle_lines(s.x, s.y, (34.0 - k * 20.0) * zoom * scale, 1.4 * scale, hex(col, 0.35));
        if boss {
            for i in 0..6 {
                let a = t * 1.4 + i as f32 * TAU / 6.0;
                let o = s + vec2(a.cos(), a.sin()) * 70.0 * zoom;
                draw_circle(o.x, o.y, 4.0 * zoom, hex(col, 0.7));
            }
        }
    }
}
