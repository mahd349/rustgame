// src/hud.rs
use macroquad::prelude::*;

use crate::content::{self, COMBO_WINDOW};
use crate::draft::{Card, CardKind};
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

pub struct DraftLayout {
    pub panel: Rect,
    pub cards: Vec<Rect>,
    pub reroll: Rect,
}

pub fn draft_layout(sw: f32, sh: f32) -> DraftLayout {
    let narrow = sw < 780.0;
    let (cw, ch, gap) = if narrow { (sw * 0.86, 112.0, 10.0) } else { (230.0, 252.0, 16.0) };
    let pw = if narrow { cw + 32.0 } else { cw * 3.0 + gap * 2.0 + 48.0 };
    let head = 96.0;
    let foot = 64.0;
    let body = if narrow { (ch + gap) * 3.0 - gap } else { ch };
    let ph = (head + body + foot).min(sh - 16.0);
    let px = (sw - pw) * 0.5;
    let py = ((sh - ph) * 0.5).max(8.0);
    let mut cards = Vec::new();
    for i in 0..3 {
        if narrow {
            cards.push((px + 16.0, py + head + i as f32 * (ch + gap), cw, ch));
        } else {
            cards.push((px + 24.0 + i as f32 * (cw + gap), py + head, cw, ch));
        }
    }
    DraftLayout { panel: (px, py, pw, ph), cards, reroll: (px + pw * 0.5 - 120.0, py + ph - 52.0, 240.0, 40.0) }
}

pub struct WaveLayout {
    pub panel: Rect,
    pub stats: Vec<Rect>,
    pub cards: Vec<Rect>,
}

pub fn wave_layout(sw: f32, sh: f32) -> WaveLayout {
    let narrow = sw < 780.0;
    let (cw, ch, gap) = if narrow { (sw * 0.86, 104.0, 10.0) } else { (210.0, 208.0, 14.0) };
    let pw = if narrow { cw + 32.0 } else { cw * 3.0 + gap * 2.0 + 48.0 };
    let head = 92.0;
    let stat_h = if narrow { 116.0 } else { 62.0 };
    let body = if narrow { (ch + gap) * 3.0 - gap } else { ch };
    let ph = (head + stat_h + body + 26.0).min(sh - 16.0);
    let px = (sw - pw) * 0.5;
    let py = ((sh - ph) * 0.5).max(8.0);
    let mut stats = Vec::new();
    let sgap = 8.0;
    if narrow {
        let scw = (cw - sgap) * 0.5;
        for i in 0..4 {
            stats.push((px + 16.0 + (i % 2) as f32 * (scw + sgap), py + head + (i / 2) as f32 * 58.0, scw, 52.0));
        }
    } else {
        let scw = (pw - 48.0 - sgap * 3.0) / 4.0;
        for i in 0..4 {
            stats.push((px + 24.0 + i as f32 * (scw + sgap), py + head, scw, 52.0));
        }
    }
    let cy = py + head + stat_h + 8.0;
    let mut cards = Vec::new();
    for i in 0..3 {
        if narrow {
            cards.push((px + 16.0, cy + i as f32 * (ch + gap), cw, ch));
        } else {
            cards.push((px + 24.0 + i as f32 * (cw + gap), cy, cw, ch));
        }
    }
    WaveLayout { panel: (px, py, pw, ph), stats, cards }
}

pub fn draw(r: &mut Renderer, run: &Run, p: &Player, sw: f32, sh: f32) {
    draw_rectangle(0.0, 0.0, sw, 5.0, hex(0x05141e, 0.92));
    draw_rectangle(0.0, 0.0, sw * clampf(p.xp / p.need, 0.0, 1.0), 5.0, hex(content::CYAN, 0.9));

    ui::panel((12.0, 14.0, 252.0, 78.0), content::CYAN);
    let ratio = clampf(p.hp / p.max_hp, 0.0, 1.0);
    let rgb = if ratio <= 0.28 { content::RED } else if ratio <= 0.55 { content::AMBER } else { content::OK };
    ui::bar(24.0, 32.0, 228.0, 12.0, ratio, rgb, "HULL", &format!("{}/{}", p.hp.ceil() as i32, p.max_hp as i32));
    let dk = if p.dash_cd > 0.0 { 1.0 - p.dash_cd / p.stats.dash_cd } else { 1.0 };
    ui::bar(24.0, 64.0, 228.0, 8.0, dk, content::VIOLET, "DASH", if dk >= 1.0 { "READY" } else { "..." });

    ui::panel((sw - 186.0, 14.0, 174.0, 118.0), content::CYAN);
    ui::text_right(&format!("WAVE {}", run.wave), sw - 24.0, 38.0, 19, hex(content::MAGENTA, 0.95));
    ui::text_right(&format!("LEVEL {}", p.level), sw - 24.0, 60.0, 14, hex(content::LIME, 0.95));
    ui::text_right(&format!("SCORE {}", run.score), sw - 24.0, 80.0, 14, hex(content::PEARL, 0.95));
    ui::text_right(&format!("PEARLS {}", run.pearls), sw - 24.0, 100.0, 14, hex(content::AMBER, 0.95));
    ui::text_right(&format!("KILLS {}", run.kills), sw - 24.0, 120.0, 14, hex(content::SLATE, 0.95));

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

fn draw_card(r: &mut Renderer, rc: Rect, c: &Card, hover: bool, key: &str) {
    ui::panel(rc, c.color);
    if hover {
        r.glow(rc.0 + rc.2 * 0.5, rc.1 + rc.3 * 0.5, rc.2 * 0.5, c.color, 0.1);
        draw_rectangle_lines(rc.0, rc.1, rc.2, rc.3, 2.0, hex(c.color, 0.9));
    }
    draw_rectangle(rc.0 + 10.0, rc.1 + 10.0, 20.0, 20.0, hex(0x030e16, 0.85));
    draw_rectangle_lines(rc.0 + 10.0, rc.1 + 10.0, 20.0, 20.0, 1.0, hex(c.color, 0.6));
    ui::text_center(key, rc.0 + 20.0, rc.1 + 25.0, 12, hex(c.color, 0.95));
    ui::text_right(c.rarity, rc.0 + rc.2 - 12.0, rc.1 + 24.0, 10, hex(c.color, 0.9));
    draw_text(&c.name, rc.0 + 12.0, rc.1 + 48.0, 16, hex(content::PEARL, 0.98));
    let kind = match c.kind {
        CardKind::Weapon => "Weapon",
        CardKind::Passive => "Trait",
        CardKind::Special => "Special",
    };
    let sub = if c.max > 0 { format!("{} - Lv {}", kind, c.lvl) } else { kind.to_string() };
    draw_text(&sub, rc.0 + 12.0, rc.1 + 64.0, 11, hex(content::DIM, 1.0));
    let compact = rc.3 < 160.0;
    let max_lines = if compact { 2 } else { 5 };
    let mut y = rc.1 + 82.0;
    for line in ui::wrap(&c.desc, rc.2 - 24.0, 12).iter().take(max_lines) {
        draw_text(line, rc.0 + 12.0, y, 12, hex(content::SLATE, 0.95));
        y += 15.0;
    }
    if c.max > 0 && !compact {
        let pw = (rc.2 - 24.0) / c.max as f32 - 3.0;
        for i in 0..c.max {
            let x = rc.0 + 12.0 + i as f32 * (pw + 3.0);
            draw_rectangle(x, rc.1 + rc.3 - 16.0, pw, 4.0, hex(if i < c.lvl { c.color } else { 0x2a4356 }, if i < c.lvl { 0.95 } else { 0.5 }));
        }
    }
}

pub fn draw_draft(r: &mut Renderer, l: &DraftLayout, cards: &[Card], p: &Player, run: &Run, queue: u32, mouse: Vec2) {
    let sw = screen_width();
    let sh = screen_height();
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.004, 0.02, 0.05, 0.66));
    ui::panel(l.panel, content::LIME);
    let cx = l.panel.0 + l.panel.2 * 0.5;
    ui::text_center(&format!("MUTATION - LEVEL {}", p.level), cx, l.panel.1 + 34.0, 24, hex(content::LIME, 0.95));
    let sub = if queue > 1 { format!("{} mutations queued. The light reshapes.", queue) } else { "The light reshapes. Choose one.".to_string() };
    ui::text_center(&sub, cx, l.panel.1 + 56.0, 13, hex(content::SLATE, 0.95));
    ui::text_center(
        &format!("Weapons {}/{}   Traits {}/{}   Pearls {}", p.weapon_count(), content::WEAPON_SLOTS, p.passive_count(), content::PASSIVE_SLOTS, run.pearls),
        cx, l.panel.1 + 78.0, 12, hex(content::CYAN, 0.9),
    );
    for (i, rc) in l.cards.iter().enumerate() {
        if let Some(c) = cards.get(i) {
            draw_card(r, *rc, c, ui::contains(*rc, mouse), &format!("{}", i + 1));
        }
    }
    let label = if run.rerolls > 0 {
        format!("REROLL (FREE x{})", run.rerolls)
    } else {
        format!("REROLL - {} PEARLS", run.reroll_cost)
    };
    let afford = run.rerolls > 0 || run.pearls >= run.reroll_cost;
    ui::button(l.reroll, &label, if afford { content::VIOLET } else { content::DIM }, ui::contains(l.reroll, mouse), false);
}

pub fn draw_wave(r: &mut Renderer, l: &WaveLayout, cards: &[Card], run: &Run, p: &Player, bonus: u32, mouse: Vec2) {
    let sw = screen_width();
    let sh = screen_height();
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.004, 0.02, 0.05, 0.66));
    ui::panel(l.panel, content::CYAN);
    let cx = l.panel.0 + l.panel.2 * 0.5;
    ui::text_center(&format!("WAVE {} CLEARED", run.wave), cx, l.panel.1 + 34.0, 24, hex(content::CYAN, 0.95));
    ui::text_center(&format!("The trench breathes. +{} pearls, hull mended a little. Take a reward.", bonus), cx, l.panel.1 + 58.0, 13, hex(content::SLATE, 0.95));
    let best_mult = 1.0 + (run.best_combo as f32 * 0.04).min(2.0);
    let vals = [
        ("KILLS", run.wave_kills.to_string(), content::PEARL),
        ("SCORE", run.score.to_string(), content::AMBER),
        ("BEST CHAIN", format!("x{:.2}", best_mult), content::MAGENTA),
        ("HULL", format!("{}/{}", p.hp.ceil() as i32, p.max_hp as i32), content::OK),
    ];
    for (i, rc) in l.stats.iter().enumerate() {
        ui::panel(*rc, content::CYAN);
        let c = rc.0 + rc.2 * 0.5;
        ui::text_center(vals[i].0, c, rc.1 + 18.0, 10, hex(content::DIM, 1.0));
        ui::text_center(&vals[i].1, c, rc.1 + 42.0, 18, hex(vals[i].2, 0.95));
    }
    for (i, rc) in l.cards.iter().enumerate() {
        if let Some(c) = cards.get(i) {
            draw_card(r, *rc, c, ui::contains(*rc, mouse), &format!("{}", i + 1));
        }
    }
    ui::text_center("1 2 3 to pick", cx, l.panel.1 + l.panel.3 - 10.0, 11, hex(content::DIM, 0.9));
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
        cx, l.panel.1 + 78.0, 13, hex(content::SLATE, 0.95),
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
