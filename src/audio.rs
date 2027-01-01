// src/audio.rs
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::sync::Mutex;

use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, PlaySoundParams, Sound};
use macroquad::prelude::*;

use crate::util::rand_f;

const RATE: f32 = 22050.0;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sfx {
    Shoot, Lance, Nova, Chain, Mine, Hit, Crit, Kill, EliteKill, Hurt, Shield, Dash,
    Gem, Pearl, Potion, Relic, Level, Pick, Reroll, Wave, BossSpawn, BossAttack,
    Boom, Death, Unlock, Ui, Deny, Pulse, Chime,
}

struct Clip {
    sound: Sound,
    vol: f32,
    gate: f32,
}

struct Bank {
    clips: HashMap<Sfx, Clip>,
    ambience: Sound,
    started: bool,
}

static BANK: Mutex<Option<Bank>> = Mutex::new(None);
static CFG: Mutex<(f32, f32, bool)> = Mutex::new((0.55, 0.8, false));
static LAST: Mutex<Vec<(Sfx, f64)>> = Mutex::new(Vec::new());

fn env(t: f32, dur: f32, curve: f32) -> f32 {
    (t / 0.006).min(1.0) * (1.0 - t / dur).max(0.0).powf(curve)
}

fn wave(kind: u8, ph: f32) -> f32 {
    let x = ph - ph.floor();
    match kind {
        1 => 4.0 * (x - 0.5).abs() - 1.0,
        2 => 2.0 * x - 1.0,
        3 => if x < 0.5 { 1.0 } else { -1.0 },
        _ => (x * TAU).sin(),
    }
}

fn tone(f0: f32, f1: f32, dur: f32, kind: u8, vol: f32, curve: f32) -> Vec<f32> {
    let n = ((dur * RATE) as usize).max(1);
    let mut out = Vec::with_capacity(n);
    let mut ph = 0.0f32;
    for i in 0..n {
        let t = i as f32 / RATE;
        let f = f0 * (f1 / f0).powf(t / dur);
        ph += f / RATE;
        out.push(wave(kind, ph) * env(t, dur, curve) * vol);
    }
    out
}

// State-variable bandpass: cheap resonant noise that stays stable while swept.
fn noise(dur: f32, f0: f32, f1: f32, vol: f32, q: f32, curve: f32) -> Vec<f32> {
    let n = ((dur * RATE) as usize).max(1);
    let mut out = Vec::with_capacity(n);
    let mut low = 0.0f32;
    let mut band = 0.0f32;
    for i in 0..n {
        let t = i as f32 / RATE;
        let f = (f0 * (f1 / f0).powf(t / dur)).min(RATE * 0.22);
        let g = (PI * f / RATE).sin() * 1.4;
        let x = rand_f(-1.0, 1.0);
        low += g * band;
        let high = x - low - q * band;
        band += g * high;
        out.push(band * env(t, dur, curve) * vol);
    }
    out
}

fn mix(layers: &[(f32, Vec<f32>)]) -> Vec<f32> {
    let len = layers
        .iter()
        .map(|(d, s)| (d * RATE) as usize + s.len())
        .max()
        .unwrap_or(1);
    let mut out = vec![0.0f32; len];
    for (delay, samples) in layers {
        let off = (delay * RATE) as usize;
        for (i, s) in samples.iter().enumerate() {
            if off + i < len {
                out[off + i] += s;
            }
        }
    }
    for s in out.iter_mut() {
        *s = (*s * 1.15).tanh();
    }
    out
}

fn seq(freqs: &[f32], dur: f32, gap: f32, kind: u8, vol: f32) -> Vec<f32> {
    let layers: Vec<(f32, Vec<f32>)> = freqs
        .iter()
        .enumerate()
        .map(|(i, &f)| (i as f32 * gap, tone(f, f * 1.5, dur, kind, vol, 1.7)))
        .collect();
    mix(&layers)
}

// Loop frequencies are integer multiples of 1/12 Hz so the seam lands on a whole cycle.
fn ambience() -> Vec<f32> {
    let dur = 12.0;
    let n = (dur * RATE) as usize;
    let mut out = vec![0.0f32; n];
    let freqs = [41.25f32, 55.0, 82.5];
    let mut ph = [0.0f32; 3];
    let mut lp = 0.0f32;
    let mut nlow = 0.0f32;
    let mut nband = 0.0f32;
    let g = (PI * 760.0 / RATE).sin() * 1.2;
    for i in 0..n {
        let t = i as f32 / RATE;
        let mut s = 0.0f32;
        for k in 0..3 {
            let det = 1.0 + 0.004 * (TAU * (t / dur) * (k as f32 + 1.0)).sin();
            ph[k] += freqs[k] * det / RATE;
            s += wave(if k == 2 { 1 } else { 2 }, ph[k]) * if k == 2 { 0.16 } else { 0.3 };
        }
        lp += 0.035 * (s - lp);
        let hiss = rand_f(-1.0, 1.0);
        nlow += g * nband;
        let nh = hiss - nlow - 0.9 * nband;
        nband += g * nh;
        let lfo = 0.5 + 0.5 * (TAU * t / dur).sin();
        out[i] = (lp * (0.55 + 0.25 * lfo) + nband * 0.05 * (0.6 + 0.4 * lfo)) * 0.5;
    }
    out
}

fn wav(samples: &[f32]) -> Vec<u8> {
    let data = (samples.len() * 2) as u32;
    let mut v = Vec::with_capacity(44 + samples.len() * 2);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + data).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&(RATE as u32).to_le_bytes());
    v.extend_from_slice(&(RATE as u32 * 2).to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&data.to_le_bytes());
    for s in samples {
        v.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    v
}

fn table() -> Vec<(Sfx, Vec<f32>, f32, f32)> {
    vec![
        (Sfx::Shoot, tone(760.0, 430.0, 0.07, 1, 0.5, 1.4), 0.30, 0.05),
        (Sfx::Lance, mix(&[(0.0, tone(320.0, 90.0, 0.22, 2, 0.6, 1.5)), (0.0, noise(0.18, 1600.0, 300.0, 0.5, 1.1, 1.6))]), 0.34, 0.08),
        (Sfx::Nova, mix(&[(0.0, tone(190.0, 55.0, 0.5, 0, 0.7, 1.4)), (0.0, noise(0.42, 1900.0, 180.0, 0.5, 1.0, 1.7))]), 0.40, 0.10),
        (Sfx::Chain, tone(1400.0, 420.0, 0.13, 3, 0.4, 1.6), 0.28, 0.08),
        (Sfx::Mine, tone(300.0, 900.0, 0.12, 1, 0.4, 1.5), 0.28, 0.10),
        (Sfx::Hit, noise(0.05, 1500.0, 700.0, 0.6, 2.0, 1.2), 0.28, 0.035),
        (Sfx::Crit, tone(1150.0, 380.0, 0.13, 3, 0.5, 1.5), 0.36, 0.05),
        (Sfx::Kill, mix(&[(0.0, tone(330.0, 95.0, 0.17, 0, 0.6, 1.4)), (0.0, noise(0.09, 900.0, 220.0, 0.4, 1.2, 1.5))]), 0.36, 0.04),
        (Sfx::EliteKill, mix(&[(0.0, tone(220.0, 70.0, 0.3, 2, 0.5, 1.4)), (0.0, noise(0.2, 1200.0, 200.0, 0.5, 1.0, 1.6))]), 0.40, 0.08),
        (Sfx::Hurt, mix(&[(0.0, tone(190.0, 58.0, 0.32, 2, 0.7, 1.3)), (0.0, noise(0.24, 600.0, 120.0, 0.6, 1.0, 1.5))]), 0.50, 0.12),
        (Sfx::Shield, tone(880.0, 1320.0, 0.16, 1, 0.5, 1.5), 0.34, 0.10),
        (Sfx::Dash, noise(0.24, 420.0, 2600.0, 0.6, 1.4, 1.3), 0.34, 0.10),
        (Sfx::Gem, tone(1250.0, 1650.0, 0.05, 0, 0.4, 1.2), 0.22, 0.045),
        (Sfx::Pearl, mix(&[(0.0, tone(880.0, 1320.0, 0.13, 1, 0.5, 1.5)), (0.05, tone(1320.0, 1760.0, 0.16, 0, 0.3, 1.6))]), 0.32, 0.05),
        (Sfx::Potion, tone(420.0, 880.0, 0.3, 0, 0.5, 1.6), 0.36, 0.10),
        (Sfx::Relic, seq(&[523.0, 659.0, 784.0, 1046.0], 0.3, 0.09, 1, 0.4), 0.38, 0.20),
        (Sfx::Level, seq(&[523.0, 659.0, 784.0, 1047.0], 0.24, 0.07, 1, 0.4), 0.40, 0.20),
        (Sfx::Pick, mix(&[(0.0, tone(660.0, 990.0, 0.14, 1, 0.5, 1.5)), (0.07, tone(990.0, 1320.0, 0.18, 0, 0.3, 1.6))]), 0.36, 0.05),
        (Sfx::Reroll, tone(880.0, 1200.0, 0.1, 1, 0.4, 1.4), 0.28, 0.05),
        (Sfx::Wave, seq(&[392.0, 523.0, 659.0, 784.0], 0.5, 0.09, 0, 0.35), 0.36, 0.30),
        (Sfx::BossSpawn, mix(&[(0.0, tone(58.0, 42.0, 1.4, 2, 0.8, 1.1)), (0.0, tone(87.0, 62.0, 1.2, 1, 0.5, 1.2)), (0.0, noise(1.1, 220.0, 70.0, 0.5, 0.8, 1.4))]), 0.55, 0.50),
        (Sfx::BossAttack, tone(120.0, 220.0, 0.4, 1, 0.5, 1.5), 0.34, 0.20),
        (Sfx::Boom, mix(&[(0.0, noise(0.42, 700.0, 60.0, 0.8, 0.7, 1.4)), (0.0, tone(120.0, 38.0, 0.4, 0, 0.6, 1.3))]), 0.50, 0.06),
        (Sfx::Death, mix(&[(0.0, tone(320.0, 40.0, 1.3, 2, 0.8, 1.1)), (0.0, noise(1.2, 900.0, 60.0, 0.6, 0.7, 1.3))]), 0.55, 0.50),
        (Sfx::Unlock, seq(&[523.0, 784.0, 1046.0, 1318.0], 0.3, 0.08, 1, 0.4), 0.40, 0.20),
        (Sfx::Ui, tone(620.0, 900.0, 0.05, 3, 0.3, 1.2), 0.22, 0.03),
        (Sfx::Deny, tone(200.0, 140.0, 0.16, 3, 0.4, 1.4), 0.28, 0.10),
        (Sfx::Pulse, tone(96.0, 42.0, 0.22, 0, 0.8, 1.5), 0.42, 0.10),
        (Sfx::Chime, tone(196.0, 196.0, 0.45, 1, 0.35, 2.0), 0.26, 0.10),
    ]
}

pub async fn init() {
    if BANK.lock().map(|g| g.is_some()).unwrap_or(false) {
        return;
    }
    let mut clips = HashMap::new();
    for (id, samples, vol, gate) in table() {
        let sound = load_sound_from_bytes(&wav(&samples)).await;
        clips.insert(id, Clip { sound, vol, gate });
    }
    let ambience = load_sound_from_bytes(&wav(&ambience())).await;
    if let Ok(mut g) = BANK.lock() {
        *g = Some(Bank { clips, ambience, started: false });
    }
    apply_volume();
}

fn cfg() -> (f32, f32, bool) {
    *CFG.lock().unwrap_or_else(|e| e.into_inner())
}

fn apply_volume() {
    let (music, _, muted) = cfg();
    if let Ok(g) = BANK.lock() {
        if let Some(b) = g.as_ref() {
            set_sound_volume(&b.ambience, if muted { 0.0 } else { music * 0.6 });
        }
    }
}

pub fn configure(music: f32, sfx: f32, muted: bool) {
    if let Ok(mut c) = CFG.lock() {
        *c = (music.clamp(0.0, 1.0), sfx.clamp(0.0, 1.0), muted);
    }
    apply_volume();
}

/// Browsers only allow playback after a gesture; called on the first key/click/touch.
pub fn unlock() {
    let (music, _, muted) = cfg();
    if let Ok(mut g) = BANK.lock() {
        if let Some(b) = g.as_mut() {
            if !b.started {
                b.started = true;
                play_sound(&b.ambience, PlaySoundParams { looped: true, volume: if muted { 0.0 } else { music * 0.6 } });
            }
        }
    }
}

pub fn play(id: Sfx) {
    play_vol(id, 1.0);
}

pub fn play_vol(id: Sfx, mul: f32) {
    let (_, sfx, muted) = cfg();
    if muted || sfx <= 0.0 {
        return;
    }
    let Ok(g) = BANK.lock() else { return };
    let Some(bank) = g.as_ref() else { return };
    let Some(clip) = bank.clips.get(&id) else { return };
    let now = get_time();
    if clip.gate > 0.0 {
        let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(entry) = last.iter_mut().find(|(k, _)| *k == id) {
            if now - entry.1 < clip.gate as f64 {
                return;
            }
            entry.1 = now;
        } else {
            last.push((id, now));
        }
    }
    play_sound(&clip.sound, PlaySoundParams { looped: false, volume: (clip.vol * sfx * mul).min(1.0) });
}

pub fn pulse(intensity: f32, melodic: bool) {
    play_vol(Sfx::Pulse, 0.45 + intensity * 0.7);
    if melodic {
        play_vol(Sfx::Chime, 0.3 + intensity * 0.6);
    }
}
