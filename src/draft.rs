// src/draft.rs
use std::f32::consts::TAU;

use macroquad::prelude::*;

use crate::content::{self, PASSIVES, PASSIVE_SLOTS, WEAPONS, WEAPON_SLOTS, S_HEAL, S_HPB, S_PEARL, S_POLISH, S_SHIELD};
use crate::player::Player;
use crate::util::rand_f;
use crate::weapons::WeaponState;
use crate::world::World;
use crate::Run;

#[derive(Clone, Copy, PartialEq)]
pub enum CardKind {
    Weapon,
    Passive,
    Special,
}

#[derive(Clone)]
pub struct Card {
    pub kind: CardKind,
    pub id: usize,
    pub lvl: u8,
    pub name: String,
    pub desc: String,
    pub color: u32,
    pub rarity: &'static str,
    pub max: u8,
}

fn weapon_desc(id: usize, l: u8) -> String {
    let lf = l as f32;
    match id {
        content::W_SPARK => format!("Auto-bolt at the nearest foe. {} dmg, {} projectile(s).", 11 + 4 * l as i32, 1 + (l >= 3) as i32 + (l >= 5) as i32),
        content::W_ORBIT => format!("{} bubbles orbit you, {} dmg per touch.", 1 + l, 8 + 4 * l as i32),
        content::W_NOVA => format!("Every {:.1}s a ring deals {} dmg up to {} range.", 3.2 * 0.9f32.powf(lf - 1.0), 16 + 8 * l as i32, 110 + 26 * l as i32),
        content::W_CHAIN => format!("Lightning jumps to {} foes for {} dmg with mild falloff.", 2 + l, 14 + 6 * l as i32),
        content::W_BEAM => format!("{} rotating beam(s), {} dmg per second.", 1 + (l >= 3) as i32 + (l >= 5) as i32, 26 + 12 * l as i32),
        content::W_DARTS => format!("{} homing dart(s), {} dmg each.", 1 + l / 2, 10 + 5 * l as i32),
        content::W_MINES => format!("Plant mines: {} blast dmg in {} radius.", 30 + 14 * l as i32, 78 + 6 * l as i32),
        content::W_LANCE => format!("Heavy lance pierces {} foes for {} dmg.", 2 + l, 26 + 10 * l as i32),
        _ => String::new(),
    }
}

fn passive_desc(id: usize, l: u8) -> String {
    let li = l as i32;
    match id {
        content::P_MIGHT => format!("+12% damage on all weapons (now {}%).", li * 12),
        content::P_HASTE => "+9% fire rate on all weapons.".to_string(),
        content::P_SWIFT => "+7% swim speed.".to_string(),
        content::P_VITAL => "+22 max hull, healed by the same amount.".to_string(),
        content::P_REGEN => "+0.55 hull per second.".to_string(),
        content::P_MAGNET => "+28% pickup pull range.".to_string(),
        content::P_CRIT => "+7% chance of a x2.2 critical hit.".to_string(),
        content::P_ARMOR => "-7% damage taken.".to_string(),
        content::P_DASH => format!("-14% dash cooldown and {} dash contact dmg.", li * 22),
        content::P_GREED => "+18% experience and pearls.".to_string(),
        content::P_PIERCE => "Projectiles pierce one more foe and fly 8% faster.".to_string(),
        content::P_THORNS => format!("When hurt, burst for {} dmg around you.", 20 + 18 * li),
        _ => String::new(),
    }
}

fn special_card(id: usize) -> Card {
    let (name, desc, color) = match id {
        S_HEAL => ("Deep Mending", "Restore 40% of your max hull.", content::OK),
        S_PEARL => ("Pearl Cluster", "+25 pearls for the nest or rerolls.", content::AMBER),
        S_POLISH => ("Light Polish", "+6% damage for this dive. Takes no slot.", content::CYAN),
        S_HPB => ("Added Core", "+18 max hull and a full heal.", content::LIME),
        _ => ("Guard Bubble", "Absorbs one full hit.", content::VIOLET),
    };
    Card {
        kind: CardKind::Special,
        id,
        lvl: 0,
        name: name.to_string(),
        desc: desc.to_string(),
        color,
        rarity: "REWARD",
        max: 0,
    }
}

struct PoolEntry {
    kind: CardKind,
    id: usize,
    lvl: u8,
    weight: f32,
}

fn to_card(e: PoolEntry) -> Card {
    match e.kind {
        CardKind::Weapon => {
            let d = &WEAPONS[e.id];
            Card {
                kind: e.kind, id: e.id, lvl: e.lvl,
                name: d.name.to_string(), desc: weapon_desc(e.id, e.lvl),
                color: d.color, max: d.max,
                rarity: if e.lvl == 1 { "NEW" } else if e.lvl >= 4 { "EPIC" } else { "RARE" },
            }
        }
        CardKind::Passive => {
            let d = &PASSIVES[e.id];
            Card {
                kind: e.kind, id: e.id, lvl: e.lvl,
                name: d.name.to_string(), desc: passive_desc(e.id, e.lvl),
                color: d.color, max: d.max,
                rarity: if e.lvl == 1 { "NEW" } else if e.lvl >= 4 { "EPIC" } else { "COMMON" },
            }
        }
        CardKind::Special => special_card(e.id),
    }
}

pub fn make_draft(p: &Player) -> Vec<Card> {
    let mut pool: Vec<PoolEntry> = Vec::new();
    let wc = p.weapon_count();
    let pc = p.passive_count();
    for id in 0..content::WEAPON_COUNT {
        let lvl = p.weapons[id].lvl;
        if lvl > 0 {
            if lvl < WEAPONS[id].max {
                pool.push(PoolEntry { kind: CardKind::Weapon, id, lvl: lvl + 1, weight: 11.0 });
            }
        } else if wc < WEAPON_SLOTS {
            pool.push(PoolEntry { kind: CardKind::Weapon, id, lvl: 1, weight: 8.0 });
        }
    }
    for id in 0..content::PASSIVE_COUNT {
        let lvl = p.passives[id];
        if lvl > 0 {
            if lvl < PASSIVES[id].max {
                pool.push(PoolEntry { kind: CardKind::Passive, id, lvl: lvl + 1, weight: 10.0 });
            }
        } else if pc < PASSIVE_SLOTS {
            pool.push(PoolEntry { kind: CardKind::Passive, id, lvl: 1, weight: 8.0 });
        }
    }
    if p.hp < p.max_hp * 0.72 {
        pool.push(PoolEntry { kind: CardKind::Special, id: S_HEAL, lvl: 0, weight: 9.0 });
    }
    pool.push(PoolEntry { kind: CardKind::Special, id: S_PEARL, lvl: 0, weight: 4.0 });
    pool.push(PoolEntry { kind: CardKind::Special, id: S_POLISH, lvl: 0, weight: 4.0 });
    let mut out = Vec::new();
    for _ in 0..3 {
        if pool.is_empty() {
            break;
        }
        let total: f32 = pool.iter().map(|e| e.weight).sum();
        let mut roll = rand_f(0.0, total);
        let mut idx = 0;
        for (j, e) in pool.iter().enumerate() {
            roll -= e.weight;
            if roll <= 0.0 {
                idx = j;
                break;
            }
        }
        out.push(to_card(pool.remove(idx)));
    }
    out
}

pub fn make_rewards() -> Vec<Card> {
    let mut ids = [S_HEAL, S_PEARL, S_POLISH, S_HPB, S_SHIELD];
    for i in (1..ids.len()).rev() {
        let j = rand_f(0.0, (i + 1) as f32) as usize;
        ids.swap(i, j.min(i));
    }
    ids.iter().take(3).map(|&id| special_card(id)).collect()
}

pub fn apply(card: &Card, p: &mut Player, run: &mut Run, world: &mut World) {
    match card.kind {
        CardKind::Weapon => {
            let w = &mut p.weapons[card.id];
            if w.lvl == 0 {
                *w = WeaponState {
                    lvl: 1, cd: 0.25,
                    ang: rand_f(0.0, TAU),
                    dir: if rand_f(0.0, 1.0) < 0.5 { 1.0 } else { -1.0 },
                };
            } else {
                w.lvl = (w.lvl + 1).min(WEAPONS[card.id].max);
            }
        }
        CardKind::Passive => {
            p.passives[card.id] = (p.passives[card.id] + 1).min(PASSIVES[card.id].max);
            p.recalc();
        }
        CardKind::Special => match card.id {
            S_HEAL => {
                p.heal(p.max_hp * 0.4);
                world.burst(p.pos, 20, content::OK, 150.0, 0.6, 5.0);
            }
            S_PEARL => {
                run.pearls += 25;
                world.burst(p.pos, 12, content::AMBER, 130.0, 0.5, 4.0);
            }
            S_POLISH => {
                p.polish += 1;
                p.recalc();
                world.burst(p.pos, 14, content::CYAN, 140.0, 0.5, 4.0);
            }
            S_HPB => {
                p.bonus_hp += 18.0;
                p.recalc();
                p.hp = p.max_hp;
                world.burst(p.pos, 18, content::LIME, 150.0, 0.6, 5.0);
            }
            _ => {
                p.shield += 1;
                world.burst(p.pos, 16, content::VIOLET, 150.0, 0.6, 5.0);
            }
        },
    }
}
