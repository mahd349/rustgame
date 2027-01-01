// src/pickups.rs
use std::f32::consts::TAU;

use macroquad::prelude::*;

use crate::content::{self, PLAYER_RADIUS};
use crate::player::Player;
use crate::render::Renderer;
use crate::util::{clampf, hex, mix, rand_f, w2s};
use crate::world::World;
use crate::Run;

pub const MAX_PICKUPS: usize = 240;

#[derive(Clone, Copy)]
pub enum PickupKind {
    Xp,
    Pearl,
    Heal,
}

pub struct Pickup {
    pub pos: Vec2,
    pub vel: Vec2,
    pub kind: PickupKind,
    pub value: f32,
    pub t: f32,
}

pub fn spawn(out: &mut Vec<Pickup>, pos: Vec2, kind: PickupKind, value: f32) {
    if out.len() >= MAX_PICKUPS {
        return;
    }
    out.push(Pickup {
        pos,
        vel: vec2(rand_f(-60.0, 60.0), rand_f(-60.0, 60.0)),
        kind,
        value,
        t: 0.0,
    });
}

pub fn update(list: &mut Vec<Pickup>, p: &mut Player, run: &mut Run, world: &mut World, dt: f32) -> u32 {
    let mut levels = 0;
    let mr = p.stats.magnet;
    let mut i = 0;
    while i < list.len() {
        let g = &mut list[i];
        g.t += dt;
        let to = p.pos - g.pos;
        let d = to.length().max(0.001);
        if p.alive && (d < mr || g.t > 7.0) {
            let pull = if g.t > 7.0 { 260.0 } else { mix(700.0, 180.0, clampf(d / mr, 0.0, 1.0)) };
            g.vel += to / d * pull * dt;
        }
        let drag = 0.16f32.powf(dt);
        g.vel *= drag;
        g.pos += g.vel * dt;
        if p.alive && d < PLAYER_RADIUS + 10.0 {
            match g.kind {
                PickupKind::Xp => {
                    levels += p.add_xp(g.value);
                    world.burst(g.pos, 3, content::CYAN, 70.0, 0.25, 2.4);
                }
                PickupKind::Pearl => {
                    run.pearls += ((g.value * (1.0 + p.stats.greed)).round() as u32).max(1);
                    world.burst(g.pos, 5, content::AMBER, 90.0, 0.3, 3.0);
                }
                PickupKind::Heal => {
                    p.heal(g.value);
                    world.burst(g.pos, 8, content::OK, 110.0, 0.4, 4.0);
                }
            }
            list.swap_remove(i);
            continue;
        }
        i += 1;
    }
    levels
}

pub fn draw(list: &[Pickup], r: &mut Renderer, cam: Vec2, zoom: f32, t: f32) {
    let sw = screen_width();
    let sh = screen_height();
    for g in list {
        let s = w2s(g.pos, cam, zoom);
        if s.x < -40.0 || s.x > sw + 40.0 || s.y < -40.0 || s.y > sh + 40.0 {
            continue;
        }
        let (col, rad) = match g.kind {
            PickupKind::Xp => (content::CYAN, 5.0),
            PickupKind::Pearl => (content::AMBER, 6.0),
            PickupKind::Heal => (content::OK, 6.0),
        };
        let rad = rad * zoom;
        let pu = 1.0 + (t * 5.0 + g.pos.x * 0.05).sin() * 0.18;
        r.glow(s.x, s.y, rad * 2.4 * pu, col, 0.5);
        match g.kind {
            PickupKind::Xp => {
                let a = t * 1.6;
                let d = vec2(a.cos(), a.sin());
                let side = vec2(-d.y, d.x);
                draw_triangle(s + d * rad, s + side * rad * 0.7, s - d * rad, hex(col, 0.95));
                draw_triangle(s + d * rad, s - d * rad, s - side * rad * 0.7, hex(col, 0.95));
            }
            PickupKind::Pearl => {
                draw_circle(s.x, s.y, rad, hex(col, 0.95));
                draw_circle(s.x - rad * 0.3, s.y - rad * 0.3, rad * 0.3, hex(0xffffff, 0.8));
            }
            PickupKind::Heal => {
                draw_rectangle(s.x - rad * 0.28, s.y - rad, rad * 0.56, rad * 2.0, hex(col, 0.95));
                draw_rectangle(s.x - rad, s.y - rad * 0.28, rad * 2.0, rad * 0.56, hex(col, 0.95));
            }
        }
    }
    let _ = TAU;
}
