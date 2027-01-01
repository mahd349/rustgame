// src/settings.rs
use macroquad::prelude::*;

use crate::content;
use crate::render::Renderer;
use crate::save::Settings;
use crate::ui::{self, Rect};
use crate::util::{clampf, hex};

pub struct Layout {
    pub panel: Rect,
    pub music: Rect,
    pub sfx: Rect,
    pub music_track: Rect,
    pub sfx_track: Rect,
    pub mute: Rect,
    pub shake: Rect,
    pub q_low: Rect,
    pub q_high: Rect,
    pub q_auto: Rect,
    pub guide: Rect,
    pub resume: Rect,
    pub restart: Rect,
    pub quit: Rect,
}

pub enum Action {
    None,
    Music(f32),
    Sfx(f32),
    Mute,
    Shake,
    Quality(u8, bool),
    Guide,
    Resume,
    Restart,
    Quit,
}

pub fn layout(sw: f32, sh: f32) -> Layout {
    let w = 480.0f32.min(sw * 0.94);
    let h = 540.0f32.min(sh - 16.0);
    let k = h / 540.0;
    let x = (sw - w) * 0.5;
    let y = ((sh - h) * 0.5).max(8.0);
    let row = |off: f32, height: f32| (x + 24.0, y + off * k, w - 48.0, height * k);
    let half = (w - 58.0) * 0.5;
    let third = (w - 68.0) / 3.0;
    let music = row(72.0, 44.0);
    let sfx = row(120.0, 44.0);
    let track = |r: Rect| (r.0 + r.2 - 138.0f32.min(r.2 * 0.42) - 52.0, r.1 + 4.0, 138.0f32.min(r.2 * 0.42), r.3 - 8.0);
    Layout {
        panel: (x, y, w, h),
        music_track: track(music),
        sfx_track: track(sfx),
        music,
        sfx,
        mute: (x + 24.0, y + 172.0 * k, half, 40.0 * k),
        shake: (x + 34.0 + half, y + 172.0 * k, half, 40.0 * k),
        q_low: (x + 24.0, y + 240.0 * k, third, 34.0 * k),
        q_high: (x + 34.0 + third, y + 240.0 * k, third, 34.0 * k),
        q_auto: (x + 44.0 + third * 2.0, y + 240.0 * k, third, 34.0 * k),
        guide: row(288.0, 38.0),
        resume: row(336.0, 46.0),
        restart: row(392.0, 42.0),
        quit: row(444.0, 42.0),
    }
}

pub fn interact(l: &Layout, mouse: Vec2, down: bool, click: bool) -> Action {
    if down {
        if ui::contains(l.music_track, mouse) {
            return Action::Music(clampf((mouse.x - l.music_track.0) / l.music_track.2, 0.0, 1.0));
        }
        if ui::contains(l.sfx_track, mouse) {
            return Action::Sfx(clampf((mouse.x - l.sfx_track.0) / l.sfx_track.2, 0.0, 1.0));
        }
    }
    if !click {
        return Action::None;
    }
    if ui::contains(l.mute, mouse) {
        return Action::Mute;
    }
    if ui::contains(l.shake, mouse) {
        return Action::Shake;
    }
    if ui::contains(l.q_low, mouse) {
        return Action::Quality(0, false);
    }
    if ui::contains(l.q_high, mouse) {
        return Action::Quality(1, false);
    }
    if ui::contains(l.q_auto, mouse) {
        return Action::Quality(1, true);
    }
    if ui::contains(l.guide, mouse) {
        return Action::Guide;
    }
    if ui::contains(l.resume, mouse) {
        return Action::Resume;
    }
    if ui::contains(l.restart, mouse) {
        return Action::Restart;
    }
    if ui::contains(l.quit, mouse) {
        return Action::Quit;
    }
    Action::None
}

pub fn draw(r: &mut Renderer, l: &Layout, s: &Settings, effective: u8, mouse: Vec2) {
    let sw = screen_width();
    let sh = screen_height();
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.004, 0.02, 0.05, 0.66));
    ui::panel(l.panel, content::CYAN);
    let cx = l.panel.0 + l.panel.2 * 0.5;
    ui::text_center("PAUSED", cx, l.panel.1 + 34.0, 26, hex(content::CYAN, 0.95));
    ui::text_center("The trench waits.", cx, l.panel.1 + 56.0, 13, hex(content::SLATE, 0.9));
    ui::slider_row(l.music, "Trench music", s.music, content::VIOLET, mouse);
    ui::slider_row(l.sfx, "Effects", s.sfx, content::CYAN, mouse);
    ui::toggle(l.mute, "Mute all", s.muted, content::RED, ui::contains(l.mute, mouse));
    ui::toggle(l.shake, "Camera shake", s.shake, content::VIOLET, ui::contains(l.shake, mouse));
    draw_text("QUALITY", l.panel.0 + 24.0, l.q_low.1 - 8.0, 11, hex(content::DIM, 1.0));
    let auto_label = if s.auto_quality { format!("AUTO ({})", if effective == 0 { "LOW" } else { "HIGH" }) } else { "AUTO".to_string() };
    ui::button(l.q_low, "LOW", content::CYAN, ui::contains(l.q_low, mouse), !s.auto_quality && s.quality == 0);
    ui::button(l.q_high, "HIGH", content::CYAN, ui::contains(l.q_high, mouse), !s.auto_quality && s.quality == 1);
    ui::button(l.q_auto, &auto_label, content::LIME, ui::contains(l.q_auto, mouse), s.auto_quality);
    ui::button(l.guide, "GUIDE AND BESTIARY", content::AMBER, ui::contains(l.guide, mouse), false);
    ui::button(l.resume, "RESUME", content::CYAN, ui::contains(l.resume, mouse), true);
    ui::button(l.restart, "RESTART DIVE", content::VIOLET, ui::contains(l.restart, mouse), false);
    ui::button(l.quit, "QUIT TO MENU", content::RED, ui::contains(l.quit, mouse), false);
    ui::text_center("M mute | H guide | F12 debug", cx, l.panel.1 + l.panel.3 - 14.0, 11, hex(content::DIM, 0.9));
    r.glow(cx, l.panel.1 + 30.0, 110.0, content::CYAN, 0.05);
}
