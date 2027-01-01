// src/content.rs
pub const STEP: f32 = 1.0 / 30.0;
pub const CHUNK: f32 = 900.0;

pub const CYAN: u32 = 0x2ff2ff;
pub const TEAL: u32 = 0x0fb9cf;
pub const VIOLET: u32 = 0x8b5cff;
pub const MAGENTA: u32 = 0xff3ea5;
pub const LIME: u32 = 0xa6ff3d;
pub const AMBER: u32 = 0xffb43c;
pub const YELLOW: u32 = 0xffe66b;
pub const RED: u32 = 0xff3b5c;
pub const PEARL: u32 = 0xe8f7ff;
pub const SLATE: u32 = 0x8fb2c6;
pub const DIM: u32 = 0x5b7f93;
pub const OK: u32 = 0x57e39b;

pub const PLAYER_RADIUS: f32 = 15.0;
pub const DASH_DAMAGE: f32 = 16.0;
pub const CRIT_MULT: f32 = 2.2;
pub const COMBO_WINDOW: f32 = 2.7;
pub const MAX_ENEMIES: usize = 110;
pub const MAX_EBULLETS: usize = 320;
pub const MAX_BULLETS: usize = 160;
pub const LEASH: f32 = 1250.0;
pub const SPAWN_MIN: f32 = 520.0;
pub const SPAWN_MAX: f32 = 860.0;
pub const WEAPON_SLOTS: usize = 6;
pub const PASSIVE_SLOTS: usize = 6;

pub const W_SPARK: usize = 0;
pub const W_ORBIT: usize = 1;
pub const W_NOVA: usize = 2;
pub const W_CHAIN: usize = 3;
pub const W_BEAM: usize = 4;
pub const W_DARTS: usize = 5;
pub const W_MINES: usize = 6;
pub const W_LANCE: usize = 7;
pub const WEAPON_COUNT: usize = 8;

pub const P_MIGHT: usize = 0;
pub const P_HASTE: usize = 1;
pub const P_SWIFT: usize = 2;
pub const P_VITAL: usize = 3;
pub const P_REGEN: usize = 4;
pub const P_MAGNET: usize = 5;
pub const P_CRIT: usize = 6;
pub const P_ARMOR: usize = 7;
pub const P_DASH: usize = 8;
pub const P_GREED: usize = 9;
pub const P_PIERCE: usize = 10;
pub const P_THORNS: usize = 11;
pub const PASSIVE_COUNT: usize = 12;

pub const S_HEAL: usize = 0;
pub const S_PEARL: usize = 1;
pub const S_POLISH: usize = 2;
pub const S_HPB: usize = 3;
pub const S_SHIELD: usize = 4;

#[derive(Clone, Copy)]
pub struct WeaponDef {
    pub name: &'static str,
    pub color: u32,
    pub max: u8,
}

pub const WEAPONS: [WeaponDef; WEAPON_COUNT] = [
    WeaponDef { name: "Spark", color: CYAN, max: 5 },
    WeaponDef { name: "Companion Bubbles", color: OK, max: 5 },
    WeaponDef { name: "Pulse", color: VIOLET, max: 5 },
    WeaponDef { name: "Chain Lightning", color: YELLOW, max: 5 },
    WeaponDef { name: "Rotating Beam", color: MAGENTA, max: 5 },
    WeaponDef { name: "Homing Darts", color: 0x7ef9ff, max: 5 },
    WeaponDef { name: "Light Mines", color: LIME, max: 5 },
    WeaponDef { name: "Piercing Lance", color: AMBER, max: 5 },
];

#[derive(Clone, Copy)]
pub struct PassiveDef {
    pub name: &'static str,
    pub color: u32,
    pub max: u8,
}

pub const PASSIVES: [PassiveDef; PASSIVE_COUNT] = [
    PassiveDef { name: "Light Fury", color: RED, max: 5 },
    PassiveDef { name: "Fire Haste", color: CYAN, max: 5 },
    PassiveDef { name: "Nimble Fin", color: LIME, max: 5 },
    PassiveDef { name: "Big Core", color: OK, max: 5 },
    PassiveDef { name: "Light Regen", color: OK, max: 5 },
    PassiveDef { name: "Deep Pull", color: VIOLET, max: 5 },
    PassiveDef { name: "Critical Strike", color: AMBER, max: 5 },
    PassiveDef { name: "Hard Scale", color: 0x5f95c4, max: 5 },
    PassiveDef { name: "Sharp Dash", color: 0xc04bff, max: 5 },
    PassiveDef { name: "Trench Greed", color: AMBER, max: 5 },
    PassiveDef { name: "Sharp Tip", color: 0x7ef9ff, max: 5 },
    PassiveDef { name: "Thorn Reflect", color: MAGENTA, max: 5 },
];

#[derive(Clone, Copy)]
pub struct SpeciesDef {
    pub name: &'static str,
    pub tag: &'static str,
    pub desc: &'static str,
    pub color: u32,
    pub hp: f32,
    pub speed: f32,
    pub dash_cd: f32,
    pub magnet: f32,
    pub crit: f32,
    pub armor: f32,
    pub weapon: &'static str,
    pub weapon_id: usize,
}

pub const SPECIES: [SpeciesDef; 3] = [
    SpeciesDef {
        name: "Lantern",
        tag: "Balanced",
        desc: "Steady light of the trench. Auto-bolt, balanced hull, nimble dash.",
        color: CYAN,
        hp: 100.0,
        speed: 236.0,
        dash_cd: 1.7,
        magnet: 96.0,
        crit: 0.0,
        armor: 0.0,
        weapon: "Spark",
        weapon_id: W_SPARK,
    },
    SpeciesDef {
        name: "Urchin",
        tag: "Heavy",
        desc: "Hard shell and orbiting bubbles. Slow, but very hard to kill.",
        color: LIME,
        hp: 152.0,
        speed: 198.0,
        dash_cd: 2.0,
        magnet: 112.0,
        crit: 0.0,
        armor: 0.12,
        weapon: "Orbit",
        weapon_id: W_ORBIT,
    },
    SpeciesDef {
        name: "Dart",
        tag: "Swift",
        desc: "Fragile but lightning fast. Homing darts, high crit, frequent dashes.",
        color: MAGENTA,
        hp: 78.0,
        speed: 290.0,
        dash_cd: 1.15,
        magnet: 86.0,
        crit: 0.10,
        armor: 0.0,
        weapon: "Darts",
        weapon_id: W_DARTS,
    },
];

#[derive(Clone, Copy)]
pub struct DiffDef {
    pub name: &'static str,
    pub hp: f32,
    pub dmg: f32,
    pub count: f32,
    pub score: f32,
}

pub const DIFFS: [DiffDef; 3] = [
    DiffDef { name: "Calm", hp: 0.78, dmg: 0.75, count: 0.85, score: 0.8 },
    DiffDef { name: "Normal", hp: 1.0, dmg: 1.0, count: 1.0, score: 1.0 },
    DiffDef { name: "Abyss", hp: 1.35, dmg: 1.25, count: 1.2, score: 1.55 },
];

pub const E_DRIFTER: usize = 0;
pub const E_DARTER: usize = 1;
pub const E_SPLITTER: usize = 2;
pub const E_SPITTER: usize = 3;
pub const E_SHELLBACK: usize = 4;
pub const E_BLOOMER: usize = 5;
pub const E_LURKER: usize = 6;
pub const E_HERDER: usize = 7;
pub const E_MINI: usize = 8;

#[derive(Clone, Copy)]
pub struct EnemyDef {
    pub name: &'static str,
    pub info: &'static str,
    pub color: u32,
    pub hp: f32,
    pub speed: f32,
    pub dmg: f32,
    pub radius: f32,
    pub score: u32,
    pub xp: u32,
    pub min_wave: usize,
    pub weight: f32,
    pub armor: f32,
    pub kb: f32,
    pub child: bool,
}

pub const ENEMIES: [EnemyDef; 9] = [
    EnemyDef {
        name: "Drifter", info: "Slow flock. Harmless alone, lethal as a crowd.",
        color: VIOLET, hp: 20.0, speed: 66.0, dmg: 8.0, radius: 13.0,
        score: 10, xp: 1, min_wave: 1, weight: 10.0, armor: 0.0, kb: 1.0, child: false,
    },
    EnemyDef {
        name: "Darter", info: "Locks a red line, then lunges in a straight burst.",
        color: RED, hp: 16.0, speed: 200.0, dmg: 13.0, radius: 11.0,
        score: 14, xp: 2, min_wave: 2, weight: 7.0, armor: 0.0, kb: 1.1, child: false,
    },
    EnemyDef {
        name: "Splitter", info: "Breaks into two faster shards when killed.",
        color: LIME, hp: 38.0, speed: 58.0, dmg: 10.0, radius: 17.0,
        score: 18, xp: 3, min_wave: 3, weight: 6.0, armor: 0.0, kb: 0.9, child: false,
    },
    EnemyDef {
        name: "Spitter", info: "Keeps its distance and throws glowing spines.",
        color: AMBER, hp: 30.0, speed: 54.0, dmg: 10.0, radius: 14.0,
        score: 20, xp: 3, min_wave: 4, weight: 6.0, armor: 0.0, kb: 1.0, child: false,
    },
    EnemyDef {
        name: "Shellback", info: "Heavy plating. Soaks damage and shrugs off knockback.",
        color: 0x5f95c4, hp: 100.0, speed: 44.0, dmg: 17.0, radius: 25.0,
        score: 32, xp: 6, min_wave: 6, weight: 5.0, armor: 0.35, kb: 0.22, child: false,
    },
    EnemyDef {
        name: "Bloomer", info: "Detonates after death. Leave the warning ring.",
        color: MAGENTA, hp: 34.0, speed: 76.0, dmg: 12.0, radius: 16.0,
        score: 24, xp: 4, min_wave: 7, weight: 5.0, armor: 0.0, kb: 1.0, child: false,
    },
    EnemyDef {
        name: "Lurker", info: "Fades into the dark, then ambushes from close range.",
        color: 0x7ef9ff, hp: 46.0, speed: 150.0, dmg: 18.0, radius: 18.0,
        score: 30, xp: 5, min_wave: 8, weight: 4.0, armor: 0.1, kb: 0.8, child: false,
    },
    EnemyDef {
        name: "Herder", info: "Circles at range, speeds up its pack and calls strays.",
        color: OK, hp: 40.0, speed: 92.0, dmg: 9.0, radius: 15.0,
        score: 28, xp: 4, min_wave: 9, weight: 4.0, armor: 0.0, kb: 1.0, child: false,
    },
    EnemyDef {
        name: "Shard", info: "Fast fragment born from a splitter.",
        color: 0xc8ff6e, hp: 12.0, speed: 110.0, dmg: 6.0, radius: 9.0,
        score: 6, xp: 1, min_wave: 99, weight: 0.0, armor: 0.0, kb: 1.2, child: true,
    },
];

pub fn wave_count(n: usize, mul: f32) -> usize {
    (((10.0 + n as f32 * 4.5) * mul).round() as usize).min(90)
}

pub fn wave_duration(n: usize) -> f32 {
    (8.0 + n as f32 * 2.0).min(34.0)
}

pub fn hp_scale(n: usize) -> f32 {
    1.0 + 0.2 * n.saturating_sub(1) as f32
}

pub fn dmg_scale(n: usize) -> f32 {
    1.0 + 0.035 * n.saturating_sub(1) as f32
}

pub fn elite_chance(n: usize) -> f32 {
    (0.01 + n as f32 * 0.012).min(0.17)
}
