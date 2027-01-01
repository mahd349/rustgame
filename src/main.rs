// src/main.rs
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod combat;
mod content;
mod draft;
mod enemy;
mod hud;
mod pickups;
mod player;
mod render;
mod save;
mod spatial;
mod ui;
mod util;
mod wave;
mod weapons;
mod world;

use macroquad::prelude::*;

use combat::{Blast, BoltFx, Bullet, EBullet, Events, Mine, NovaFx, SpawnReq};
use content::{COMBO_WINDOW, DIFFS, ENEMIES, MAX_EBULLETS, MAX_ENEMIES, PLAYER_RADIUS, SPECIES, STEP};
use draft::Card;
use enemy::Enemy;
use pickups::Pickup;
use player::Player;
use render::Renderer;
use save::SaveData;
use spatial::Spatial;
use util::{clampf, damp, dist2, hex, rand_f, unit};
use wave::Wave;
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
    Draft,
    WaveClear,
    Dying,
    Over,
    Paused,
}

pub struct FrameInput {
    pub axis: Vec2,
    pub dash: bool,
    pub dash_target: Option<Vec2>,
    pub pause: bool,
    pub confirm: bool,
    pub reroll: bool,
    pub digit: Option<usize>,
    pub mouse: Vec2,
    pub click: bool,
}

pub struct Run {
    pub time: f32,
    pub score: u32,
    pub kills: u32,
    pub pearls: u32,
    pub wave: usize,
    pub combo: u32,
    pub combo_t: f32,
    pub best_combo: u32,
    pub wave_kills: u32,
    pub rerolls: u32,
    pub reroll_cost: u32,
}

impl Run {
    fn new() -> Self {
        Self {
            time: 0.0, score: 0, kills: 0, pearls: 0, wave: 1, combo: 0, combo_t: 0.0,
            best_combo: 0, wave_kills: 0, rerolls: 0, reroll_cost: 4,
        }
    }

    pub fn mult(&self) -> f32 {
        1.0 + (self.combo as f32 * 0.04).min(2.0)
    }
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
    run: Run,
    enemies: Vec<Enemy>,
    bullets: Vec<Bullet>,
    ebullets: Vec<EBullet>,
    blasts: Vec<Blast>,
    pickups: Vec<Pickup>,
    mines: Vec<Mine>,
    novas: Vec<NovaFx>,
    bolts: Vec<BoltFx>,
    wave: Wave,
    grid: Spatial,
    events: Events,
    intents: Vec<enemy::Intent>,
    scratch: Vec<Vec2>,
    nb: Vec<usize>,
    die_t: f32,
    next_id: u32,
    banner: (String, String, f32),
    banner_max: f32,
    over_earned: u32,
    over_record: bool,
    cards: Vec<Card>,
    draft_queue: u32,
    wave_bonus: u32,
}

impl App {
    fn new() -> Self {
        let save = SaveData::load();
        let quality = save.settings.quality;
        let diff = DIFFS[save.difficulty];
        Self {
            state: State::Menu,
            world: World::new(quality),
            player: Player::new(save.species, vec2(0.0, 0.0)),
            renderer: Renderer::new(),
            cam: vec2(0.0, 0.0),
            shake: 0.0,
            t: 0.0,
            run: Run::new(),
            enemies: Vec::new(),
            bullets: Vec::new(),
            ebullets: Vec::new(),
            blasts: Vec::new(),
            pickups: Vec::new(),
            mines: Vec::new(),
            novas: Vec::new(),
            bolts: Vec::new(),
            wave: wave::build(1, &diff),
            grid: Spatial::new(96.0),
            events: Events::new(),
            intents: Vec::new(),
            scratch: Vec::new(),
            nb: Vec::new(),
            die_t: 0.0,
            next_id: 1,
            banner: (String::new(), String::new(), 0.0),
            banner_max: 1.0,
            over_earned: 0,
            over_record: false,
            cards: Vec::new(),
            draft_queue: 0,
            wave_bonus: 0,
            save,
        }
    }

    fn zoom(&self) -> f32 {
        clampf(screen_width().min(screen_height()) / 720.0, 0.62, 1.3)
    }

    fn set_banner(&mut self, title: &str, sub: &str, time: f32) {
        self.banner = (title.to_owned(), sub.to_owned(), time);
        self.banner_max = time.max(0.01);
    }

    fn start_run(&mut self) {
        self.player = Player::new(self.save.species, vec2(0.0, 0.0));
        self.cam = self.player.pos;
        self.run = Run::new();
        self.enemies.clear();
        self.bullets.clear();
        self.ebullets.clear();
        self.blasts.clear();
        self.pickups.clear();
        self.mines.clear();
        self.novas.clear();
        self.bolts.clear();
        self.events.clear();
        self.cards.clear();
        self.draft_queue = 0;
        self.world.clear_particles();
        self.wave = wave::build(1, &DIFFS[self.save.difficulty]);
        self.die_t = 0.0;
        self.shake = 0.0;
        self.state = State::Playing;
        self.set_banner("WAVE 1", "Hold the light.", 2.0);
    }

    fn bank_run(&mut self) {
        self.over_record = self.run.score > self.save.best_score;
        self.over_earned = self.run.pearls;
        self.save.pearls += self.run.pearls;
        self.save.total_runs += 1;
        self.save.total_kills += self.run.kills;
        self.save.best_score = self.save.best_score.max(self.run.score);
        self.save.best_wave = self.save.best_wave.max(self.run.wave as u32);
        self.save.best_time = self.save.best_time.max(self.run.time);
        self.save.persist();
    }

    fn spawn(&mut self, req: SpawnReq) {
        if self.enemies.len() >= MAX_ENEMIES {
            return;
        }
        let d = &DIFFS[self.save.difficulty];
        let e = enemy::make(self.next_id, req.kind, req.pos, self.wave.n, d.hp, d.dmg, req.elite);
        self.next_id += 1;
        self.world.burst(e.pos, 8, ENEMIES[req.kind].color, 120.0, 0.45, 4.0);
        self.enemies.push(e);
    }

    fn open_draft(&mut self) {
        self.cards = draft::make_draft(&self.player);
        self.state = State::Draft;
        self.world.burst(self.player.pos, 30, content::LIME, 210.0, 0.8, 6.0);
    }

    fn pick_card(&mut self, i: usize) {
        let Some(card) = self.cards.get(i).cloned() else { return };
        draft::apply(&card, &mut self.player, &mut self.run, &mut self.world);
        self.draft_queue = self.draft_queue.saturating_sub(1);
        if self.draft_queue > 0 {
            self.cards = draft::make_draft(&self.player);
        } else {
            self.state = State::Playing;
        }
    }

    fn reroll(&mut self) {
        if self.run.rerolls > 0 {
            self.run.rerolls -= 1;
        } else if self.run.pearls >= self.run.reroll_cost {
            self.run.pearls -= self.run.reroll_cost;
            self.run.reroll_cost += 3;
        } else {
            self.set_banner("NOT ENOUGH PEARLS", "", 1.1);
            return;
        }
        self.cards = draft::make_draft(&self.player);
    }

    fn open_wave_clear(&mut self) {
        let diff = &DIFFS[self.save.difficulty];
        let bonus = ((3 + self.wave.n) as f32 * diff.score * (1.0 + self.player.stats.greed)).round() as u32;
        self.run.pearls += bonus;
        self.run.score += (120.0 * self.wave.n as f32 * diff.score * self.run.mult()).round() as u32;
        self.player.heal(self.player.max_hp * 0.08);
        self.wave_bonus = bonus;
        self.cards = draft::make_rewards();
        self.state = State::WaveClear;
        self.world.burst(self.player.pos, 24, content::CYAN, 200.0, 0.7, 5.0);
    }

    fn pick_reward(&mut self, i: usize) {
        let Some(card) = self.cards.get(i).cloned() else { return };
        draft::apply(&card, &mut self.player, &mut self.run, &mut self.world);
        let n = self.wave.n + 1;
        self.wave = wave::build(n, &DIFFS[self.save.difficulty]);
        self.run.wave = n;
        self.run.wave_kills = 0;
        self.state = State::Playing;
        self.set_banner(&format!("WAVE {}", n), "The dark comes back.", 1.8);
    }

    fn step_playing(&mut self, dt: f32, input: &FrameInput) {
        self.run.time += dt;
        self.events.clear();

        self.scratch.clear();
        for e in &self.enemies {
            self.scratch.push(e.pos);
        }
        self.grid.rebuild(&self.scratch);

        if self.player.update(dt, input, &mut self.world) && self.save.settings.shake {
            self.shake += 3.0;
        }

        weapons::update(
            &mut self.player, &mut self.enemies, &mut self.bullets, &mut self.mines,
            &mut self.novas, &mut self.bolts, &mut self.world, dt,
        );

        enemy::think(
            &self.enemies, &self.grid, self.player.pos, self.player.alive,
            dt, &mut self.intents, &mut self.events, &mut self.nb,
        );
        enemy::apply(&mut self.enemies, &self.intents, dt);

        for s in self.events.shots.drain(..) {
            if self.ebullets.len() < MAX_EBULLETS {
                self.ebullets.push(s);
            }
        }
        for b in self.events.blasts.drain(..) {
            if self.blasts.len() < 40 {
                self.blasts.push(b);
            }
        }
        while let Some(req) = self.events.spawns.pop() {
            self.spawn(req);
        }

        combat::update_bullets(&mut self.bullets, &mut self.enemies, &self.grid, &mut self.world, dt, &mut self.nb);
        combat::update_ebullets(&mut self.ebullets, &mut self.player, &mut self.world, dt);
        combat::update_blasts(&mut self.blasts, &mut self.player, &mut self.world, &mut self.events.shake, dt);
        combat::update_mines(&mut self.mines, &self.enemies, &mut self.novas, &mut self.world, &mut self.events, dt);
        combat::update_novas(&mut self.novas, &mut self.enemies, &mut self.world, dt);
        combat::update_bolts(&mut self.bolts, dt);
        combat::dash_hits(&self.player, &mut self.enemies, &mut self.world);

        if self.player.thorns_pending {
            self.player.thorns_pending = false;
            if self.novas.len() < weapons::MAX_NOVAS {
                let lvl = self.player.stats.thorns as f32;
                self.novas.push(NovaFx {
                    pos: self.player.pos, max_r: 118.0, t: 0.0, dur: 0.4,
                    dmg: (20.0 + 18.0 * lvl) * self.player.stats.dmg_mul,
                    color: content::MAGENTA, crit: self.player.stats.crit, hits: Vec::new(),
                });
            }
        }

        let score_mul = DIFFS[self.save.difficulty].score;
        enemy::reap(&mut self.enemies, &mut self.run, &mut self.world, &mut self.events, score_mul, &mut self.pickups);
        while let Some(req) = self.events.spawns.pop() {
            self.spawn(req);
        }
        for b in self.events.blasts.drain(..) {
            if self.blasts.len() < 40 {
                self.blasts.push(b);
            }
        }

        let pp = self.player.pos;
        for e in self.enemies.iter_mut() {
            if e.dead || e.touch_cd > 0.0 {
                continue;
            }
            if dist2(e.pos, pp) < (e.radius + PLAYER_RADIUS * 0.9).powi(2) {
                e.touch_cd = 0.85;
                e.vel -= unit(pp - e.pos) * 150.0;
                self.player.take_damage(e.dmg, &mut self.world);
            }
        }

        if !self.player.alive {
            self.state = State::Dying;
            self.die_t = 1.1;
            return;
        }

        let levels = pickups::update(&mut self.pickups, &mut self.player, &mut self.run, &mut self.world, dt);
        self.draft_queue += levels;
        if self.draft_queue > 0 {
            self.open_draft();
            return;
        }

        let cleared = wave::update(&mut self.wave, dt, pp, self.enemies.len(), &mut self.events.spawns);
        while let Some(req) = self.events.spawns.pop() {
            self.spawn(req);
        }
        if cleared {
            self.open_wave_clear();
            return;
        }

        if self.run.combo_t > 0.0 {
            self.run.combo_t -= dt;
            if self.run.combo_t <= 0.0 {
                self.run.combo = 0;
            }
        }

        let look = vec2(self.player.face.cos(), self.player.face.sin()) * 42.0;
        self.cam.x = damp(self.cam.x, self.player.pos.x + look.x, 6.0, dt);
        self.cam.y = damp(self.cam.y, self.player.pos.y + look.y, 6.0, dt);
        self.world.update(dt, self.cam, self.t);

        if self.save.settings.shake {
            self.shake = (self.shake + self.events.shake).min(26.0);
        }
        self.events.shake = 0.0;
    }

    fn update(&mut self, dt: f32, input: &FrameInput) {
        self.t += dt;
        self.shake = damp(self.shake, 0.0, 6.0, dt);
        self.banner.2 = (self.banner.2 - dt).max(0.0);
        let sw = screen_width();
        let sh = screen_height();
        match self.state {
            State::Menu => {
                self.cam = vec2((self.t * 0.05).sin() * 240.0, (self.t * 0.04).cos() * 180.0);
                self.world.update(dt, self.cam, self.t);
                let layout = ui::menu_layout(sw, sh);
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
                self.step_playing(dt, input);
            }
            State::Draft => {
                self.world.update_ambient(dt, self.t);
                let l = hud::draft_layout(sw, sh);
                let mut pick = input.digit.filter(|&d| d < self.cards.len());
                if pick.is_none() && input.click {
                    pick = l.cards.iter().position(|rc| ui::contains(*rc, input.mouse));
                }
                if let Some(i) = pick {
                    self.pick_card(i);
                } else if input.reroll || (input.click && ui::contains(l.reroll, input.mouse)) {
                    self.reroll();
                }
            }
            State::WaveClear => {
                self.world.update_ambient(dt, self.t);
                let l = hud::wave_layout(sw, sh);
                let mut pick = input.digit.filter(|&d| d < self.cards.len());
                if pick.is_none() && input.click {
                    pick = l.cards.iter().position(|rc| ui::contains(*rc, input.mouse));
                }
                if let Some(i) = pick {
                    self.pick_reward(i);
                }
            }
            State::Dying => {
                self.die_t -= dt;
                self.world.update_ambient(dt * 0.5, self.t);
                if self.die_t <= 0.0 {
                    self.bank_run();
                    self.state = State::Over;
                }
            }
            State::Over => {
                self.world.update_ambient(dt * 0.4, self.t);
                let l = hud::over_layout(sw, sh);
                if input.confirm || (input.click && ui::contains(l.retry, input.mouse)) {
                    self.start_run();
                } else if input.click && ui::contains(l.menu, input.mouse) {
                    self.state = State::Menu;
                }
            }
            State::Paused => {
                self.world.update_ambient(dt, self.t);
                if input.pause || input.confirm {
                    self.state = State::Playing;
                    return;
                }
                let layout = ui::pause_layout(sw, sh);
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
            wave::draw_portals(&self.wave, &mut self.renderer, cam, zoom, self.t);
            combat::draw_blasts(&self.blasts, &mut self.renderer, cam, zoom);
            combat::draw_mines(&self.mines, &mut self.renderer, cam, zoom, self.t);
            pickups::draw(&self.pickups, &mut self.renderer, cam, zoom, self.t);
            for e in &self.enemies {
                enemy::draw(e, &mut self.renderer, cam, zoom, self.t);
            }
            combat::draw_ebullets(&self.ebullets, &mut self.renderer, cam, zoom);
            if self.player.alive {
                self.player.draw(&mut self.renderer, cam, zoom, self.t);
                weapons::draw(&self.player, &mut self.renderer, cam, zoom, self.t);
            }
            combat::draw_bullets(&self.bullets, &mut self.renderer, cam, zoom);
            combat::draw_novas(&self.novas, &mut self.renderer, cam, zoom);
            combat::draw_bolts(&self.bolts, &mut self.renderer, cam, zoom);
        }
        self.world.draw_particles(&mut self.renderer, cam, zoom);
        self.world.draw_snow(true);
        self.renderer.vignette();
        let mouse: Vec2 = mouse_position().into();
        match self.state {
            State::Menu => self.draw_menu(sw, sh),
            State::Playing | State::Dying => {
                hud::draw(&mut self.renderer, &self.run, &self.player, sw, sh);
                if self.banner.2 > 0.0 {
                    hud::banner(&self.banner.0, &self.banner.1, self.banner.2 / self.banner_max, sw, sh);
                }
            }
            State::Draft => {
                hud::draw(&mut self.renderer, &self.run, &self.player, sw, sh);
                let l = hud::draft_layout(sw, sh);
                hud::draw_draft(&mut self.renderer, &l, &self.cards, &self.player, &self.run, self.draft_queue, mouse);
                if self.banner.2 > 0.0 {
                    hud::banner(&self.banner.0, &self.banner.1, self.banner.2 / self.banner_max, sw, sh);
                }
            }
            State::WaveClear => {
                hud::draw(&mut self.renderer, &self.run, &self.player, sw, sh);
                let l = hud::wave_layout(sw, sh);
                hud::draw_wave(&mut self.renderer, &l, &self.cards, &self.run, &self.player, self.wave_bonus, mouse);
            }
            State::Paused => {
                hud::draw(&mut self.renderer, &self.run, &self.player, sw, sh);
                self.draw_pause(sw, sh);
            }
            State::Over => {
                let l = hud::over_layout(sw, sh);
                hud::draw_over(&self.run, &l, self.over_earned, self.over_record, mouse);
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
        let vals = [
            ("BEST WAVE", self.save.best_wave.to_string()),
            ("BEST SCORE", self.save.best_score.to_string()),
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
    let mut pending_target: Option<Vec2> = None;
    let mut pending_pause = false;
    let mut pending_confirm = false;
    let mut pending_reroll = false;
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
        if is_key_pressed(KeyCode::R) {
            pending_reroll = true;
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
            if app.state == State::Playing {
                pending_dash = true;
                let z = app.zoom();
                pending_target = Some(vec2(
                    (pending_mouse.x - screen_width() * 0.5) / z + app.cam.x,
                    (pending_mouse.y - screen_height() * 0.5) / z + app.cam.y,
                ));
            }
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
                dash_target: pending_target,
                pause: pending_pause,
                confirm: pending_confirm,
                reroll: pending_reroll,
                digit: pending_digit,
                mouse: if pending_click { pending_mouse } else { mouse_position().into() },
                click: pending_click,
            };
            pending_dash = false;
            pending_target = None;
            pending_pause = false;
            pending_confirm = false;
            pending_reroll = false;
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
