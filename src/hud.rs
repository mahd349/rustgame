// src/hud.rs
use macroquad::prelude::*;

use crate::content::{self, COMBO_WINDOW, SPECIES};
use crate::player::Player;
use crate::render::Renderer;
use crate::ui::{self, Rect};
use crate::util::{clampf, hex};
use crate::Run;

pub struct OverLayout {
    pub panel: Rect,
    pub stats: Vec<Rect>,
    pub retry: Rect,
    pub menu: Rect,
}

pub fn over_layout(sw: f32, sh: f32) -> OverLayout {
    let w = 620.0f32.min(sw * 0.94);
    let h = 430.0f32.min(sh * 0.92);
    let x = (sw - w) * 0.5;
    let y = (sh - h) * 0.5;
    let gap = 10.0;
    let cw = (w - 60.0 - gap * 2.0) / 3.0;
    let mut stats = Vec::new();
    for row in 0..2 {
        for col in 0..3 {
            stats.push((x + 30.0 + col as f32 * (cw + gap), y + 128.0 + row as f32 * 66.0, cw, 56.0));
        }
    }
    let bw = (w - 70.0) * 0.5;
    OverLayout {
        panel: (x, y, w, h),
        stats,
        retry: (x + 30.0, y + h - 74.0, bw, 48.0),
        menu: (x + 40.0 + bw, y + h - 74.0, bw, 48.0),
    }
}

pub fn draw(r: &mut Renderer, run: &Run, p: &Player, sw: f32, sh: f32) {
    ui::panel((12.0, 12.0, 252.0, 78.0), content::CYAN);
    let ratio = clampf(p.hp / p.max_hp, 0.0, 1.0);
    let rgb = if ratio <= 0.28 {
        content::RED
    } else if ratio <= 0.55 {
        content::AMBER
    } else {
        content::OK
    };
    ui::bar(24.0, 30.0, 228.0, 12.0, ratio, rgb, "HULL", &format!("{}/{}", p.hp.ceil() as i32, p.max_hp as i32));
    let def = &SPECIES[p.species];
    let dk = if p.dash_cd > 0.0 { 1.0 - p.dash_cd / def.dash_cd } else { 1.0 };
    ui::bar(24.0, 62.0, 228.0, 8.0, dk, content::VIOLET, "DASH", if dk >= 1.0 { "READY" } else { "..." });

    ui::panel((sw - 186.0, 12.0, 174.0, 100.0), content::CYAN);
    ui::text_right(&format!("WAVE {}", run.wave), sw - 24.0, 36.0, 19, hex(content::MAGENTA, 0.95));
    ui::text_right(&format!("SCORE {}", run.score), sw - 24.0, 58.0, 14, hex(content::PEARL, 0.95));
    ui::text_right(&format!("PEARLS {}", run.pearls), sw - 24.0, 78.0, 14, hex(content::AMBER, 0.95));
    ui::text_right(&format!("KILLS {}", run.kills), sw - 24.0, 98.0, 14, hex(content::SLATE, 0.95));

    let mult = run.mult();
    let mc = if mult >= 2.0 { content::MAGENTA } else { content::AMBER };
    ui::text_right(&format!("x{:.2}", mult), sw - 16.0, sh - 42.0, 26, hex(mc, 0.95));
    ui::bar(sw - 150.0, sh - 26.0, 134.0, 6.0, clampf(run.combo_t / COMBO_WINDOW, 0.0, 1.0), mc, "", "COMBO");

    ui::text_center("WASD swim | SPACE / click dash | ESC pause", sw * 0.5, sh - 14.0, 13, hex(content::DIM, 0.9));
    r.glow(sw - 100.0, sh - 52.0, 40.0, mc, 0.06);
}

pub fn banner(title: &str, sub: &str, k: f32, sw: f32, sh: f32) {
    let a = clampf(k * 1.6, 0.0, 1.0);
    let y = sh * 0.26;
    ui::text_center(title, sw * 0.5, y, 34, hex(content::PEARL, a));
    ui::text_center(sub, sw * 0.5, y + 26.0, 14, hex(content::CYAN, a * 0.9));
}

pub fn draw_over(run: &Run, l: &OverLayout, earned: u32, record: bool, mouse: Vec2) {
    let sw = screen_width();
    let sh = screen_height();
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.004, 0.02, 0.05, 0.72));
    ui::panel(l.panel, content::RED);
    let cx = l.panel.0 + l.panel.2 * 0.5;
    ui::text_center("THE LIGHT WENT OUT", cx, l.panel.1 + 52.0, 28, hex(content::RED, 0.95));
    ui::text_center(
        if record { "The trench had never seen a light like this." } else { "The dark took you, but it remembers." },
        cx,
        l.panel.1 + 78.0,
        13,
        hex(content::SLATE, 0.95),
    );
    if record {
        ui::text_center("NEW RECORD", cx, l.panel.1 + 104.0, 14, hex(content::AMBER, 0.95));
    }
    let mins = (run.time / 60.0) as i32;
    let secs = (run.time % 60.0) as i32;
    let vals = [
        ("WAVE", run.wave.to_string(), content::MAGENTA),
        ("SCORE", run.score.to_string(), content::AMBER),
        ("KILLS", run.kills.to_string(), content::PEARL),
        ("BEST CHAIN", run.best_combo.to_string(), content::LIME),
        ("TIME", format!("{:02}:{:02}", mins, secs), content::CYAN),
        ("PEARLS", format!("+{}", earned), content::AMBER),
    ];
    for (i, rc) in l.stats.iter().enumerate() {
        ui::panel(*rc, content::CYAN);
        let c = rc.0 + rc.2 * 0.5;
        ui::text_center(vals[i].0, c, rc.1 + 19.0, 10, hex(content::DIM, 1.0));
        ui::text_center(&vals[i].1, c, rc.1 + 44.0, 20, hex(vals[i].2, 0.95));
    }
    ui::button(l.retry, "DIVE AGAIN", content::CYAN, ui::contains(l.retry, mouse), true);
    ui::button(l.menu, "MENU", content::DIM, ui::contains(l.menu, mouse), false);
}
