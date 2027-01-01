// src/hud.rs
use macroquad::prelude::*;

use crate::content::{self, COMBO_WINDOW, ITEMS, PASSIVES, WEAPONS};
use crate::draft::{Card, CardKind};
use crate::enemy::Enemy;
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
    let w = 640.0f32.min(sw * 0.94);
    let h = 452.0f32.min(sh * 0.94);
    let x = (sw - w) * 0.5;
    let y = (sh - h) * 0.5;
    let gap = 10.0;
    let cw = (w - 60.0 - gap * 2.0) / 3.0;
    let mut stats = Vec::new();
    for row in 0..2 {
        for col in 0..3 {
            stats.push((x + 30.0 + col as f32 * (cw + gap), y + 140.0 + row as f32 * 66.0, cw, 56.0));
        }
    }
    let bw = (w - 70.0) * 0.5;
    OverLayout { panel: (x, y, w, h), stats, retry: (x + 30.0, y + h - 74.0, bw, 48.0), menu: (x + 40.0 + bw, y + h - 74.0, bw, 48.0) }
}

// src/hud.rs — append these two functions

pub fn top_buttons(sw: f32, _sh: f32) -> Vec<Rect> {
    vec![(sw - 104.0, 140.0, 40.0, 40.0), (sw - 56.0, 140.0, 40.0, 40.0)]
}

pub fn draw_top_buttons(r: &mut Renderer, rects: &[Rect], muted: bool, mouse: Vec2) {
    for (i, rc) in rects.iter().enumerate() {
        let hover = ui::contains(*rc, mouse);
        let accent = if i == 0 { if muted { content::RED } else { content::CYAN } } else { content::AMBER };
        ui::icon_button(*rc, if i == 0 { if muted { 1 } else { 0 } } else { 2 }, accent, hover);
        if hover {
            r.glow(rc.0 + rc.2 * 0.5, rc.1 + rc.3 * 0.5, 26.0, accent, 0.12);
        }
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

pub fn potion_slots(sw: f32, sh: f32) -> Vec<Rect> {
    let narrow = sw < 780.0;
    let s = if narrow { 44.0 } else { 54.0 };
    let y = sh - s - 34.0;
    (0..3).map(|i| (14.0 + i as f32 * (s + 8.0), y, s, s)).collect()
}

pub fn draw(r: &mut Renderer, run: &Run, p: &Player, boss: Option<&Enemy>, sw: f32, sh: f32, mouse: Vec2) {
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
    ui::text_right(&format!("RELICS {}", p.relics), sw - 24.0, 120.0, 14, hex(content::YELLOW, 0.95));

    if let Some(b) = boss {
        let def = &content::ENEMIES[b.kind];
        let bw = 460.0f32.min(sw * 0.52);
        let bx = (sw - bw) * 0.5;
        ui::panel((bx - 10.0, 14.0, bw + 20.0, 52.0), content::RED);
        ui::text_center(def.name, sw * 0.5, 34.0, 17, hex(content::PEARL, 0.98));
        ui::text_right(&format!("PHASE {}", b.phase), bx + bw, 34.0, 11, hex(content::RED, 0.95));
        draw_rectangle(bx, 44.0, bw, 12.0, hex(0x0a0d16, 0.95));
        let k = clampf(b.hp / b.max_hp, 0.0, 1.0);
        draw_rectangle(bx, 44.0, bw * k, 12.0, hex(if b.phase >= 3 { content::RED } else { content::MAGENTA }, 0.92));
        for seg in 1..3 {
            let x = bx + bw * (seg as f32 / 3.0);
            draw_line(x, 44.0, x, 56.0, 1.4, hex(0x02060d, 0.8));
        }
        draw_rectangle_lines(bx, 44.0, bw, 12.0, 1.0, hex(content::RED, 0.4));
        r.glow(sw * 0.5, 50.0, bw * 0.4, content::RED, 0.05);
    }

    for (i, rc) in potion_slots(sw, sh).iter().enumerate() {
        let def = &ITEMS[i];
        let count = p.potions[i];
        let hover = ui::contains(*rc, mouse);
        ui::panel(*rc, if count > 0 { def.color } else { content::DIM });
        if hover && count > 0 {
            r.glow(rc.0 + rc.2 * 0.5, rc.1 + rc.3 * 0.5, rc.2 * 0.6, def.color, 0.12);
        }
        let cx = rc.0 + rc.2 * 0.5;
        let cy = rc.1 + rc.3 * 0.5;
        let a = if count > 0 { 0.95 } else { 0.35 };
        draw_rectangle(cx - 4.0, cy - 13.0, 8.0, 6.0, hex(def.color, a));
        draw_triangle(vec2(cx - 10.0, cy + 11.0), vec2(cx + 10.0, cy + 11.0), vec2(cx, cy - 7.0), hex(def.color, a * 0.8));
        draw_text(def.key, rc.0 + 5.0, rc.1 + 13.0, 11, hex(content::DIM, 1.0));
        ui::text_right(&count.to_string(), rc.0 + rc.2 - 5.0, rc.1 + rc.3 - 5.0, 13, hex(if count > 0 { content::PEARL } else { content::DIM }, 0.95));
        if i == 1 && p.rage_t > 0.0 {
            draw_rectangle(rc.0, rc.1 + rc.3 - 3.0, rc.2 * (p.rage_t / 8.0), 3.0, hex(def.color, 0.9));
        }
        if i == 2 && p.ward_t > 0.0 {
            draw_rectangle(rc.0, rc.1 + rc.3 - 3.0, rc.2 * (p.ward_t / 10.0), 3.0, hex(def.color, 0.9));
        }
    }

    let mult = run.mult();
    let mc = if mult >= 2.0 { content::MAGENTA } else { content::AMBER };
    ui::text_right(&format!("x{:.2}", mult), sw - 16.0, sh - 42.0, 26, hex(mc, 0.95));
    ui::bar(sw - 150.0, sh - 26.0, 134.0, 6.0, clampf(run.combo_t / COMBO_WINDOW, 0.0, 1.0), mc, "", "COMBO");
    ui::text_center("WASD swim | SPACE dash | Q E F potions | I inventory | F12 debug", sw * 0.5, sh - 12.0, 12, hex(content::DIM, 0.9));
    r.glow(sw - 100.0, sh - 52.0, 40.0, mc, 0.06);
}

pub fn banner(title: &str, sub: &str, k: f32, sw: f32, sh: f32) {
    let a = clampf(k * 1.6, 0.0, 1.0);
    let y = sh * 0.32;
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
    let label = if run.rerolls > 0 { format!("REROLL (FREE x{})", run.rerolls) } else { format!("REROLL - {} PEARLS", run.reroll_cost) };
    let afford = run.rerolls > 0 || run.pearls >= run.reroll_cost;
    ui::button(l.reroll, &label, if afford { content::VIOLET } else { content::DIM }, ui::contains(l.reroll, mouse), false);
}

pub fn draw_wave(r: &mut Renderer, l: &WaveLayout, cards: &[Card], run: &Run, p: &Player, bonus: u32, mouse: Vec2) {
    let sw = screen_width();
    let sh = screen_height();
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.004, 0.02, 0.05, 0.66));
    let boss_wave = run.boss_down > 0;
    ui::panel(l.panel, if boss_wave { content::AMBER } else { content::CYAN });
    let cx = l.panel.0 + l.panel.2 * 0.5;
    let title = if boss_wave { format!("{} FALLS", run.boss_name.to_uppercase()) } else { format!("WAVE {} CLEARED", run.wave) };
    ui::text_center(&title, cx, l.panel.1 + 34.0, 24, hex(if boss_wave { content::AMBER } else { content::CYAN }, 0.95));
    ui::text_center(&format!("+{} pearls. Take a reward and dive deeper.", bonus), cx, l.panel.1 + 58.0, 13, hex(content::SLATE, 0.95));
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

pub fn inventory_layout(sw: f32, sh: f32) -> Rect {
    let w = 660.0f32.min(sw * 0.94);
    let h = 470.0f32.min(sh * 0.94);
    ((sw - w) * 0.5, (sh - h) * 0.5, w, h)
}

pub fn draw_inventory(r: &mut Renderer, rc: Rect, p: &Player, run: &Run) {
    let sw = screen_width();
    let sh = screen_height();
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.004, 0.02, 0.05, 0.72));
    ui::panel(rc, content::CYAN);
    let cx = rc.0 + rc.2 * 0.5;
    ui::text_center("INVENTORY", cx, rc.1 + 32.0, 22, hex(content::CYAN, 0.95));
    ui::text_center("I or ESC closes", cx, rc.1 + 50.0, 11, hex(content::DIM, 1.0));
    let colw = (rc.2 - 48.0) * 0.5;
    let lx = rc.0 + 18.0;
    let rx = rc.0 + 30.0 + colw;
    let mut y = rc.1 + 76.0;
    draw_text("WEAPONS", lx, y, 13, hex(content::AMBER, 0.95));
    y += 18.0;
    for id in 0..content::WEAPON_COUNT {
        let w = p.weapons[id];
        if w.lvl == 0 {
            continue;
        }
        let def = &WEAPONS[id];
        draw_text(def.name, lx, y, 12, hex(content::PEARL, 0.95));
        for k in 0..def.max {
            draw_rectangle(lx + colw - 60.0 + k as f32 * 11.0, y - 8.0, 8.0, 4.0, hex(if k < w.lvl { def.color } else { 0x2a4356 }, 0.9));
        }
        y += 17.0;
    }
    y += 8.0;
    draw_text("TRAITS", lx, y, 13, hex(content::LIME, 0.95));
    y += 18.0;
    for id in 0..content::PASSIVE_COUNT {
        let l = p.passives[id];
        if l == 0 {
            continue;
        }
        let def = &PASSIVES[id];
        draw_text(def.name, lx, y, 12, hex(content::PEARL, 0.95));
        for k in 0..def.max {
            draw_rectangle(lx + colw - 60.0 + k as f32 * 11.0, y - 8.0, 8.0, 4.0, hex(if k < l { def.color } else { 0x2a4356 }, 0.9));
        }
        y += 17.0;
    }

    let mut y = rc.1 + 76.0;
    draw_text("POTIONS", rx, y, 13, hex(content::MAGENTA, 0.95));
    y += 18.0;
    for (i, def) in ITEMS.iter().enumerate() {
        draw_text(&format!("{}  x{}", def.name, p.potions[i]), rx, y, 12, hex(def.color, 0.95));
        ui::text_right(def.key, rx + colw, y, 12, hex(content::DIM, 1.0));
        y += 16.0;
        for line in ui::wrap(def.desc, colw, 11).iter().take(2) {
            draw_text(line, rx, y, 11, hex(content::SLATE, 0.9));
            y += 13.0;
        }
        y += 4.0;
    }
    y += 6.0;
    draw_text(&format!("RELICS  x{}", p.relics), rx, y, 13, hex(content::YELLOW, 0.95));
    y += 16.0;
    draw_text("+8 hull and +4% damage each", rx, y, 11, hex(content::SLATE, 0.9));
    y += 22.0;
    draw_text("DIVE STATS", rx, y, 13, hex(content::CYAN, 0.95));
    y += 18.0;
    let rows = [
        format!("Damage x{:.2}", p.stats.dmg_mul),
        format!("Fire rate x{:.2}", 1.0 / p.stats.rate_mul),
        format!("Speed {:.0}", p.stats.speed),
        format!("Crit {:.0}%   Armor {:.0}%", p.stats.crit * 100.0, p.stats.armor * 100.0),
        format!("Pull {:.0}   Greed +{:.0}%", p.stats.magnet, p.stats.greed * 100.0),
        format!("Dash {:.2}s   Bonus {:.0}", p.stats.dash_cd, p.stats.dash_dmg),
        format!("Kills {}   Best chain {}", run.kills, run.best_combo),
    ];
    for line in rows {
        draw_text(&line, rx, y, 12, hex(content::PEARL, 0.9));
        y += 16.0;
    }
    if run.mercy > 0 {
        ui::text_center(&format!("Tide's Mercy active: level {}", run.mercy), cx, rc.1 + rc.3 - 14.0, 12, hex(content::OK, 0.9));
    }
    r.glow(cx, rc.1 + 30.0, 90.0, content::CYAN, 0.05);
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
    if run.mercy > 0 {
        ui::text_center(&format!("Tide's Mercy rises to {} - the next dive is kinder.", (run.mercy + 1).min(content::MERCY_MAX)), cx, l.panel.1 + 124.0, 12, hex(content::OK, 0.9));
    }
    let mins = (run.time / 60.0) as i32;
    let secs = (run.time % 60.0) as i32;
    let vals = [
        ("WAVE", run.wave.to_string(), content::MAGENTA),
        ("SCORE", run.score.to_string(), content::AMBER),
        ("KILLS", run.kills.to_string(), content::PEARL),
        ("BOSSES", run.boss_total.to_string(), content::RED),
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
