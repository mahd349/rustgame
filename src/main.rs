// src/main.rs
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod content;
mod player;
mod render;
mod save;
mod ui;
mod util;
mod world;

use macroquad::prelude::*;

use content::{DIFFS, SPECIES, STEP};
use player::Player;
use render::Renderer;
use save::SaveData;
use util::{clampf, damp, hex, rand_f};
use world::World;

fn window_conf() -> Conf {
    Conf {
        window_title: "Zharfa - Light of the Last Trench".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: false,
        ..Default::default()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Menu,
    Playing,
    Paused,
}

pub struct FrameInput {
    pub axis: Vec2,
    pub dash: bool,
    pub pause: bool,
    pub confirm: bool,
    pub digit: Option<usize>,
    pub mouse: Vec2,
    pub click: bool,
}

struct App {
    state: State,
    save: SaveData,
    world: World,
    player: Player,
    renderer: Renderer,
    cam: Vec2,
    shake: f32,
    t: f32,
    run_time: f32,
}

impl App {
    fn new() -> Self {
        let save = SaveData::load();
        let quality = save.settings.quality;
        Self {
            state: State::Menu,
            world: World::new(quality),
            player: Player::new(save.species, vec2(0.0, 0.0)),
            renderer: Renderer::new(),
            cam: vec2(0.0, 0.0),
            shake: 0.0,
            t: 0.0,
            run_time: 0.0,
            save,
        }
    }

    fn zoom(&self) -> f32 {
        clampf(screen_width().min(screen_height()) / 720.0, 0.62, 1.3)
    }

    fn start_run(&mut self) {
        self.player = Player::new(self.save.species, vec2(0.0, 0.0));
        self.cam = self.player.pos;
        self.run_time = 0.0;
        self.world.clear_particles();
        self.state = State::Playing;
    }

    fn bank_run(&mut self) {
        self.save.total_runs += 1;
        if self.run_time > self.save.best_time {
            self.save.best_time = self.run_time;
        }
        self.save.persist();
    }

    fn update(&mut self, dt: f32, input: &FrameInput) {
        self.t += dt;
        self.shake = damp(self.shake, 0.0, 6.0, dt);
        match self.state {
            State::Menu => {
                self.cam = vec2((self.t * 0.05).sin() * 240.0, (self.t * 0.04).cos() * 180.0);
                self.world.update(dt, self.cam, self.t);
                let layout = ui::menu_layout(screen_width(), screen_height());
                if input.click {
                    for (i, r) in layout.species.iter().enumerate() {
                        if ui::contains(*r, input.mouse) {
                            self.save.species = i;
                            self.save.persist();
                        }
                    }
                    for (i, r) in layout.diff.iter().enumerate() {
                        if ui::contains(*r, input.mouse) {
                            self.save.difficulty = i;
                            self.save.persist();
                        }
                    }
                }
                if let Some(d) = input.digit {
                    if d < SPECIES.len() {
                        self.save.species = d;
                        self.save.persist();
                    }
                }
                if input.confirm || (input.click && ui::contains(layout.start, input.mouse)) {
                    self.start_run();
                }
            }
            State::Playing => {
                if input.pause {
                    self.state = State::Paused;
                    return;
                }
                self.run_time += dt;
                if self.player.update(dt, input, &mut self.world) && self.save.settings.shake {
                    self.shake = (self.shake + 3.0).min(10.0);
                }
                let look = vec2(self.player.face.cos(), self.player.face.sin()) * 42.0;
                self.cam.x = damp(self.cam.x, self.player.pos.x + look.x, 6.0, dt);
                self.cam.y = damp(self.cam.y, self.player.pos.y + look.y, 6.0, dt);
                self.world.update(dt, self.cam, self.t);
            }
            State::Paused => {
                self.world.update_ambient(dt, self.t);
                if input.pause || input.confirm {
                    self.state = State::Playing;
                    return;
                }
                let layout = ui::pause_layout(screen_width(), screen_height());
                if input.click {
                    if ui::contains(layout.resume, input.mouse) {
                        self.state = State::Playing;
                    } else if ui::contains(layout.quit, input.mouse) {
                        self.bank_run();
                        self.state = State::Menu;
                    } else if ui::contains(layout.shake, input.mouse) {
                        self.save.settings.shake = !self.save.settings.shake;
                        self.save.persist();
                    } else if ui::contains(layout.quality, input.mouse) {
                        self.save.settings.quality = 1 - self.save.settings.quality;
                        self.world.set_quality(self.save.settings.quality);
                        self.save.persist();
                    }
                }
            }
        }
    }

    fn render(&mut self) {
        let sw = screen_width();
        let sh = screen_height();
        let zoom = self.zoom();
        let mut cam = self.cam;
        if self.shake > 0.2 && self.save.settings.shake {
            cam += vec2(rand_f(-self.shake, self.shake), rand_f(-self.shake, self.shake));
        }
        self.renderer.background();
        self.renderer.rays(self.t, if self.save.settings.quality == 0 { 3 } else { 5 });
        self.world.draw_snow(false);
        self.world.draw_whale(&mut self.renderer);
        self.world.draw(&mut self.renderer, cam, zoom, self.t);
        if self.state != State::Menu {
            self.player.draw(&mut self.renderer, cam, zoom, self.t);
        }
        self.world.draw_particles(&mut self.renderer, cam, zoom);
        self.world.draw_snow(true);
        self.renderer.vignette();
        match self.state {
            State::Menu => self.draw_menu(sw, sh),
            State::Playing => self.draw_hud(sw, sh),
            State::Paused => {
                self.draw_hud(sw, sh);
                self.draw_pause(sw, sh);
            }
        }
    }

    fn draw_menu(&mut self, sw: f32, sh: f32) {
        let layout = ui::menu_layout(sw, sh);
        let mouse: Vec2 = mouse_position().into();
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.004, 0.02, 0.05, 0.55));
        let size = clampf(sw * 0.085, 44.0, 92.0);
        let title_y = sh * 0.15;
        self.renderer.glow(sw * 0.5, title_y - size * 0.3, size * 1.5, content::CYAN, 0.2);
        ui::title("ZHARFA", sw * 0.5, title_y, size);
        ui::text_center(
            "Light of the last trench. Survive the dark, one wave at a time.",
            sw * 0.5,
            title_y + 24.0,
            15,
            hex(content::SLATE, 0.9),
        );
        for (i, r) in layout.species.iter().enumerate() {
            ui::species_card(&mut self.renderer, *r, &SPECIES[i], self.save.species == i, ui::contains(*r, mouse));
        }
        for (i, r) in layout.diff.iter().enumerate() {
            ui::diff_button(*r, &DIFFS[i], self.save.difficulty == i, ui::contains(*r, mouse));
        }
        ui::button(layout.start, "DIVE IN", content::CYAN, ui::contains(layout.start, mouse), true);
        let best = self.save.best_time;
        let vals = [
            ("BEST TIME", format!("{:02}:{:02}", (best / 60.0) as i32, (best % 60.0) as i32)),
            ("DIVES", self.save.total_runs.to_string()),
            ("PEARLS", self.save.pearls.to_string()),
        ];
        for (i, r) in layout.records.iter().enumerate() {
            ui::record(*r, vals[i].0, &vals[i].1);
        }
        ui::text_center(
            "WASD swim | SPACE dash | ESC pause | 1-3 species",
            sw * 0.5,
            sh - 12.0,
            12,
            hex(content::DIM, 0.9),
        );
    }

    fn draw_hud(&mut self, sw: f32, sh: f32) {
        let p = &self.player;
        ui::panel((12.0, 12.0, 252.0, 78.0), content::CYAN);
        let hp_ratio = clampf(p.hp / p.max_hp, 0.0, 1.0);
        let hp_rgb = if hp_ratio <= 0.28 {
            content::RED
        } else if hp_ratio <= 0.55 {
            content::AMBER
        } else {
            content::OK
        };
        ui::bar(24.0, 30.0, 228.0, 12.0, hp_ratio, hp_rgb, "HULL", &format!("{}/{}", p.hp.ceil() as i32, p.max_hp as i32));
        let def = &SPECIES[p.species];
        let dk = if p.dash_cd > 0.0 { 1.0 - p.dash_cd / def.dash_cd } else { 1.0 };
        ui::bar(24.0, 62.0, 228.0, 8.0, dk, content::VIOLET, "DASH", if dk >= 1.0 { "READY" } else { "..." });
        let mins = (self.run_time / 60.0) as i32;
        let secs = (self.run_time % 60.0) as i32;
        let depth = (40.0 + self.player.pos.y * 0.1).max(0.0) as i32;
        ui::text_right(&format!("{:02}:{:02}", mins, secs), sw - 16.0, 30.0, 20, hex(content::PEARL, 0.95));
        ui::text_right(&format!("-{} m", depth), sw - 16.0, 52.0, 14, hex(content::SLATE, 0.9));
        ui::text_center("WASD swim | SPACE dash | ESC pause", sw * 0.5, sh - 14.0, 13, hex(content::DIM, 0.9));
    }

    fn draw_pause(&mut self, sw: f32, sh: f32) {
        let l = ui::pause_layout(sw, sh);
        let mouse: Vec2 = mouse_position().into();
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.004, 0.02, 0.05, 0.6));
        ui::panel(l.panel, content::CYAN);
        ui::text_center("PAUSED", l.panel.0 + l.panel.2 * 0.5, l.panel.1 + 44.0, 26, hex(content::CYAN, 0.95));
        ui::text_center("The trench waits.", l.panel.0 + l.panel.2 * 0.5, l.panel.1 + 66.0, 13, hex(content::SLATE, 0.9));
        ui::button(l.resume, "RESUME", content::CYAN, ui::contains(l.resume, mouse), true);
        ui::button(l.quit, "QUIT TO MENU", content::RED, ui::contains(l.quit, mouse), false);
        let shake_lbl = format!("Screen shake: {}", if self.save.settings.shake { "ON" } else { "OFF" });
        ui::button(l.shake, &shake_lbl, content::VIOLET, ui::contains(l.shake, mouse), false);
        let q_lbl = format!("Quality: {}", if self.save.settings.quality == 0 { "LOW" } else { "HIGH" });
        ui::button(l.quality, &q_lbl, content::VIOLET, ui::contains(l.quality, mouse), false);
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut app = App::new();
    let mut acc = 0.0f32;
    let mut pending_dash = false;
    let mut pending_pause = false;
    let mut pending_confirm = false;
    let mut pending_click = false;
    let mut pending_mouse = vec2(0.0, 0.0);
    let mut pending_digit: Option<usize> = None;
    let mut joy: Option<(u64, Vec2, Vec2)> = None;

    loop {
        let dt = get_frame_time().min(0.1);
        // Edge events are captured every display frame so 30 Hz sim steps never drop a press.
        if is_key_pressed(KeyCode::Space) {
            pending_dash = true;
        }
        if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P) {
            pending_pause = true;
        }
        if is_key_pressed(KeyCode::Enter) {
            pending_confirm = true;
        }
        if is_key_pressed(KeyCode::Key1) {
            pending_digit = Some(0);
        }
        if is_key_pressed(KeyCode::Key2) {
            pending_digit = Some(1);
        }
        if is_key_pressed(KeyCode::Key3) {
            pending_digit = Some(2);
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            pending_click = true;
            pending_mouse = mouse_position().into();
        }
        for touch in touches() {
            match touch.phase {
                TouchPhase::Started => {
                    if app.state == State::Playing && touch.position.x < screen_width() * 0.5 {
                        joy = Some((touch.id, touch.position, touch.position));
                    } else if app.state == State::Playing {
                        pending_dash = true;
                    } else {
                        pending_click = true;
                        pending_mouse = touch.position;
                    }
                }
                TouchPhase::Moved => {
                    if let Some((id, origin, _)) = joy {
                        if id == touch.id {
                            joy = Some((id, origin, touch.position));
                        }
                    }
                }
                TouchPhase::Ended | TouchPhase::Cancelled => {
                    if let Some((id, _, _)) = joy {
                        if id == touch.id {
                            joy = None;
                        }
                    }
                }
            }
        }
        acc += dt;
        let mut stepped = false;
        let mut steps = 0;
        while acc >= STEP && steps < 2 {
            let mut axis = vec2(0.0, 0.0);
            if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
                axis.x -= 1.0;
            }
            if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
                axis.x += 1.0;
            }
            if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
                axis.y -= 1.0;
            }
            if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
                axis.y += 1.0;
            }
            if let Some((_, origin, current)) = joy {
                axis += (current - origin) / 52.0;
            }
            if axis.length() > 1.0 {
                axis = axis.normalize();
            }
            let input = FrameInput {
                axis,
                dash: pending_dash,
                pause: pending_pause,
                confirm: pending_confirm,
                digit: pending_digit,
                mouse: if pending_click { pending_mouse } else { mouse_position().into() },
                click: pending_click,
            };
            pending_dash = false;
            pending_pause = false;
            pending_confirm = false;
            pending_click = false;
            pending_digit = None;
            app.update(STEP, &input);
            acc -= STEP;
            steps += 1;
            stepped = true;
        }
        if acc > STEP * 2.0 {
            acc = 0.0;
        }
        if stepped {
            app.render();
        }
        next_frame().await;
    }
}
