// src/save.rs
use serde_json::{json, Value};

#[derive(Clone)]
pub struct Settings {
    pub shake: bool,
    pub quality: u8,
}

#[derive(Clone)]
pub struct SaveData {
    pub pearls: u32,
    pub best_time: f32,
    pub total_runs: u32,
    pub species: usize,
    pub difficulty: usize,
    pub settings: Settings,
}

impl Default for SaveData {
    fn default() -> Self {
        Self {
            pearls: 0,
            best_time: 0.0,
            total_runs: 0,
            species: 0,
            difficulty: 1,
            settings: Settings { shake: true, quality: 1 },
        }
    }
}

const KEY: &str = "zharfa.save.v1";

impl SaveData {
    pub fn load() -> Self {
        let mut s = Self::default();
        if let Some(raw) = read_platform(KEY) {
            if let Ok(v) = serde_json::from_str::<Value>(&raw) {
                s.pearls = v["pearls"].as_u64().unwrap_or(0) as u32;
                s.best_time = v["best_time"].as_f64().unwrap_or(0.0) as f32;
                s.total_runs = v["total_runs"].as_u64().unwrap_or(0) as u32;
                s.species = (v["species"].as_u64().unwrap_or(0) as usize).min(crate::content::SPECIES.len() - 1);
                s.difficulty = (v["difficulty"].as_u64().unwrap_or(1) as usize).min(crate::content::DIFFS.len() - 1);
                s.settings.shake = v["settings"]["shake"].as_bool().unwrap_or(true);
                s.settings.quality = (v["settings"]["quality"].as_u64().unwrap_or(1) as u8).min(1);
            }
        }
        s
    }

    pub fn persist(&self) {
        let v = json!({
            "v": 1,
            "pearls": self.pearls,
            "best_time": self.best_time,
            "total_runs": self.total_runs,
            "species": self.species,
            "difficulty": self.difficulty,
            "settings": { "shake": self.settings.shake, "quality": self.settings.quality },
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
