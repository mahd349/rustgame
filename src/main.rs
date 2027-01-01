// src/main.rs
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod boss;
mod combat;
mod content;
mod debug;
mod draft;
mod enemy;
mod hud;
mod items;
mod nest;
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

use std::panic::{catch_unwind, AssertUnwindSafe};

use macroquad::prelude::*;

use combat::{Blast, BoltFx, Bullet, EBullet, Events, Mine, NovaFx, SpawnReq};
use content::{DIFFS, ENEMIES, MAX_EBULLETS, MAX_ENEMIES, N_SEED, PLAYER_RADIUS, SPECIES, STEP, UNLOCK_COST};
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
    Nest,
    Playing,
    Draft,
    WaveClear,
    Inventory,
    Dying,
    Over,
    Paused,
}

impl State {
    fn name(self) -> &'static str {
        match self {
            State::Menu => "menu",
            State::Nest => "nest",
            State::Playing => "playing",
            State::Draft => "draft",
            State::WaveClear => "wave-clear",
            State::Inventory => "inventory",
            State::Dying => "dying",
            State::Over => "game-over",
            State::Paused => "paused",
        }
    }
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
    pub boss_down: u32,
    pub boss_total: u32,
    pub boss_name: &'static str,
    pub mercy: u32,
    pub low_hp: bool,
    pub potions_found: u32,
    pub relics_found: u32,
}

impl Run {
    fn new() -> Self {
        Self {
            time: 0.0, score: 0, kills: 0, pearls: 0, wave: 1, combo: 0, combo_t: 0.0,
            best_combo: 0, wave_kills: 0, rerolls: 0, reroll_cost: 4, boss_down: 0,
            boss_total: 0, boss_name: "", mercy: 0, low_hp: false, potions_found: 0, relics_found: 0,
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
    fps: f32,
    steps: u32,
}

impl App {
    fn new() -> Self {
        let save = SaveData::load();
        let quality = save.settings.quality;
        let diff = DIFFS[save.difficulty];
        let player = Player::new(save.species, vec2(0.0, 0.0), save.nest);
        Self {
            state: State::Menu,
            world: World::new(quality),
            player,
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
            fps: 30.0,
            steps: 0,
            save,
        }
    }

    fn zoom(&self) -> f32 {
        clampf(screen_width().min(screen_height()) / 720.0, 0.62, 1.3)
    }

    fn set_banner(&mut self, title: &str, sub: &str, time: f32) {
        self.banner = (String::from(title), String::from(sub), time);
        self.banner_max = time.max(0.01);
    }

    fn clear_field(&mut self) {
        self.enemies.clear();
        self.bullets.clear();
        self.ebullets.clear();
        self.blasts.clear();
        self.pickups.clear();
        self.mines.clear();
        self.novas.clear();
        self.bolts.clear();
        self.events.clear();
        self.world.clear_particles();
    }

    /// Called after a caught panic so a broken frame can never corrupt the loop.
    fn recover(&mut self) {
        self.clear_field();
        self.cards.clear();
        self.draft_queue = 0;
        self.shake = 0.0;
        self.state = State::Menu;
        debug::set_open(true);
        debug::error("recovered to menu after an internal error");
    }

    fn start_run(&mut self) {
        self.player = Player::new(self.save.species, vec2(0.0, 0.0), self.save.nest);
        self.cam = self.player.pos;
        self.run = Run::new();
        self.run.mercy = self.save.mercy();
        self.run.rerolls = self.save.nest[N_SEED] as u32;
        self.clear_field();
        self.cards.clear();
        self.draft_queue = 0;
        self.wave = wave::build(1, &DIFFS[self.save.difficulty]);
        self.die_t = 0.0;
        self.shake = 0.0;
        self.state = State::Playing;
        self.set_banner("WAVE 1", "Hold the light.", 2.0);
        debug::info(format!("dive started: species {}, difficulty {}, mercy {}", self.save.species, self.save.difficulty, self.run.mercy));
    }

    fn bank_run(&mut self) {
        self.over_record = self.run.score > self.save.best_score;
        self.over_earned = self.run.pearls;
        self.save.pearls += self.run.pearls;
        self.save.total_runs += 1;
        self.save.total_kills += self.run.kills;
        if (self.run.wave as u32) > self.save.best_wave {
            self.save.deaths_since_record = 0;
        }
        self.save.best_score = self.save.best_score.max(self.run.score);
        self.save.best_wave = self.save.best_wave.max(self.run.wave as u32);
        self.save.best_time = self.save.best_time.max(self.run.time);
        self.save.persist();
    }

    fn spawn(&mut self, req: SpawnReq) {
        if self.enemies.len() >= MAX_ENEMIES {
            debug::warn("enemy cap reached; spawn skipped");
            return;
        }
        let d = &DIFFS[self.save.difficulty];
        let hp_mul = d.hp * content::mercy_hp(self.run.mercy);
        let dmg_mul = d.dmg * content::mercy_dmg(self.run.mercy);
        let e = if ENEMIES[req.kind].boss {
            enemy::make_boss(self.next_id, req.kind, req.pos, self.wave.n, hp_mul, dmg_mul)
        } else {
            enemy::make(self.next_id, req.kind, req.pos, self.wave.n, hp_mul, dmg_mul, req.elite)
        };
        self.next_id += 1;
        self.world.burst(e.pos, if ENEMIES[req.kind].boss { 40 } else { 8 }, ENEMIES[req.kind].color, 160.0, 0.6, 4.0);
        if ENEMIES[req.kind].boss {
            self.set_banner(ENEMIES[req.kind].name, "The guardian of this depth wakes.", 2.6);
            self.shake += 14.0;
            debug::info(format!("boss spawned: {}", ENEMIES[req.kind].name));
        }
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
        let boss_bonus = if self.run.boss_down > 0 { 25 + self.wave.n as u32 * 2 } else { 0 };
        let bonus = (((3 + self.wave.n) as f32 * diff.score + boss_bonus as f32) * (1.0 + self.player.stats.greed)).round() as u32;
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
        self.run.boss_down = 0;
        self.state = State::Playing;
        let sub = if self.wave.boss_kind.is_some() { "Something enormous moves below." } else { "The dark comes back." };
        self.set_banner(&format!("WAVE {}", n), sub, 1.8);
    }

    fn drink(&mut self, idx: usize) {
        match items::use_potion(&mut self.player, idx, &mut self.world) {
            Some(name) => {
                self.set_banner(name, "", 1.0);
                debug::info(format!("potion used: {}", name));
            }
            None => self.set_banner("NO POTION LEFT", "", 0.9),
        }
    }

    fn step_playing(&mut self, dt: f32, input: &FrameInput) {
        self.run.time += dt;
        self.run.low_hp = self.player.hp < self.player.max_hp * 0.3;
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

        let pp = self.player.pos;
        let alive = self.player.alive;
        for e in self.enemies.iter_mut() {
            if ENEMIES[e.kind].boss && !e.dead {
                boss::update(e, pp, alive, dt, &mut self.events);
                if let Some(dmg) = boss::beam_damage(e, pp) {
                    e.beam_tick = 0.4;
                    self.player.take_damage(dmg, &mut self.world);
                }
                if e.sub == boss::P_ROOTS && e.state == boss::ST_EXECUTE {
                    self.player.slow_t = self.player.slow_t.max(0.6);
                }
            }
        }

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
        let before = self.run.boss_down;
        enemy::reap(&mut self.enemies, &mut self.run, &mut self.world, &mut self.events, score_mul, &mut self.pickups);
        if self.run.boss_down > before {
            self.run.boss_total += self.run.boss_down - before;
            self.set_banner("GUARDIAN DOWN", "The depth is yours. Take the spoils.", 2.4);
        }
        while let Some(req) = self.events.spawns.pop() {
            self.spawn(req);
        }
        for b in self.events.blasts.drain(..) {
            if self.blasts.len() < 40 {
                self.blasts.push(b);
            }
        }

        for e in self.enemies.iter_mut() {
            if e.dead || e.touch_cd > 0.0 {
                continue;
            }
            if dist2(e.pos, pp) < (e.radius + PLAYER_RADIUS * 0.9).powi(2) {
                e.touch_cd = 0.85;
                e.vel -= unit(pp - e.pos) * 150.0;
                let mul = if ENEMIES[e.kind].boss { boss::contact_mul(e) } else { 1.0 };
                self.player.take_damage(e.dmg * mul, &mut self.world);
            }
        }

        if !self.player.alive {
            self.state = State::Dying;
            self.die_t = 1.1;
            self.save.deaths_since_record += 1;
            debug::info(format!("died on wave {} with {} kills", self.run.wave, self.run.kills));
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

        if !self.player.pos.x.is_finite() || !self.player.pos.y.is_finite() {
            debug::error("player position became non-finite; resetting to origin");
            self.player.pos = vec2(0.0, 0.0);
            self.player.vel = vec2(0.0, 0.0);
        }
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
                let nest_btn = self.nest_button(sw, sh);
                if input.click {
                    if ui::contains(nest_btn, input.mouse) {
                        self.state = State::Nest;
                        return;
                    }
                    for (i, r) in layout.species.iter().enumerate() {
                        if ui::contains(*r, input.mouse) {
                            if self.save.unlocked[i] {
                                self.save.species = i;
                                self.save.persist();
                            } else if self.save.unlock(i) {
                                self.save.species = i;
                                self.set_banner("SPECIES UNLOCKED", SPECIES[i].name, 1.8);
                            } else {
                                self.set_banner("NOT ENOUGH PEARLS", &format!("{} needed", UNLOCK_COST[i]), 1.4);
                            }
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
                    if d < SPECIES.len() && self.save.unlocked[d] {
                        self.save.species = d;
                        self.save.persist();
                    }
                }
                if input.confirm || (input.click && ui::contains(layout.start, input.mouse)) {
                    self.start_run();
                }
            }
            State::Nest => {
                self.world.update_ambient(dt, self.t);
                let l = nest::layout(sw, sh);
                if input.pause || input.confirm || (input.click && ui::contains(l.back, input.mouse)) {
                    self.state = State::Menu;
                    return;
                }
                if input.click {
                    for (i, rc) in l.cards.iter().enumerate() {
                        if ui::contains(*rc, input.mouse) {
                            if nest::buy(&mut self.save, i) {
                                self.set_banner("NEST GREW", content::NEST[i].name, 1.4);
                            } else {
                                self.set_banner("CANNOT BUY", "", 1.0);
                            }
                        }
                    }
                    for (i, rc) in l.species.iter().enumerate() {
                        if ui::contains(*rc, input.mouse) && self.save.unlock(i) {
                            self.set_banner("SPECIES UNLOCKED", SPECIES[i].name, 1.6);
                        }
                    }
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
            State::Inventory => {
                self.world.update_ambient(dt, self.t);
                if input.pause || input.confirm {
                    self.state = State::Playing;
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

    fn nest_button(&self, sw: f32, sh: f32) -> ui::Rect {
        let l = ui::menu_layout(sw, sh);
        if sw < 780.0 {
            (l.records[0].0, l.records[0].1 + 62.0, l.records[2].0 + l.records[2].2 - l.records[0].0, 38.0)
        } else {
            (l.start.0 + l.start.2 + 14.0, l.start.1, 150.0, l.start.3)
        }
        .min_y(sh - 60.0)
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
        let in_game = !matches!(self.state, State::Menu | State::Nest);
        if in_game {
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
        let boss = self.enemies.iter().find(|e| ENEMIES[e.kind].boss && !e.dead);
        match self.state {
            State::Menu => self.draw_menu(sw, sh),
            State::Nest => {
                let l = nest::layout(sw, sh);
                nest::draw(&mut self.renderer, &l, &self.save, mouse);
            }
            State::Playing | State::Dying => {
                hud::draw(&mut self.renderer, &self.run, &self.player, boss, sw, sh, mouse);
            }
            State::Draft => {
                hud::draw(&mut self.renderer, &self.run, &self.player, boss, sw, sh, mouse);
                let l = hud::draft_layout(sw, sh);
                hud::draw_draft(&mut self.renderer, &l, &self.cards, &self.player, &self.run, self.draft_queue, mouse);
            }
            State::WaveClear => {
                hud::draw(&mut self.renderer, &self.run, &self.player, boss, sw, sh, mouse);
                let l = hud::wave_layout(sw, sh);
                hud::draw_wave(&mut self.renderer, &l, &self.cards, &self.run, &self.player, self.wave_bonus, mouse);
            }
            State::Inventory => {
                hud::draw(&mut self.renderer, &self.run, &self.player, boss, sw, sh, mouse);
                let rc = hud::inventory_layout(sw, sh);
                hud::draw_inventory(&mut self.renderer, rc, &self.player, &self.run);
            }
            State::Paused => {
                hud::draw(&mut self.renderer, &self.run, &self.player, boss, sw, sh, mouse);
                self.draw_pause(sw, sh);
            }
            State::Over => {
                let l = hud::over_layout(sw, sh);
                hud::draw_over(&self.run, &l, self.over_earned, self.over_record, mouse);
            }
        }
        if in_game && self.banner.2 > 0.0 && !matches!(self.state, State::Inventory | State::Paused) {
            hud::banner(&self.banner.0, &self.banner.1, self.banner.2 / self.banner_max, sw, sh);
        }
        debug::draw(mouse);
    }

    fn draw_menu(&mut self, sw: f32, sh: f32) {
        let layout = ui::menu_layout(sw, sh);
        let mouse: Vec2 = mouse_position().into();
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.004, 0.02, 0.05, 0.55));
        let size = clampf(sw * 0.085, 44.0, 92.0);
        let title_y = sh * 0.15;
        self.renderer.glow(sw * 0.5, title_y - size * 0.3, size * 1.5, content::CYAN, 0.2);
        ui::title("ZHARFA", sw * 0.5, title_y, size);
        ui::text_center("Light of the last trench. Survive the dark, one wave at a time.", sw * 0.5, title_y + 24.0, 15, hex(content::SLATE, 0.9));
        for (i, r) in layout.species.iter().enumerate() {
            let open = self.save.unlocked[i];
            ui::species_card(&mut self.renderer, *r, &SPECIES[i], self.save.species == i && open, ui::contains(*r, mouse));
            if !open {
                draw_rectangle(r.0, r.1, r.2, r.3, Color::new(0.004, 0.02, 0.05, 0.72));
                let cx = r.0 + r.2 * 0.5;
                ui::text_center("LOCKED", cx, r.1 + r.3 * 0.5 - 6.0, 16, hex(content::DIM, 0.95));
                let afford = self.save.pearls >= UNLOCK_COST[i];
                ui::text_center(&format!("Unlock: {} pearls", UNLOCK_COST[i]), cx, r.1 + r.3 * 0.5 + 16.0, 13,
                    hex(if afford { content::AMBER } else { content::DIM }, 0.95));
            }
        }
        for (i, r) in layout.diff.iter().enumerate() {
            ui::diff_button(*r, &DIFFS[i], self.save.difficulty == i, ui::contains(*r, mouse));
        }
        ui::button(layout.start, "DIVE IN", content::CYAN, ui::contains(layout.start, mouse), true);
        let nb = self.nest_button(sw, sh);
        ui::button(nb, "THE NEST", content::AMBER, ui::contains(nb, mouse), false);
        let vals = [
            ("BEST WAVE", self.save.best_wave.to_string()),
            ("BEST SCORE", self.save.best_score.to_string()),
            ("PEARLS", self.save.pearls.to_string()),
        ];
        for (i, r) in layout.records.iter().enumerate() {
            ui::record(*r, vals[i].0, &vals[i].1);
        }
        let mercy = self.save.mercy();
        if mercy > 0 {
            ui::text_center(&format!("Tide's Mercy {} - the trench eases until you set a new record", mercy), sw * 0.5, sh - 30.0, 12, hex(content::OK, 0.9));
        }
        ui::text_center("WASD swim | SPACE dash | Q E F potions | I inventory | F12 debug", sw * 0.5, sh - 12.0, 12, hex(content::DIM, 0.9));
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

trait RectMinY {
    fn min_y(self, limit: f32) -> ui::Rect;
}

impl RectMinY for ui::Rect {
    fn min_y(self, limit: f32) -> ui::Rect {
        (self.0, self.1.min(limit), self.2, self.3)
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    debug::install();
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
    let mut pending_potion: Option<usize> = None;
    let mut pending_inv = false;
    let mut joy: Option<(u64, Vec2, Vec2)> = None;

    loop {
        let dt = get_frame_time().min(0.1);
        app.fps = app.fps * 0.9 + (1.0 / dt.max(0.0001)) * 0.1;

        if is_key_pressed(KeyCode::F12) {
            debug::toggle();
        }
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
        if is_key_pressed(KeyCode::I) || is_key_pressed(KeyCode::Tab) {
            pending_inv = true;
        }
        if is_key_pressed(KeyCode::Q) {
            pending_potion = Some(content::I_TONIC);
        }
        if is_key_pressed(KeyCode::E) {
            pending_potion = Some(content::I_BRINE);
        }
        if is_key_pressed(KeyCode::F) {
            pending_potion = Some(content::I_WARD);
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

        // The console gets the click first so it never leaks into the game underneath.
        let wheel = mouse_wheel().1;
        let mouse_now: Vec2 = mouse_position().into();
        if let Some(action) = debug::interact(mouse_now, pending_click, wheel) {
            pending_click = false;
            match action {
                "restart" => app.start_run(),
                "close" => {}
                _ => {}
            }
        }

        if pending_click && app.state == State::Playing && !debug::hit_panel(mouse_now) {
            let slots = hud::potion_slots(screen_width(), screen_height());
            if let Some(i) = slots.iter().position(|rc| ui::contains(*rc, pending_mouse)) {
                pending_potion = Some(i);
                pending_click = false;
            } else {
                pending_dash = true;
                let z = app.zoom();
                pending_target = Some(vec2(
                    (pending_mouse.x - screen_width() * 0.5) / z + app.cam.x,
                    (pending_mouse.y - screen_height() * 0.5) / z + app.cam.y,
                ));
            }
        }

        if pending_inv {
            pending_inv = false;
            if app.state == State::Playing {
                app.state = State::Inventory;
            } else if app.state == State::Inventory {
                app.state = State::Playing;
            }
        }
        if let Some(i) = pending_potion.take() {
            if app.state == State::Playing {
                app.drink(i);
            }
        }

        for touch in touches() {
            match touch.phase {
                TouchPhase::Started => {
                    if debug::hit_panel(touch.position) {
                        pending_click = true;
                        pending_mouse = touch.position;
                    } else if app.state == State::Playing && touch.position.x < screen_width() * 0.5 {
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
                mouse: if pending_click { pending_mouse } else { mouse_now },
                click: pending_click,
            };
            pending_dash = false;
            pending_target = None;
            pending_pause = false;
            pending_confirm = false;
            pending_reroll = false;
            pending_click = false;
            pending_digit = None;
            if catch_unwind(AssertUnwindSafe(|| app.update(STEP, &input))).is_err() {
                app.recover();
            }
            acc -= STEP;
            steps += 1;
            stepped = true;
        }
        if acc > STEP * 2.0 {
            acc = 0.0;
        }
        app.steps = steps as u32;
        if stepped {
            debug::set_perf(debug::Perf {
                fps: app.fps,
                ms: dt * 1000.0,
                steps: app.steps,
                enemies: app.enemies.len(),
                bullets: app.bullets.len(),
                ebullets: app.ebullets.len(),
                pickups: app.pickups.len(),
                particles: app.world.particle_count(),
                portals: app.wave.portals.len(),
                state: app.state.name(),
                wave: app.run.wave,
                level: app.player.level,
            });
            if catch_unwind(AssertUnwindSafe(|| app.render())).is_err() {
                clear_background(Color::new(0.004, 0.02, 0.05, 1.0));
                debug::error("render failed on this frame; skipping");
                debug::set_open(true);
                debug::draw(mouse_position().into());
            }
        }
        next_frame().await;
    }
}
