// src/save.rs
use serde_json::{json, Value};

use crate::content::{MERCY_MAX, NEST, NEST_COUNT, SPECIES, UNLOCK_COST};

#[derive(Clone)]
pub struct Settings {
    pub shake: bool,
    pub quality: u8,
    pub auto_quality: bool,
    pub music: f32,
    pub sfx: f32,
    pub muted: bool,
}

#[derive(Clone)]
pub struct SaveData {
    pub pearls: u32,
    pub best_time: f32,
    pub best_wave: u32,
    pub best_score: u32,
    pub total_runs: u32,
    pub total_kills: u32,
    pub species: usize,
    pub difficulty: usize,
    pub settings: Settings,
    pub nest: [u8; NEST_COUNT],
    pub unlocked: [bool; 3],
    pub deaths_since_record: u32,
}

impl Default for SaveData {
    fn default() -> Self {
        Self {
            pearls: 0,
            best_time: 0.0,
            best_wave: 0,
            best_score: 0,
            total_runs: 0,
            total_kills: 0,
            species: 0,
            difficulty: 1,
            settings: Settings {
                shake: true,
                quality: 1,
                auto_quality: true,
                music: 0.55,
                sfx: 0.8,
                muted: false,
            },
            nest: [0; NEST_COUNT],
            unlocked: [true, false, false],
            deaths_since_record: 0,
        }
    }
}

const KEY: &str = "zharfa.save.v1";

impl SaveData {
    pub fn mercy(&self) -> u32 {
        self.deaths_since_record.min(MERCY_MAX)
    }

    pub fn load() -> Self {
        let mut s = Self::default();
        if let Some(raw) = read_platform(KEY) {
            if let Ok(v) = serde_json::from_str::<Value>(&raw) {
                s.pearls = v["pearls"].as_u64().unwrap_or(0) as u32;
                s.best_time = v["best_time"].as_f64().unwrap_or(0.0) as f32;
                s.best_wave = v["best_wave"].as_u64().unwrap_or(0) as u32;
                s.best_score = v["best_score"].as_u64().unwrap_or(0) as u32;
                s.total_runs = v["total_runs"].as_u64().unwrap_or(0) as u32;
                s.total_kills = v["total_kills"].as_u64().unwrap_or(0) as u32;
                s.species = (v["species"].as_u64().unwrap_or(0) as usize).min(SPECIES.len() - 1);
                s.difficulty = (v["difficulty"].as_u64().unwrap_or(1) as usize).min(crate::content::DIFFS.len() - 1);
                s.deaths_since_record = v["deaths"].as_u64().unwrap_or(0) as u32;
                let st = &v["settings"];
                s.settings.shake = st["shake"].as_bool().unwrap_or(true);
                s.settings.quality = (st["quality"].as_u64().unwrap_or(1) as u8).min(1);
                s.settings.auto_quality = st["auto"].as_bool().unwrap_or(true);
                s.settings.music = (st["music"].as_f64().unwrap_or(0.55) as f32).clamp(0.0, 1.0);
                s.settings.sfx = (st["sfx"].as_f64().unwrap_or(0.8) as f32).clamp(0.0, 1.0);
                s.settings.muted = st["muted"].as_bool().unwrap_or(false);
                for i in 0..NEST_COUNT {
                    s.nest[i] = (v["nest"][i].as_u64().unwrap_or(0) as u8).min(NEST[i].max);
                }
                for i in 0..3 {
                    s.unlocked[i] = v["unlocked"][i].as_bool().unwrap_or(i == 0);
                }
                s.unlocked[0] = true;
                if !s.unlocked[s.species] {
                    s.species = 0;
                }
            }
        }
        s
    }

    pub fn unlock(&mut self, i: usize) -> bool {
        if i >= 3 || self.unlocked[i] {
            return false;
        }
        let cost = UNLOCK_COST[i];
        if self.pearls < cost {
            return false;
        }
        self.pearls -= cost;
        self.unlocked[i] = true;
        self.persist();
        true
    }

    pub fn persist(&self) {
        let v = json!({
            "v": 1,
            "pearls": self.pearls,
            "best_time": self.best_time,
            "best_wave": self.best_wave,
            "best_score": self.best_score,
            "total_runs": self.total_runs,
            "total_kills": self.total_kills,
            "species": self.species,
            "difficulty": self.difficulty,
            "deaths": self.deaths_since_record,
            "nest": self.nest.to_vec(),
            "unlocked": self.unlocked.to_vec(),
            "settings": {
                "shake": self.settings.shake,
                "quality": self.settings.quality,
                "auto": self.settings.auto_quality,
                "music": self.settings.music,
                "sfx": self.settings.sfx,
                "muted": self.settings.muted,
            },
        });
        write_platform(KEY, &v.to_string());
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn read_platform(key: &str) -> Option<String> {
    std::fs::read_to_string(format!("{}.json", key)).ok()
}

#[cfg(not(target_arch = "wasm32"))]
fn write_platform(key: &str, data: &str) {
    let _ = std::fs::write(format!("{}.json", key), data);
}

// Web test builds keep progress for the session only; native builds persist to disk.
#[cfg(target_arch = "wasm32")]
fn read_platform(_key: &str) -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_platform(_key: &str, _data: &str) {}
