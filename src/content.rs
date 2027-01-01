// src/content.rs
pub const STEP: f32 = 1.0 / 30.0;
pub const CHUNK: f32 = 900.0;

pub const CYAN: u32 = 0x2ff2ff;
pub const TEAL: u32 = 0x0fb9cf;
pub const VIOLET: u32 = 0x8b5cff;
pub const AMBER: u32 = 0xffb43c;
pub const RED: u32 = 0xff3b5c;
pub const PEARL: u32 = 0xe8f7ff;
pub const SLATE: u32 = 0x8fb2c6;
pub const DIM: u32 = 0x5b7f93;
pub const OK: u32 = 0x57e39b;

pub struct SpeciesDef {
    pub name: &'static str,
    pub tag: &'static str,
    pub desc: &'static str,
    pub color: u32,
    pub hp: f32,
    pub speed: f32,
    pub dash_cd: f32,
    pub weapon: &'static str,
}

pub const SPECIES: [SpeciesDef; 3] = [
    SpeciesDef {
        name: "Lantern",
        tag: "Balanced",
        desc: "Steady light of the trench. Auto-spark, balanced hull, nimble dash.",
        color: 0x2ff2ff,
        hp: 100.0,
        speed: 236.0,
        dash_cd: 1.7,
        weapon: "Spark",
    },
    SpeciesDef {
        name: "Urchin",
        tag: "Heavy",
        desc: "Hard shell and orbiting bubbles. Slow, but very hard to kill.",
        color: 0xa6ff3d,
        hp: 152.0,
        speed: 198.0,
        dash_cd: 2.0,
        weapon: "Orbit",
    },
    SpeciesDef {
        name: "Dart",
        tag: "Swift",
        desc: "Fragile but lightning fast. Homing darts and frequent dashes.",
        color: 0xff3ea5,
        hp: 78.0,
        speed: 290.0,
        dash_cd: 1.15,
        weapon: "Darts",
    },
];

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
