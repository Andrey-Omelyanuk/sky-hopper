//! Synthesized sound effects without external assets.
//!
//! macroquad's optional `audio` feature links against ALSA development headers
//! on Linux, which are not available in this environment. Instead we synthesize
//! 16-bit mono WAV data in memory and pipe it to the first available system
//! player (`pw-play`, then `aplay`). If neither exists, the game stays silent.
//!
//! Event detection compares the current simulation state with the previous
//! frame, so the simulation itself remains free of presentation concerns.

use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::Arc;

use sky_sim::Sim;

const SAMPLE_RATE: u32 = 44_100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Player {
    PipeWire,
    Alsa,
}

#[derive(Debug, Clone, Copy)]
struct Prev {
    tick: u64,
    coins: usize,
    deaths: usize,
    goal: bool,
    lasers: usize,
    fireballs: usize,
    exploded: usize,
    grounded: bool,
}

impl Prev {
    fn from_sim(sim: &Sim) -> Self {
        let gameplay = sim.gameplay();
        Self {
            tick: sim.tick(),
            coins: gameplay.coins_taken,
            deaths: gameplay.deaths,
            goal: gameplay.goal_reached,
            lasers: gameplay.lasers().len(),
            fireballs: gameplay.fireballs().len(),
            exploded: explosions(gameplay),
            grounded: sim.player().grounded,
        }
    }
}

pub struct Sfx {
    player: Option<Player>,
    coin: Arc<[u8]>,
    jump: Arc<[u8]>,
    laser: Arc<[u8]>,
    fireball: Arc<[u8]>,
    explosion: Arc<[u8]>,
    hurt: Arc<[u8]>,
    win: Arc<[u8]>,
    drip_samples: Arc<[f32]>,
    prev: Prev,
}

impl Sfx {
    pub fn new(sim: &Sim) -> Self {
        let player = detect_player();
        if player.is_none() {
            eprintln!("sky-view: no pw-play/aplay found; sound disabled");
        }
        Self {
            player,
            coin: wav(&coin_samples()).into(),
            jump: wav(&jump_samples()).into(),
            laser: wav(&laser_samples()).into(),
            fireball: wav(&fireball_samples()).into(),
            explosion: wav(&explosion_samples()).into(),
            hurt: wav(&hurt_samples()).into(),
            win: wav(&win_samples()).into(),
            drip_samples: drip_samples().into(),
            prev: Prev::from_sim(sim),
        }
    }

    pub fn reset(&mut self, sim: &Sim) {
        self.prev = Prev::from_sim(sim);
    }

    /// Play a short demo of every effect; used by `--sfx-test`.
    pub fn play_all(&self) {
        for (name, sound) in [
            ("coin", &self.coin),
            ("jump", &self.jump),
            ("laser", &self.laser),
            ("fireball", &self.fireball),
            ("explosion", &self.explosion),
            ("hurt", &self.hurt),
            ("win", &self.win),
        ] {
            eprintln!("sfx: {name}");
            self.play(sound);
            std::thread::sleep(std::time::Duration::from_millis(400));
        }
        eprintln!("sfx: drip");
        self.play_samples(&self.drip_samples, 1.0);
    }

    /// Emit sounds for events that happened since the previous call.
    pub fn update(&mut self, sim: &Sim) {
        let gameplay = sim.gameplay();
        let player = sim.player();

        if gameplay.coins_taken > self.prev.coins {
            self.play(&self.coin);
        }
        if gameplay.deaths > self.prev.deaths {
            self.play(&self.hurt);
        }
        if gameplay.goal_reached && !self.prev.goal {
            self.play(&self.win);
        }
        if gameplay.lasers().len() > self.prev.lasers {
            self.play(&self.laser);
        }
        if gameplay.fireballs().len() > self.prev.fireballs {
            self.play(&self.fireball);
        }
        if explosions(gameplay) > self.prev.exploded {
            self.play(&self.explosion);
        }
        if player.alive && !player.grounded && self.prev.grounded && player.velocity.y < -50.0 {
            self.play(&self.jump);
        }

        let player_pos = sky_sim::Vec2::new(player.pos.x, player.pos.y);
        for drip in sim.drips().landed_between(self.prev.tick, sim.tick()) {
            let gain = drip_gain(player_pos.distance(drip.landing_pos()), drip.radius);
            if gain > 0.0 {
                self.play_samples(&self.drip_samples, gain);
            }
        }

        self.prev = Prev::from_sim(sim);
    }

    fn play_samples(&self, samples: &[f32], gain: f32) {
        let Some(player) = self.player else {
            return;
        };
        let scaled: Vec<f32> = samples
            .iter()
            .map(|sample| (sample * gain).clamp(-1.0, 1.0))
            .collect();
        let bytes: Arc<[u8]> = wav(&scaled).into();
        self.play_bytes(player, &bytes);
    }

    fn play(&self, data: &Arc<[u8]>) {
        let Some(player) = self.player else {
            return;
        };
        self.play_bytes(player, data);
    }

    fn play_bytes(&self, player: Player, data: &Arc<[u8]>) {
        let data = Arc::clone(data);
        std::thread::spawn(move || {
            let mut command = match player {
                Player::PipeWire => {
                    let mut command = Command::new("pw-play");
                    command.arg("-");
                    command
                }
                Player::Alsa => {
                    let mut command = Command::new("aplay");
                    command.args(["-q", "-"]);
                    command
                }
            };

            let Ok(mut child) = command
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            else {
                return;
            };
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(&data);
            }
            let _ = child.wait();
        });
    }
}

/// Distance attenuation for a drip. Full volume at the source, silent at the
/// radius. Squaring the linear falloff makes the change feel less abrupt.
pub fn drip_gain(distance: f32, radius: f32) -> f32 {
    if radius <= 0.0 || distance >= radius {
        return 0.0;
    }
    let t = (1.0 - distance / radius).clamp(0.0, 1.0);
    t * t
}

fn explosions(gameplay: &sky_sim::Gameplay) -> usize {
    gameplay
        .fireballs()
        .iter()
        .filter(|fireball| fireball.exploded)
        .count()
}

fn detect_player() -> Option<Player> {
    for (program, player) in [("pw-play", Player::PipeWire), ("aplay", Player::Alsa)] {
        let available = Command::new(program)
            .arg("--version")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|status| status.success())
            .unwrap_or(false);
        if available {
            return Some(player);
        }
    }
    None
}

#[derive(Debug, Clone, Copy)]
enum Wave {
    Sine,
    Square,
    Saw,
}

fn sweep(duration: f32, from: f32, to: f32, volume: f32, wave: Wave) -> Vec<f32> {
    let count = (duration * SAMPLE_RATE as f32).max(1.0) as usize;
    let mut samples = Vec::with_capacity(count);
    let mut phase = 0.0_f32;

    for index in 0..count {
        let t = index as f32 / count as f32;
        let frequency = from + (to - from) * t;
        phase += std::f32::consts::TAU * frequency / SAMPLE_RATE as f32;
        let value = match wave {
            Wave::Sine => phase.sin(),
            Wave::Square => {
                if phase.sin() >= 0.0 {
                    1.0
                } else {
                    -1.0
                }
            }
            Wave::Saw => (phase / std::f32::consts::TAU).fract() * 2.0 - 1.0,
        };
        samples.push(value * envelope(t) * volume);
    }
    samples
}

fn noise(duration: f32, volume: f32) -> Vec<f32> {
    let count = (duration * SAMPLE_RATE as f32).max(1.0) as usize;
    let mut state = 0x2545_f491_u32;
    let mut samples = Vec::with_capacity(count);

    for index in 0..count {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let unit = (state >> 8) as f32 / (1_u32 << 24) as f32;
        let t = index as f32 / count as f32;
        samples.push((unit * 2.0 - 1.0) * envelope(t) * volume);
    }
    samples
}

fn envelope(t: f32) -> f32 {
    let attack = smoothstep(0.0, 0.04, t);
    let release = 1.0 - smoothstep(0.6, 1.0, t);
    attack * release
}

fn smoothstep(edge0: f32, edge1: f32, value: f32) -> f32 {
    let t = ((value - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn mix(target: &mut [f32], source: &[f32], gain: f32) {
    for (value, extra) in target.iter_mut().zip(source.iter()) {
        *value = (*value + extra * gain).clamp(-1.0, 1.0);
    }
}

fn concat(parts: &[Vec<f32>]) -> Vec<f32> {
    let mut samples = Vec::new();
    for part in parts {
        samples.extend_from_slice(part);
    }
    samples
}

fn coin_samples() -> Vec<f32> {
    concat(&[
        sweep(0.055, 988.0, 988.0, 0.35, Wave::Sine),
        sweep(0.09, 1319.0, 1319.0, 0.32, Wave::Sine),
    ])
}

fn jump_samples() -> Vec<f32> {
    sweep(0.13, 320.0, 680.0, 0.35, Wave::Sine)
}

fn laser_samples() -> Vec<f32> {
    sweep(0.14, 1200.0, 320.0, 0.22, Wave::Square)
}

fn fireball_samples() -> Vec<f32> {
    let mut samples = sweep(0.28, 220.0, 90.0, 0.25, Wave::Saw);
    mix(&mut samples, &noise(0.28, 0.06), 1.0);
    samples
}

fn explosion_samples() -> Vec<f32> {
    let mut samples = sweep(0.35, 130.0, 45.0, 0.40, Wave::Sine);
    mix(&mut samples, &noise(0.35, 0.25), 1.0);
    samples
}

fn hurt_samples() -> Vec<f32> {
    sweep(0.40, 320.0, 70.0, 0.30, Wave::Square)
}

fn win_samples() -> Vec<f32> {
    concat(&[
        sweep(0.14, 523.25, 523.25, 0.30, Wave::Sine),
        sweep(0.14, 659.25, 659.25, 0.30, Wave::Sine),
        sweep(0.26, 783.99, 783.99, 0.32, Wave::Sine),
    ])
}

fn drip_samples() -> Vec<f32> {
    concat(&[
        sweep(0.05, 1800.0, 1200.0, 0.25, Wave::Sine),
        sweep(0.12, 420.0, 180.0, 0.18, Wave::Sine),
    ])
}

/// Encode mono f32 samples as a 16-bit PCM WAV file.
fn wav(samples: &[f32]) -> Vec<u8> {
    let data_len = samples.len() * 2;
    let mut bytes = Vec::with_capacity(44 + data_len);

    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&((36 + data_len) as u32).to_le_bytes());
    bytes.extend_from_slice(b"WAVE");
    bytes.extend_from_slice(b"fmt ");
    bytes.extend_from_slice(&16_u32.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    bytes.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    bytes.extend_from_slice(&2_u16.to_le_bytes());
    bytes.extend_from_slice(&16_u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&(data_len as u32).to_le_bytes());

    for &sample in samples {
        let value = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_has_a_valid_header_and_payload() {
        let bytes = wav(&[0.0, 0.5, -0.5]);
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(&bytes[8..12], b"WAVE");
        assert_eq!(&bytes[36..40], b"data");
        assert_eq!(bytes.len(), 44 + 3 * 2);
        let riff_size = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
        assert_eq!(riff_size as usize, bytes.len() - 8);
    }

    #[test]
    fn drip_sound_is_audible_next_to_the_drip() {
        assert!(drip_gain(0.0, 300.0) > 0.9);
        assert!(drip_gain(150.0, 300.0) > 0.2);
    }

    #[test]
    fn drip_sound_is_silent_far_from_the_drip() {
        assert_eq!(drip_gain(300.0, 300.0), 0.0);
        assert_eq!(drip_gain(400.0, 300.0), 0.0);
    }

    #[test]
    fn drip_sound_gets_quieter_with_distance() {
        let near = drip_gain(50.0, 300.0);
        let middle = drip_gain(150.0, 300.0);
        let far = drip_gain(250.0, 300.0);
        assert!(near > middle, "{near} should be louder than {middle}");
        assert!(middle > far, "{middle} should be louder than {far}");
    }

    #[test]
    fn tones_have_the_expected_length_and_range() {
        let samples = coin_samples();
        let expected = (0.055 * SAMPLE_RATE as f32) as usize + (0.09 * SAMPLE_RATE as f32) as usize;
        assert!((samples.len() as i32 - expected as i32).abs() <= 2);
        assert!(samples.iter().all(|sample| sample.abs() <= 1.0));
    }

    #[test]
    fn echo_cave_drips_are_audible_only_within_their_radius() {
        let level = sky_sim::Level::from_path(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../levels/level7.json"
        ))
        .expect("level7.json should load");
        let drips = sky_sim::Drips::from_level(&level);
        assert_eq!(drips.all().len(), 3);

        let listener = sky_sim::Vec2::new(180.0, 825.0);
        let near = drips
            .all()
            .iter()
            .find(|drip| drip.pos.x == 320.0)
            .expect("near drip");
        let far = drips
            .all()
            .iter()
            .find(|drip| drip.pos.x == 1250.0)
            .expect("far drip");

        let near_gain = drip_gain(listener.distance(near.landing_pos()), near.radius);
        let far_gain = drip_gain(listener.distance(far.landing_pos()), far.radius);
        assert!(near_gain > 0.0, "near drip should be audible");
        assert_eq!(far_gain, 0.0, "far drip should be silent");
    }
}
