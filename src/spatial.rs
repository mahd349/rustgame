// src/spatial.rs
use std::collections::HashMap;

use macroquad::prelude::*;

pub struct Spatial {
    cell: f32,
    map: HashMap<(i32, i32), Vec<usize>>,
}

impl Spatial {
    pub fn new(cell: f32) -> Self {
        Self { cell, map: HashMap::new() }
    }

    pub fn rebuild(&mut self, points: &[Vec2]) {
        for bucket in self.map.values_mut() {
            bucket.clear();
        }
        for (i, p) in points.iter().enumerate() {
            self.map.entry(self.key(*p)).or_default().push(i);
        }
        self.map.retain(|_, v| !v.is_empty());
    }

    fn key(&self, p: Vec2) -> (i32, i32) {
        ((p.x / self.cell).floor() as i32, (p.y / self.cell).floor() as i32)
    }

    pub fn query(&self, p: Vec2, r: f32, out: &mut Vec<usize>) {
        out.clear();
        let a = self.key(vec2(p.x - r, p.y - r));
        let b = self.key(vec2(p.x + r, p.y + r));
        for cy in a.1..=b.1 {
            for cx in a.0..=b.0 {
                if let Some(bucket) = self.map.get(&(cx, cy)) {
                    out.extend_from_slice(bucket);
                }
            }
        }
    }
}
