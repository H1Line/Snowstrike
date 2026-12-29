//! Play Snowstrike's original mono PCM effects. The device callback owns the
//! mixer. Game ticks send short, bounded commands, never decoded audio buffers.
use anyhow::{Context, Result, bail};
use cpal::{
    FromSample, SampleFormat, SizedSample, Stream, StreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use glam::Vec3;
use snowstrike::{
    DT,
    arena::Surface,
    movement::Motion,
    player::Player,
    simulation::Event,
    throws::{Collider, Kind},
    training::Training,
    weapons::{Firearm, Gun, Slot},
};
use std::sync::{
    Arc,
    atomic::{AtomicU8, Ordering},
    mpsc,
};

macro_rules! bank {
    ($($id:ident => $name:literal),+ $(,)?)=>{
        #[derive(Clone,Copy,Debug,PartialEq,Eq)]
        enum Clip { $($id),+ }
        impl Clip {
            const ALL:&[Self]=&[$(Self::$id),+];
            fn wav(self)->&'static [u8] {
                match self { $(Self::$id=>include_bytes!(concat!("../../Assets/audio/",$name,".wav"))),+ }
            }
        }
    };
}

bank! {
    Wind=>"wind", Click=>"click", Start=>"start", End=>"end",
    Throw=>"gear7", Blast=>"gear6", Dash=>"dash", Heal=>"heal",
    Frost=>"gear0", Blizzard=>"gear1", Flurry=>"gear2", Avalanche=>"gear3",
    Icicle=>"gear4", Snowstorm=>"gear5", Polar=>"gear8",
    Hurt=>"hurt", Hurt2=>"hurt2", MagOut=>"mag_out", MagLock=>"mag_lock",
    Jump=>"jump", Slide=>"slide", Land=>"land", Land2=>"land2",
    Step=>"step", Step1=>"step1", Step2=>"step2", Step3=>"step3", Ice=>"ice",
    Hit=>"hit", Hit2=>"hit2", Glass=>"glass", Snow=>"snow", Snow2=>"snow2",
    Head=>"headshot", Confirm=>"confirm", Eliminate=>"eliminate", Cold=>"cold", Lemon=>"lemon",
    Kind0=>"kind0", Kind1=>"kind1", Kind2=>"kind2", Kind3=>"kind3", Kind4=>"kind4", Kind5=>"kind5",
}

impl Clip {
    fn gun(gun: Gun) -> Self {
        match gun {
            Gun::Frost | Gun::Guided => Self::Frost,
            Gun::Blizzard => Self::Blizzard,
            Gun::Flurry => Self::Flurry,
            Gun::Avalanche => Self::Avalanche,
            Gun::Icicle => Self::Icicle,
            Gun::Snowstorm => Self::Snowstorm,
            Gun::Lobber => Self::Blast,
            Gun::Polar => Self::Polar,
        }
    }
}
const RATE: f32 = 48000.;
const MAX_VOICES: usize = 48;

#[derive(Clone, Copy)]
struct Voice {
    samples: &'static [u8],
    at: f64,
    pitch: f32,
    stereo: [f32; 2],
}

impl Voice {
    fn new(clip: Clip, db: f32, pan: f32, pitch: f32) -> Self {
        // The fixed 44-byte header and sample format are checked for every
        // embedded source in the bank test. No external files are accepted.
        let gain = 10_f32.powf(db / 20.);
        let stereo = [
            (1. - pan).min(1.).sqrt() * gain,
            (1. + pan).min(1.).sqrt() * gain,
        ];
        Self {
            samples: &clip.wav()[44..],
            at: 0.,
            pitch,
            stereo,
        }
    }

    fn next(&mut self, step: f64) -> f32 {
        let i = self.at as usize;
        let pcm = |i: usize| {
            let pair = &self.samples[2 * i..2 * i + 2];
            f32::from(i16::from_le_bytes([pair[0], pair[1]])) / 32768.
        };
        let a = pcm(i);
        let b = pcm((i + 1).min(self.samples.len() / 2 - 1));
        let v = a + (b - a) * self.at.fract() as f32;
        self.at += f64::from(self.pitch) * step;
        v
    }

    fn finished(&self) -> bool {
        self.at as usize >= self.samples.len() / 2
    }
}

struct Mixer {
    live: Vec<Voice>,
    wind: Voice,
    step: f64,
}

impl Mixer {
    fn new(rate: u32) -> Self {
        Self {
            live: Vec::with_capacity(MAX_VOICES),
            wind: Voice::new(Clip::Wind, -9., 0., 1.),
            step: f64::from(RATE) / f64::from(rate),
        }
    }

    fn push(&mut self, voice: Voice) {
        if self.live.len() < MAX_VOICES {
            self.live.push(voice);
        }
    }

    fn render<T: FromSample<f32> + SizedSample>(
        &mut self,
        buffer: &mut [T],
        channels: usize,
        level: u8,
    ) {
        let gain = f32::from(level) * 0.01;
        for frame in buffer.chunks_exact_mut(channels) {
            let wind = self.wind.next(self.step) * self.wind.stereo[0];
            if self.wind.finished() {
                self.wind.at -= (self.wind.samples.len() / 2) as f64;
            }
            let mut l = wind;
            let mut r = wind;
            self.live.retain_mut(|v| {
                let t = v.next(self.step);
                l += t * v.stereo[0];
                r += t * v.stereo[1];
                !v.finished()
            });
            let sample = |s: f32| T::from_sample((s * gain).clamp(-1., 1.));
            if channels == 1 {
                frame[0] = sample((l + r) * 0.5);
            } else {
                frame[0] = sample(l);
                frame[1] = sample(r);
                frame[2..].fill(T::EQUILIBRIUM);
            }
        }
    }
}

fn output<T: FromSample<f32> + SizedSample>(
    device: &cpal::Device,
    config: StreamConfig,
    rx: mpsc::Receiver<Voice>,
    volume: Arc<AtomicU8>,
) -> Result<Stream> {
    let channels = usize::from(config.channels);
    let mut mixer = Mixer::new(config.sample_rate);
    let stream = device.build_output_stream(
        config,
        move |samples: &mut [T], _| {
            for effect in rx.try_iter() {
                mixer.push(effect);
            }
            mixer.render(samples, channels, volume.load(Ordering::Relaxed));
        },
        |err| eprintln!("Аудиовыход · {err}"),
        None,
    )?;
    stream.play()?;
    Ok(stream)
}

// Distance rather than time drives steps, with the original short landing
// filter. One frame off the floor while climbing stairs makes no landing sound.
#[derive(Default)]
struct Footfalls {
    quiet: f64,
    distance: f64,
    airborne: f64,
    fall: f32,
    sliding: bool,
}

impl Footfalls {
    fn tick(&mut self, p: &Player, m: &Motion) -> Option<Clip> {
        self.quiet = (self.quiet - DT).max(0.);
        if !m.grounded {
            let jump = self.airborne == 0. && p.velocity.y > 5. && self.quiet < 0.14;
            self.airborne += DT;
            self.fall = self.fall.max(-p.velocity.y);
            self.sliding = false;
            if jump {
                self.quiet = 0.22;
                return Some(Clip::Jump);
            }
            return None;
        }
        let landed = self.airborne >= 0.14 && self.fall > 3.5;
        self.airborne = 0.;
        self.fall = 0.;
        if m.slide > 0. {
            if self.sliding {
                return None;
            }
            self.sliding = true;
            self.distance = 0.;
            self.quiet = 0.32;
            return Some(Clip::Slide);
        }
        self.sliding = false;
        if landed && self.quiet == 0. {
            self.distance = 0.;
            self.quiet = 0.21;
            return Some(Clip::Land);
        }
        let speed = p.velocity.with_y(0.).length();
        if speed < 1. {
            self.distance = 0.;
            return None;
        }
        self.distance += f64::from(speed) * DT;
        if self.distance < 2.55 || self.quiet > 0. {
            return None;
        }
        self.distance = 0.;
        self.quiet = 0.225;
        Some(if m.ice { Clip::Ice } else { Clip::Step })
    }
}

#[derive(Default)]
struct Actions {
    feet: Footfalls,
    shots: u32,
    heals: u8,
    dash: u8,
    kind: Kind,
    reload: Option<Gun>,
    alive: bool,
    cold: bool,
    lemon: bool,
}

pub struct Audio {
    _stream: Stream,
    volume: Arc<AtomicU8>,
    cues: Cues,
}

struct Cues {
    tx: mpsc::SyncSender<Voice>,
    last: [Option<u32>; Clip::ALL.len()],
    actions: Vec<Actions>,
    finished: bool,
    seed: u32,
    step: usize,
}

impl Audio {
    pub fn open(level: u8) -> Result<Self> {
        let device = cpal::default_host()
            .default_output_device()
            .context("Нет звукового устройства")?;
        let config = device.default_output_config()?;
        let (tx, rx) = mpsc::sync_channel(MAX_VOICES);
        let volume = Arc::new(AtomicU8::new(level));
        let stream = match config.sample_format() {
            SampleFormat::F32 => output::<f32>(&device, config.into(), rx, volume.clone()),
            SampleFormat::I16 => output::<i16>(&device, config.into(), rx, volume.clone()),
            SampleFormat::I32 => output::<i32>(&device, config.into(), rx, volume.clone()),
            SampleFormat::U16 => output::<u16>(&device, config.into(), rx, volume.clone()),
            fmt => bail!("Неподдерживаемый звуковой формат {fmt:?}"),
        }?;
        Ok(Self {
            _stream: stream,
            volume,
            cues: Cues::new(tx),
        })
    }

    pub fn settings(&self, level: u8, click: bool) {
        self.volume.store(level, Ordering::Relaxed);
        if click {
            let _ = self.cues.tx.try_send(Voice::new(Clip::Click, -8., 0., 1.));
        }
    }

    pub fn tick(&mut self, g: &Training) {
        self.cues.tick(g);
    }
}

impl Cues {
    fn new(tx: mpsc::SyncSender<Voice>) -> Self {
        Self {
            tx,
            last: [None; Clip::ALL.len()],
            actions: Vec::new(),
            finished: false,
            seed: 0x9b8c5a01,
            step: 0,
        }
    }

    fn random(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / 16777216.
    }

    fn play(&mut self, g: &Training, key: Clip, spot: Option<Vec3>, db: f32) {
        let (pan, attenuation) = if let Some(at) = spot {
            let delta = at - g.view.camera.eye;
            let distance = delta.length();
            if distance > 38.
                || self.last[key as usize].is_some_and(|t| g.tick.saturating_sub(t) < 3)
            {
                return;
            }
            let pan = (g.view.camera.orientation.inverse() * delta).x / distance.max(1.);
            (pan.clamp(-1., 1.), 20. * (5. / distance.max(5.)).log10())
        } else {
            (0., 0.)
        };
        self.last[key as usize] = Some(g.tick);
        let alternate = self.random() < 0.5;
        let clip = match key {
            Clip::Step => {
                self.step = (self.step + 1 + (self.random() * 3.) as usize) % 4;
                [Clip::Step, Clip::Step1, Clip::Step2, Clip::Step3][self.step]
            }
            Clip::Hit if alternate => Clip::Hit2,
            Clip::Hurt if alternate => Clip::Hurt2,
            Clip::Snow if alternate => Clip::Snow2,
            Clip::Land if alternate => Clip::Land2,
            _ => key,
        };
        let pitch = if matches!(
            clip,
            Clip::Throw
                | Clip::Blast
                | Clip::Frost
                | Clip::Blizzard
                | Clip::Flurry
                | Clip::Avalanche
                | Clip::Icicle
                | Clip::Snowstorm
                | Clip::Polar
        ) {
            0.91 + self.random() * 0.18
        } else {
            0.95 + self.random() * 0.095
        };
        let _ = self
            .tx
            .try_send(Voice::new(clip, db + attenuation - 8., pan, pitch));
    }

    fn tick(&mut self, g: &Training) {
        if g.tick == 0 || g.finished() && self.finished {
            return;
        }
        if g.tick == 1 {
            self.actions.clear();
            self.last.fill(None);
            self.play(g, Clip::Start, None, 0.);
        }
        let mut actions = std::mem::take(&mut self.actions);
        actions.resize_with(g.players.len(), Actions::default);
        for (i, a) in actions.iter_mut().enumerate() {
            self.actor(g, i, a);
        }
        self.actions = actions;
        let mut confirm = None;
        let mut eliminated = false;
        for event in &g.sim.events {
            match event {
                Event::Horn => {
                    let _ = self.tx.try_send(Voice::new(Clip::Start, 0., 0., 1.));
                }
                Event::Salvo { center, .. } => self.play(g, Clip::Blast, Some(*center), 3.),
                Event::Impact {
                    contact,
                    kind,
                    melee,
                } => {
                    let key = match contact.collider {
                        _ if *melee => Clip::Glass,
                        Collider::Player { .. } => Clip::Hit,
                        Collider::Terrain(Surface::Ice) => Clip::Glass,
                        _ => Clip::Snow,
                    };
                    self.play(g, key, Some(contact.point), -3.);
                    if kind.is_grenade() {
                        self.play(g, Clip::Blast, Some(contact.point), 1.);
                    }
                }
                Event::Hurt {
                    owner,
                    target,
                    head,
                    lethal,
                    ..
                } => {
                    if *target == g.players[0].id
                        && self.last[Clip::Hurt as usize].is_none_or(|t| g.tick - t >= 7)
                    {
                        self.play(g, Clip::Hurt, None, 0.);
                    }
                    if *owner == g.players[0].id && owner != target {
                        if *head || confirm.is_none() {
                            confirm = Some(if *head { Clip::Head } else { Clip::Confirm });
                        }
                        eliminated |= *lethal;
                    } else if *lethal && let Some(p) = g.players.iter().find(|p| p.id == *target) {
                        self.play(g, Clip::Land, Some(p.position), 0.);
                    }
                }
                _ => {}
            }
        }
        if eliminated {
            self.play(g, Clip::Eliminate, None, 3.);
        } else if let Some(key) = confirm
            && self.last[key as usize].is_none_or(|t| g.tick - t >= 4)
        {
            self.play(g, key, None, 0.);
        }
        if g.finished() {
            self.play(g, Clip::End, None, 0.);
        }
        self.finished = g.finished();
    }

    fn actor(&mut self, g: &Training, i: usize, a: &mut Actions) {
        let p = &g.players[i];
        if p.hp == 0 {
            *a = Actions {
                shots: p.hand.shots,
                ..Default::default()
            };
            return;
        }
        let source = (g.focus() != i).then_some(p.position);
        if let Some(motion) = g.motion_for(i) {
            if let Some(key) = a.feet.tick(p, motion) {
                self.play(
                    g,
                    key,
                    Some(p.position),
                    if matches!(key, Clip::Step | Clip::Ice) {
                        -7.
                    } else {
                        -4.
                    },
                );
            }
            if motion.dash_ticks > a.dash {
                self.play(g, Clip::Dash, source, -2.);
            }
            a.dash = motion.dash_ticks;
        }
        let blade = p.guns.slot == Slot::Blade;
        if p.hand.shots > a.shots {
            if blade {
                self.play(g, Clip::Dash, Some(p.eye()), -4.);
            } else {
                self.play(
                    g,
                    match p.guns.firearm() {
                        Some(Firearm::Rocket) => Clip::Blast,
                        Some(Firearm::Gun(gun)) => Clip::gun(gun),
                        None => Clip::Throw,
                    },
                    Some(p.eye()),
                    0.,
                );
            }
        }
        if p.heals < a.heals {
            self.play(g, Clip::Heal, source, -2.);
        }
        let reload = p.guns.current().filter(|_| p.guns.refill > 0.);
        if a.alive && a.reload != reload {
            if reload.is_some() {
                self.play(g, Clip::MagOut, source, 0.);
            } else if a.reload == p.guns.current() {
                self.play(g, Clip::MagLock, source, 0.);
            }
        }
        let kind = p.kind();
        if g.focus() == i && a.kind != kind {
            use Clip::*;
            let clips = [
                Kind0, Kind1, Kind2, Kind3, Kind4, Kind5, Kind4, Kind3, Kind1, Kind3, Kind5,
            ];
            self.play(g, clips[kind as usize], None, 0.);
        }
        if !a.cold && p.cold > 0. {
            self.play(g, Clip::Cold, Some(p.position), 0.);
        }
        if !a.lemon && p.lemon > 0. {
            self.play(g, Clip::Lemon, Some(p.position), 0.);
        }
        a.shots = p.hand.shots;
        a.reload = reload;
        a.heals = p.heals;
        a.alive = true;
        a.kind = kind;
        a.cold = p.cold > 0.;
        a.lemon = p.lemon > 0.;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use snowstrike::{player::Trigger, training::Input};

    #[test]
    fn gunfire_and_reload_follow_each_bot_and_reset_for_a_new_match() {
        let (tx, rx) = mpsc::sync_channel(MAX_VOICES);
        let mut cues = Cues::new(tx);
        let mut g = Training::practice(&[], Default::default(), 42);
        g.step(Input::default());
        cues.tick(&g);
        assert_eq!(cues.actions.len(), 4);
        rx.try_iter().for_each(drop);
        g.tick += 1;
        for p in &mut g.players[1..3] {
            p.guns.slot = Slot::Primary;
            p.hand.shots += 1;
        }
        cues.tick(&g);
        assert_eq!(cues.last[Clip::Blizzard as usize], None); // outside 38 m
        assert_eq!(cues.last[Clip::Avalanche as usize], Some(2));
        assert_eq!(rx.try_iter().count(), 1);
        g.tick += 1;
        g.players[2].guns.refill = 1.;
        cues.tick(&g);
        assert_eq!(cues.last[Clip::MagOut as usize], Some(3));
        g.tick += 60;
        g.players[2].guns.refill = 0.;
        cues.tick(&g);
        assert_eq!(cues.last[Clip::MagLock as usize], Some(63));
        g.restart();
        g.step(Input::default());
        cues.tick(&g);
        assert_eq!(cues.last[Clip::Start as usize], Some(1));
        assert_eq!(cues.last[Clip::MagLock as usize], None);
    }

    #[test]
    fn rocket_and_capsules_use_the_original_lobber_and_throw_sounds() {
        use snowstrike::weapons::{Arsenal, Gadget};
        for gadget in Gadget::ALL {
            let (tx, _rx) = mpsc::sync_channel(MAX_VOICES);
            let mut cues = Cues::new(tx);
            let mut game = Training::new(&[], false);
            game.players[0].guns = Arsenal::default().with_gadget(Some(gadget));
            game.players[0].guns.slot = Slot::Gadget;
            game.step(Input {
                fire: Trigger::Tap,
                ..Input::default()
            });
            cues.tick(&game);
            assert_eq!(
                cues.last[Clip::Throw as usize],
                gadget.is_pod().then_some(1)
            );
            assert_eq!(
                cues.last[Clip::Blast as usize],
                (gadget == Gadget::Rocket).then_some(1)
            );
        }
    }

    #[test]
    fn embedded_waves_have_the_expected_pcm_layout() {
        for &clip in Clip::ALL {
            let bytes = clip.wav();
            let word = |offset| u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap());
            assert_eq!(&bytes[..4], b"RIFF", "{clip:?}");
            assert_eq!(&bytes[8..16], b"WAVEfmt ", "{clip:?}");
            assert_eq!(word(16), 16);
            assert_eq!(&bytes[20..24], &[1, 0, 1, 0], "mono PCM {clip:?}");
            assert_eq!(word(24), RATE as u32);
            assert_eq!(&bytes[32..36], &[2, 0, 16, 0], "16 bit {clip:?}");
            assert_eq!(&bytes[36..40], b"data");
            assert_eq!(word(40) as usize, bytes.len() - 44);
            assert!(bytes.len() > 44 && bytes.len().is_multiple_of(2));
        }
    }

    #[test]
    fn mixer_resamples_clips_and_respects_the_master_volume() {
        let mut mixer = Mixer::new(44100);
        let mut samples = [0_f32; 1024];
        let mut voice = Voice::new(Clip::Click, 0., 1., 1.);
        let source_size = voice.samples.len() / 2;
        voice.at = source_size as f64 - 1.;
        mixer.push(voice);
        mixer.render(&mut samples, 2, 0);
        assert!(samples.iter().all(|&x| x == 0.));
        assert!(mixer.live.is_empty());
        mixer.wind.stereo = [0., 0.];
        mixer.push(Voice::new(Clip::Throw, 0., 1., 1.));
        mixer.render(&mut samples, 2, 100);
        let stereo = samples.as_chunks::<2>().0;
        assert!(stereo.iter().all(|s| s[0] == 0.));
        assert!(stereo.iter().any(|s| s[1].abs() > 0.001));
        assert!((mixer.live[0].at - 512. * 48000. / 44100.).abs() < 1e-6);
        let mut mono = [0_i16; 1024];
        mixer.render(&mut mono, 1, 70);
        assert!(mono.iter().any(|&v| v != 0));
    }

    #[test]
    fn wind_wraps_and_polyphony_is_bounded() {
        let mut mixer = Mixer::new(48000);
        let size = mixer.wind.samples.len() / 2;
        mixer.wind.at = (size - 1) as f64;
        for _ in 0..MAX_VOICES + 2 {
            mixer.push(Voice::new(Clip::Click, 0., 0., 1.));
        }
        assert_eq!(mixer.live.len(), MAX_VOICES);
        let mut frames = [1_f32; 24];
        mixer.render(&mut frames, 6, 100);
        assert_eq!(mixer.wind.at, 3.);
        for frame in frames.as_chunks::<6>().0 {
            assert_eq!(&frame[2..], &[0.; 4]);
            assert!(frame.iter().all(|v| v.abs() <= 1.));
        }
    }

    #[test]
    fn throw_impact_confirmation_and_elimination_follow_the_simulation() {
        for kind in [Kind::Snow, Kind::Stone] {
            let mut g = Training::new(&[Kind::Stone], false);
            g.players[1].shield = 0.;
            let (tx, rx) = mpsc::sync_channel(MAX_VOICES);
            let mut cues = Cues::new(tx);
            g.step(Input {
                ammo: Some(kind),
                fire: Trigger::Tap,
                ..Input::default()
            });
            cues.tick(&g);
            assert_eq!(cues.last[Clip::Throw as usize], Some(1));
            for _ in 0..4 {
                g.step(Input::default());
                cues.tick(&g);
            }
            assert!(rx.try_iter().count() >= 4);
            assert_eq!(cues.last[Clip::Hit as usize], Some(5));
            assert_eq!(
                cues.last[Clip::Head as usize],
                (kind == Kind::Snow).then_some(5)
            );
            assert_eq!(
                cues.last[Clip::Eliminate as usize],
                (kind == Kind::Stone).then_some(5)
            );
            assert_eq!(cues.last[Clip::Confirm as usize], None);
        }
    }

    #[test]
    fn a_single_airborne_tick_is_not_a_landing() {
        let mut g = Training::new(&[], false);
        let mut feet = Footfalls::default();
        g.players[0].velocity.y = -6.;
        assert_eq!(feet.tick(&g.players[0], &g.motion), None);
        g.motion.grounded = true;
        assert_eq!(feet.tick(&g.players[0], &g.motion), None);
        g.motion.grounded = false;
        for _ in 0..10 {
            assert_eq!(feet.tick(&g.players[0], &g.motion), None);
        }
        g.motion.grounded = true;
        assert_eq!(feet.tick(&g.players[0], &g.motion), Some(Clip::Land));
        assert_eq!(feet.tick(&g.players[0], &g.motion), None);
    }
}
