// src/help.rs
use std::sync::Mutex;

use macroquad::prelude::*;

use crate::content::{self, ENEMIES};
use crate::ui::{self, Rect};
use crate::util::{clampf, hex};

static SCROLL: Mutex<f32> = Mutex::new(0.0);

pub struct Layout {
    pub panel: Rect,
    pub view: Rect,
    pub track: Rect,
    pub back: Rect,
}

const KEYS: [(&str, &str); 10] = [
    ("W A S D", "Swim. Arrow keys work too."),
    ("SPACE", "Dash. Brief invulnerability and contact damage."),
    ("CLICK", "Dash toward the pointer."),
    ("1 2 3", "Pick a mutation or reward card."),
    ("R", "Reroll the draft. Costs pearls after free ones."),
    ("Q E F", "Kelp Tonic, Blood Brine, Pearl Ward."),
    ("I / TAB", "Inventory: weapons, traits, potions, live stats."),
    ("ESC / P", "Pause and settings."),
    ("M / H", "Mute everything / open this guide."),
    ("F12", "Debug console. SAVE LOG writes a file to send."),
];

const RULES: [(&str, &str); 5] = [
    ("Chain", "Kills in a row raise the score multiplier up to x3. Taking a hit resets it."),
    ("Dash", "You take no damage mid-dash. Dash through charges, then punish the recovery."),
    ("Pearls", "Spend on rerolls during a dive, or bank them for the nest between dives."),
    ("Every 5 waves", "A guardian wakes with its own health bar and three phases."),
    ("Mercy", "Dying without a record weakens the trench and raises drops. It stays winnable."),
];

pub fn layout(sw: f32, sh: f32) -> Layout {
    let w = 900.0f32.min(sw * 0.94);
    let h = 700.0f32.min(sh - 24.0);
    let x = (sw - w) * 0.5;
    let y = ((sh - h) * 0.5).max(8.0);
    let view = (x + 20.0, y + 88.0, w - 52.0, h - 88.0 - 64.0);
    Layout {
        panel: (x, y, w, h),
        view,
        track: (x + w - 24.0, view.1, 8.0, view.3),
        back: (x + w * 0.5 - 110.0, y + h - 52.0, 220.0, 40.0),
    }
}

fn walk(x: f32, y0: f32, w: f32, draw: bool) -> f32 {
    let mut y = y0;
    let intro = "Weapons fire on their own. Your skill is positioning, dash timing and the mutations you choose. Survive the waves, break the guardians, and carry pearls back to the nest.";
    for line in ui::wrap(intro, w, 13) {
        if draw {
            draw_text(&line, x, y + 12.0, 13, hex(content::SLATE, 0.95));
        }
        y += 17.0;
    }
    y += 12.0;
    if draw {
        ui::section("CONTROLS", x, y + 12.0, content::CYAN);
    }
    y += 24.0;
    for (k, d) in KEYS {
        if draw {
            ui::key_row((x, y, w, 26.0), k, d);
        }
        y += 30.0;
    }
    y += 8.0;
    if draw {
        ui::section("GOLDEN RULES", x, y + 12.0, content::AMBER);
    }
    y += 24.0;
    for (k, d) in RULES {
        if draw {
            draw_text(k, x, y + 12.0, 13, hex(content::AMBER, 0.95));
        }
        y += 17.0;
        for line in ui::wrap(d, w, 12) {
            if draw {
                draw_text(&line, x, y + 11.0, 12, hex(content::SLATE, 0.92));
            }
            y += 15.0;
        }
        y += 8.0;
    }
    y += 6.0;
    if draw {
        ui::section("BESTIARY", x, y + 12.0, content::MAGENTA);
    }
    y += 24.0;
    for e in ENEMIES.iter().filter(|e| !e.child) {
        if draw {
            draw_circle(x + 6.0, y + 8.0, 6.0, hex(e.color, 0.95));
            draw_text(e.name, x + 20.0, y + 13.0, 13, hex(content::PEARL, 0.96));
            if e.boss {
                let nw = measure_text(e.name, None, 13, 1.0).width;
                draw_text("GUARDIAN", x + 28.0 + nw, y + 13.0, 10, hex(content::RED, 0.95));
            }
        }
        y += 18.0;
        for line in ui::wrap(e.info, w - 20.0, 12) {
            if draw {
                draw_text(&line, x + 20.0, y + 11.0, 12, hex(content::DIM, 0.95));
            }
            y += 15.0;
        }
        y += 9.0;
    }
    y - y0
}

pub fn content_height(w: f32) -> f32 {
    walk(0.0, 0.0, w, false)
}

fn max_scroll(l: &Layout) -> f32 {
    (content_height(l.view.2) - l.view.3).max(0.0)
}

pub fn interact(l: &Layout, mouse: Vec2, click: bool, down: bool, wheel: f32) -> bool {
    let max = max_scroll(l);
    if wheel.abs() > 0.01 && ui::contains(l.view, mouse) {
        if let Ok(mut s) = SCROLL.lock() {
            *s = clampf(*s - wheel * 42.0, 0.0, max);
        }
    }
    if down && ui::contains(l.track, mouse) {
        let f = clampf((mouse.y - l.track.1) / l.track.3, 0.0, 1.0);
        if let Ok(mut s) = SCROLL.lock() {
            *s = f * max;
        }
    }
    click && ui::contains(l.back, mouse)
}

pub fn draw(l: &Layout, mouse: Vec2) {
    let sw = screen_width();
    let sh = screen_height();
    let bg = hex(0x061520, 1.0);
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.004, 0.02, 0.05, 0.78));
    draw_rectangle(l.panel.0, l.panel.1, l.panel.2, l.panel.3, bg);
    let scroll = {
        let mut s = SCROLL.lock().unwrap_or_else(|e| e.into_inner());
        *s = clampf(*s, 0.0, max_scroll(l));
        *s
    };
    walk(l.view.0, l.view.1 - scroll, l.view.2, true);
    // No scissor in this renderer: opaque masks hide the overflow above and below.
    draw_rectangle(l.panel.0, l.panel.1, l.panel.2, l.view.1 - l.panel.1, bg);
    let bottom = l.view.1 + l.view.3;
    draw_rectangle(l.panel.0, bottom, l.panel.2, l.panel.1 + l.panel.3 - bottom, bg);
    draw_rectangle_lines(l.panel.0, l.panel.1, l.panel.2, l.panel.3, 1.5, hex(content::CYAN, 0.3));
    let cx = l.panel.0 + l.panel.2 * 0.5;
    ui::text_center("GUIDE TO THE TRENCH", cx, l.panel.1 + 36.0, 24, hex(content::CYAN, 0.95));
    ui::text_center("Scroll with the wheel or drag the bar. H or ESC closes.", cx, l.panel.1 + 58.0, 12, hex(content::SLATE, 0.9));
    draw_line(l.panel.0 + 20.0, l.view.1 - 8.0, l.panel.0 + l.panel.2 - 20.0, l.view.1 - 8.0, 1.0, hex(content::CYAN, 0.18));
    let total = content_height(l.view.2);
    let max = max_scroll(l);
    ui::scrollbar(l.track, l.view.3 / total.max(1.0), if max > 0.0 { scroll / max } else { 0.0 }, ui::contains(l.track, mouse));
    ui::button(l.back, "BACK", content::CYAN, ui::contains(l.back, mouse), true);
}
