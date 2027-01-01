// src/items.rs
use macroquad::prelude::*;

use crate::content::{self, ITEMS, I_BRINE, I_TONIC, I_WARD, POTION_CAP};
use crate::pickups::{self, Pickup, PickupKind};
use crate::player::Player;
use crate::world::World;

pub fn use_potion(p: &mut Player, idx: usize, world: &mut World) -> Option<&'static str> {
    if !p.alive || idx >= ITEMS.len() || p.potions[idx] == 0 {
        return None;
    }
    match idx {
        I_TONIC => {
            if p.hp >= p.max_hp && p.slow_t <= 0.0 {
                return Some("Hull already full");
            }
            p.potions[idx] -= 1;
            p.heal(p.max_hp * 0.45);
            p.slow_t = 0.0;
            world.burst(p.pos, 22, ITEMS[idx].color, 170.0, 0.7, 5.0);
            Some("Kelp Tonic")
        }
        I_BRINE => {
            p.potions[idx] -= 1;
            p.rage_t = 8.0;
            p.recalc();
            world.burst(p.pos, 24, ITEMS[idx].color, 200.0, 0.7, 5.0);
            Some("Blood Brine")
        }
        _ => {
            p.potions[idx] -= 1;
            p.ward_t = 10.0;
            p.shield = p.shield.max(2);
            world.burst(p.pos, 24, ITEMS[I_WARD].color, 200.0, 0.7, 5.0);
            Some("Pearl Ward")
        }
    }
}

pub fn grant(p: &mut Player, idx: usize) -> bool {
    if idx >= ITEMS.len() || p.potions[idx] >= POTION_CAP {
        return false;
    }
    p.potions[idx] += 1;
    true
}

/// Loot table. Mercy raises drop rates so a struggling dive stays winnable.
pub fn roll_drop(out: &mut Vec<Pickup>, pos: Vec2, elite: bool, boss: bool, mercy: u32, low_hp: bool) {
    let m = content::mercy_drop(mercy) * if low_hp { 1.6 } else { 1.0 };
    if boss {
        for i in 0..3 {
            pickups::spawn(out, pos + vec2(rand_f(-40.0, 40.0), rand_f(-40.0, 40.0)), PickupKind::Potion(i), 1.0);
        }
        pickups::spawn(out, pos, PickupKind::Relic, 1.0);
        for _ in 0..10 {
            pickups::spawn(out, pos + vec2(rand_f(-60.0, 60.0), rand_f(-60.0, 60.0)), PickupKind::Pearl, 3.0);
        }
        for _ in 0..3 {
            pickups::spawn(out, pos + vec2(rand_f(-50.0, 50.0), rand_f(-50.0, 50.0)), PickupKind::Heal, 28.0);
        }
        return;
    }
    if elite {
        if rand_f(0.0, 1.0) < 0.34 * m {
            pickups::spawn(out, pos, PickupKind::Potion(rand_f(0.0, 3.0) as usize), 1.0);
        }
        if rand_f(0.0, 1.0) < 0.12 * m {
            pickups::spawn(out, pos + vec2(rand_f(-12.0, 12.0), rand_f(-12.0, 12.0)), PickupKind::Relic, 1.0);
        }
        return;
    }
    if rand_f(0.0, 1.0) < 0.022 * m {
        pickups::spawn(out, pos, PickupKind::Potion(rand_f(0.0, 3.0) as usize), 1.0);
    }
    if rand_f(0.0, 1.0) < 0.035 * m {
        pickups::spawn(out, pos, PickupKind::Heal, 14.0);
    }
}
