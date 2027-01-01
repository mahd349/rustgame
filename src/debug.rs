// src/debug.rs
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use macroquad::prelude::*;

use crate::content;
use crate::ui::{self, Rect};
use crate::util::{clampf, hex};

const CAP: usize = 240;

#[derive(Clone)]
struct Entry {
    level: u8,
    msg: String,
    hits: u32,
}

static LOG: Mutex<Vec<Entry>> = Mutex::new(Vec::new());
static OPEN: AtomicBool = AtomicBool::new(false);
static SCROLL: Mutex<f32> = Mutex::new(0.0);

#[derive(Clone, Copy, Default)]
pub struct Perf {
    pub fps: f32,
    pub ms: f32,
    pub steps: u32,
    pub enemies: usize,
    pub bullets: usize,
    pub ebullets: usize,
    pub pickups: usize,
    pub particles: usize,
    pub portals: usize,
    pub state: &'static str,
    pub wave: usize,
    pub level: u32,
}

static PERF: Mutex<Option<Perf>> = Mutex::new(None);

pub fn set_perf(p: Perf) {
    if let Ok(mut g) = PERF.lock() {
        *g = Some(p);
    }
}

pub fn push(level: u8, msg: impl Into<String>) {
    let msg = msg.into();
    if let Ok(mut g) = LOG.lock() {
        if let Some(last) = g.last_mut() {
            if last.level == level && last.msg == msg {
                last.hits += 1;
                return;
            }
        }
        g.push(Entry { level, msg, hits: 1 });
        if g.len() > CAP {
            g.remove(0);
        }
    }
    if level >= 2 {
        println!("[zharfa][error] {}", msg);
    }
}

pub fn info(msg: impl Into<String>) {
    push(0, msg);
}

pub fn warn(msg: impl Into<String>) {
    push(1, msg);
}

pub fn error(msg: impl Into<String>) {
    push(2, msg);
}

pub fn is_open() -> bool {
    OPEN.load(Ordering::Relaxed)
}

pub fn set_open(v: bool) {
    OPEN.store(v, Ordering::Relaxed);
}

pub fn toggle() {
    let v = !is_open();
    set_open(v);
    if v {
        if let Ok(mut s) = SCROLL.lock() {
            *s = 0.0;
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_file(name: &str, data: &str) -> bool {
    std::fs::write(name, data).is_ok()
}

#[cfg(target_arch = "wasm32")]
fn write_file(_name: &str, _data: &str) -> bool {
    false
}

#[cfg(not(target_arch = "wasm32"))]
fn read_file(name: &str) -> Option<String> {
    std::fs::read_to_string(name).ok()
}

#[cfg(target_arch = "wasm32")]
fn read_file(_name: &str) -> Option<String> {
    None
}

pub fn dump() -> String {
    let mut s = String::from("ZHARFA debug log\n");
    if let Ok(p) = PERF.lock() {
        if let Some(p) = p.as_ref() {
            s.push_str(&format!(
                "fps {:.0} | frame {:.1} ms | steps {} | state {} | wave {} | level {}\n",
                p.fps, p.ms, p.steps, p.state, p.wave, p.level
            ));
            s.push_str(&format!(
                "enemies {} | bullets {} | enemy shots {} | pickups {} | particles {} | portals {}\n",
                p.enemies, p.bullets, p.ebullets, p.pickups, p.particles, p.portals
            ));
        }
    }
    s.push_str("----\n");
    if let Ok(g) = LOG.lock() {
        for (i, e) in g.iter().enumerate() {
            let tag = match e.level {
                2 => "ERROR",
                1 => "WARN ",
                _ => "INFO ",
            };
            let rep = if e.hits > 1 { format!(" (x{})", e.hits) } else { String::new() };
            s.push_str(&format!("{:03} {} {}{}\n", i, tag, e.msg, rep));
        }
    }
    s
}

pub fn install() {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let place = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_else(|| "unknown location".to_string());
        let payload = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "non-string panic payload".to_string());
        let msg = format!("PANIC at {} -> {}", place, payload);
        error(msg.clone());
        write_file("zharfa-crash.txt", &format!("{}\n\n{}", msg, dump()));
        set_open(true);
        prev(info);
    }));
    if let Some(old) = read_file("zharfa-crash.txt") {
        let head: String = old.lines().take(3).collect::<Vec<_>>().join(" | ");
        push(2, format!("previous session crashed: {}", head));
        set_open(true);
    }
    info("debug console ready (F12)");
}

pub fn layout(sw: f32, sh: f32) -> (Rect, Rect, Rect, Rect, Rect) {
    let w = 780.0f32.min(sw - 20.0);
    let h = 520.0f32.min(sh - 20.0);
    let x = (sw - w) * 0.5;
    let y = (sh - h) * 0.5;
    let bw = (w - 56.0) / 4.0;
    let by = y + h - 52.0;
    (
        (x, y, w, h),
        (x + 16.0, by, bw, 38.0),
        (x + 16.0 + (bw + 8.0), by, bw, 38.0),
        (x + 16.0 + (bw + 8.0) * 2.0, by, bw, 38.0),
        (x + 16.0 + (bw + 8.0) * 3.0, by, bw, 38.0),
    )
}

pub fn hit_panel(p: Vec2) -> bool {
    if !is_open() {
        return false;
    }
    let (panel, ..) = layout(screen_width(), screen_height());
    ui::contains(panel, p)
}

/// Returns true when the click was consumed by the console.
pub fn interact(mouse: Vec2, click: bool, wheel: f32) -> Option<&'static str> {
    if !is_open() {
        return None;
    }
    let (panel, save, clear, restart, close) = layout(screen_width(), screen_height());
    if !ui::contains(panel, mouse) {
        return None;
    }
    if wheel.abs() > 0.01 {
        if let Ok(mut s) = SCROLL.lock() {
            *s = (*s + wheel * 34.0).max(0.0);
        }
    }
    if !click {
        return None;
    }
    if ui::contains(save, mouse) {
        let data = dump();
        if write_file("zharfa-debug.txt", &data) {
            info("log written to zharfa-debug.txt");
        } else {
            warn("file write unavailable on this platform; read the console on screen");
        }
        println!("{}", data);
        return Some("save");
    }
    if ui::contains(clear, mouse) {
        if let Ok(mut g) = LOG.lock() {
            g.clear();
        }
        info("log cleared");
        return Some("clear");
    }
    if ui::contains(restart, mouse) {
        return Some("restart");
    }
    if ui::contains(close, mouse) {
        set_open(false);
        return Some("close");
    }
    Some("block")
}

pub fn draw(mouse: Vec2) {
    if !is_open() {
        return;
    }
    let sw = screen_width();
    let sh = screen_height();
    let (panel, save, clear, restart, close) = layout(sw, sh);
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.004, 0.02, 0.05, 0.5));
    ui::panel(panel, content::AMBER);
    ui::text_center("DEBUG CONSOLE", panel.0 + panel.2 * 0.5, panel.1 + 28.0, 20, hex(content::AMBER, 0.95));
    ui::text_center("F12 closes - SAVE LOG writes zharfa-debug.txt next to the game", panel.0 + panel.2 * 0.5, panel.1 + 46.0, 11, hex(content::SLATE, 0.9));

    let perf = PERF.lock().ok().and_then(|g| *g).unwrap_or_default();
    let fps_col = if perf.fps >= 27.0 { content::OK } else if perf.fps >= 20.0 { content::AMBER } else { content::RED };
    let l1 = format!("FPS {:.0}   FRAME {:.1} ms   STEPS {}   STATE {}", perf.fps, perf.ms, perf.steps, perf.state);
    let l2 = format!(
        "WAVE {}   LV {}   enemies {}   shots {}/{}   pickups {}   parts {}   portals {}",
        perf.wave, perf.level, perf.enemies, perf.bullets, perf.ebullets, perf.pickups, perf.particles, perf.portals
    );
    draw_text(&l1, panel.0 + 16.0, panel.1 + 70.0, 13, hex(fps_col, 0.95));
    draw_text(&l2, panel.0 + 16.0, panel.1 + 88.0, 12, hex(content::SLATE, 0.95));

    let lx = panel.0 + 16.0;
    let ly = panel.1 + 100.0;
    let lw = panel.2 - 32.0;
    let lh = panel.3 - 164.0;
    draw_rectangle(lx, ly, lw, lh, hex(0x030d15, 0.9));
    draw_rectangle_lines(lx, ly, lw, lh, 1.0, hex(content::CYAN, 0.2));

    let entries: Vec<Entry> = LOG.lock().map(|g| g.clone()).unwrap_or_default();
    let row = 17.0;
    let visible = (lh / row).floor().max(1.0) as usize;
    let total = entries.len();
    let max_scroll = ((total.saturating_sub(visible)) as f32 * row).max(0.0);
    let scroll = {
        let mut s = SCROLL.lock().unwrap_or_else(|e| e.into_inner());
        *s = clampf(*s, 0.0, max_scroll);
        *s
    };
    let start = ((max_scroll - scroll) / row).floor() as usize;
    for i in 0..visible {
        let idx = start + i;
        if idx >= total {
            break;
        }
        let e = &entries[idx];
        let y = ly + 15.0 + i as f32 * row;
        let (tag, col) = match e.level {
            2 => ("ERR", content::RED),
            1 => ("WRN", content::AMBER),
            _ => ("INF", content::CYAN),
        };
        if e.level == 2 {
            draw_rectangle(lx + 1.0, y - 12.0, lw - 2.0, row, hex(content::RED, 0.09));
        }
        draw_text(&format!("{:03}", idx), lx + 6.0, y, 12, hex(content::DIM, 0.9));
        draw_text(tag, lx + 34.0, y, 12, hex(col, 0.95));
        let rep = if e.hits > 1 { format!("  x{}", e.hits) } else { String::new() };
        let text = format!("{}{}", e.msg, rep);
        let mut shown = text.clone();
        while measure_text(&shown, None, 12, 1.0).width > lw - 96.0 && shown.len() > 4 {
            shown.pop();
        }
        if shown.len() != text.len() {
            shown.push_str("...");
        }
        draw_text(&shown, lx + 66.0, y, 12, hex(if e.level == 2 { content::PEARL } else { content::SLATE }, 0.95));
    }
    if total == 0 {
        ui::text_center("no messages yet", lx + lw * 0.5, ly + lh * 0.5, 13, hex(content::DIM, 0.9));
    }
    // Scrollbar drawn in the game's own palette instead of a native widget.
    if max_scroll > 0.0 {
        let track_x = lx + lw - 7.0;
        draw_rectangle(track_x, ly + 2.0, 5.0, lh - 4.0, hex(0x0a2130, 0.9));
        let frac = visible as f32 / total as f32;
        let th = (lh - 4.0) * frac.max(0.08);
        let ty = ly + 2.0 + (lh - 4.0 - th) * (1.0 - scroll / max_scroll);
        let hover = mouse.x >= track_x - 3.0 && mouse.x <= track_x + 8.0 && mouse.y >= ly && mouse.y <= ly + lh;
        draw_rectangle(track_x, ty, 5.0, th, hex(if hover { content::AMBER } else { content::CYAN }, 0.85));
    }

    ui::button(save, "SAVE LOG", content::CYAN, ui::contains(save, mouse), true);
    ui::button(clear, "CLEAR", content::DIM, ui::contains(clear, mouse), false);
    ui::button(restart, "RESTART RUN", content::VIOLET, ui::contains(restart, mouse), false);
    ui::button(close, "CLOSE", content::AMBER, ui::contains(close, mouse), false);
}
