// src/nest.rs
use macroquad::prelude::*;

use crate::content::{self, NEST, NEST_COUNT, SPECIES, UNLOCK_COST};
use crate::render::Renderer;
use crate::save::SaveData;
use crate::ui::{self, Rect};
use crate::util::hex;

pub struct NestLayout {
    pub panel: Rect,
    pub cards: Vec<Rect>,
    pub species: Vec<Rect>,
    pub back: Rect,
}

pub fn layout(sw: f32, sh: f32) -> NestLayout {
    let narrow = sw < 900.0;
    let cols = if narrow { 2 } else { 4 };
    let cw = if narrow { (sw * 0.92 - 40.0 - 12.0) / 2.0 } else { 196.0 };
    let ch = 118.0;
    let rows = (NEST_COUNT + cols - 1) / cols;
    let pw = if narrow { sw * 0.92 } else { cw * cols as f32 + 12.0 * (cols as f32 - 1.0) + 48.0 };
    let head = 92.0;
    let spec_h = 96.0;
    let ph = (head + rows as f32 * (ch + 12.0) + spec_h + 74.0).min(sh - 16.0);
    let px = (sw - pw) * 0.5;
    let py = ((sh - ph) * 0.5).max(8.0);
    let mut cards = Vec::new();
    for i in 0..NEST_COUNT {
        let c = i % cols;
        let r = i / cols;
        cards.push((px + 24.0 + c as f32 * (cw + 12.0), py + head + r as f32 * (ch + 12.0), cw, ch));
    }
    let sy = py + head + rows as f32 * (ch + 12.0) + 6.0;
    let scw = (pw - 48.0 - 20.0) / 3.0;
    let species = (0..3).map(|i| (px + 24.0 + i as f32 * (scw + 10.0), sy, scw, spec_h - 16.0)).collect();
    NestLayout { panel: (px, py, pw, ph), cards, species, back: (px + pw * 0.5 - 110.0, py + ph - 52.0, 220.0, 40.0) }
}

pub fn buy(save: &mut SaveData, id: usize) -> bool {
    if id >= NEST_COUNT {
        return false;
    }
    let lvl = save.nest[id];
    if lvl >= NEST[id].max {
        return false;
    }
    let cost = content::nest_cost(id, lvl);
    if save.pearls < cost {
        return false;
    }
    save.pearls -= cost;
    save.nest[id] += 1;
    save.persist();
    true
}

pub fn draw(r: &mut Renderer, l: &NestLayout, save: &SaveData, mouse: Vec2) {
    let sw = screen_width();
    let sh = screen_height();
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.004, 0.02, 0.05, 0.78));
    ui::panel(l.panel, content::AMBER);
    let cx = l.panel.0 + l.panel.2 * 0.5;
    ui::text_center("THE NEST", cx, l.panel.1 + 36.0, 26, hex(content::AMBER, 0.95));
    ui::text_center("Permanent growth bought with pearls. It carries into every dive.", cx, l.panel.1 + 58.0, 13, hex(content::SLATE, 0.95));
    ui::text_center(&format!("{} pearls", save.pearls), cx, l.panel.1 + 80.0, 15, hex(content::PEARL, 0.95));

    for (i, rc) in l.cards.iter().enumerate() {
        let def = &NEST[i];
        let lvl = save.nest[i];
        let maxed = lvl >= def.max;
        let cost = content::nest_cost(i, lvl);
        let afford = save.pearls >= cost;
        let hover = ui::contains(*rc, mouse);
        ui::panel(*rc, if maxed { content::OK } else { def.color });
        if hover && !maxed {
            r.glow(rc.0 + rc.2 * 0.5, rc.1 + rc.3 * 0.5, rc.2 * 0.5, def.color, 0.09);
            draw_rectangle_lines(rc.0, rc.1, rc.2, rc.3, 2.0, hex(def.color, 0.85));
        }
        draw_text(def.name, rc.0 + 12.0, rc.1 + 24.0, 15, hex(def.color, 0.95));
        let mut y = rc.1 + 42.0;
        for line in ui::wrap(def.desc, rc.2 - 24.0, 12).iter().take(2) {
            draw_text(line, rc.0 + 12.0, y, 12, hex(content::SLATE, 0.95));
            y += 15.0;
        }
        let pw = (rc.2 - 24.0) / def.max as f32 - 3.0;
        for k in 0..def.max {
            let x = rc.0 + 12.0 + k as f32 * (pw + 3.0);
            draw_rectangle(x, rc.1 + rc.3 - 38.0, pw, 4.0, hex(if k < lvl { def.color } else { 0x2a4356 }, 0.9));
        }
        let label = if maxed { "MAXED".to_string() } else { format!("{} pearls", cost) };
        let col = if maxed { content::OK } else if afford { content::AMBER } else { content::DIM };
        draw_rectangle(rc.0 + 12.0, rc.1 + rc.3 - 28.0, rc.2 - 24.0, 20.0, hex(col, 0.14));
        draw_rectangle_lines(rc.0 + 12.0, rc.1 + rc.3 - 28.0, rc.2 - 24.0, 20.0, 1.0, hex(col, 0.5));
        ui::text_center(&label, rc.0 + rc.2 * 0.5, rc.1 + rc.3 - 13.0, 12, hex(col, 0.95));
    }

    for (i, rc) in l.species.iter().enumerate() {
        let def = &SPECIES[i];
        let open = save.unlocked[i];
        let cost = UNLOCK_COST[i];
        let hover = ui::contains(*rc, mouse);
        ui::panel(*rc, if open { def.color } else { content::DIM });
        draw_text(def.name, rc.0 + 12.0, rc.1 + 24.0, 15, hex(if open { def.color } else { content::DIM }, 0.95));
        draw_text(def.tag, rc.0 + 12.0, rc.1 + 42.0, 11, hex(content::DIM, 1.0));
        let label = if open { "UNLOCKED".to_string() } else { format!("Unlock: {} pearls", cost) };
        let col = if open { content::OK } else if save.pearls >= cost { content::AMBER } else { content::DIM };
        if hover && !open {
            draw_rectangle_lines(rc.0, rc.1, rc.2, rc.3, 2.0, hex(content::AMBER, 0.8));
        }
        ui::text_center(&label, rc.0 + rc.2 * 0.5, rc.1 + rc.3 - 12.0, 12, hex(col, 0.95));
    }
    ui::button(l.back, "BACK", content::CYAN, ui::contains(l.back, mouse), true);
}
