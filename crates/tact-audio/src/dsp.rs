//! Pure-code procedural DSP mechanical switch synthesizer (zero external audio assets).

use std::collections::HashMap;
use std::f32::consts::TAU;
use std::sync::Arc;

use kira::Frame;
use kira::sound::static_sound::{StaticSoundData, StaticSoundSettings};
use tact_core::traits::SynthesizedVoice;
use tact_core::{
    AcousticParams, BuiltinProfile, KeyAction, KeySizeClass, PhysicalKey, SoundSource,
};

/// Standard synthesis sample rate in Hz.
pub const SAMPLE_RATE: u32 = 44_100;

/// Number of deterministic phase/micro-timbre variants synthesized per voice slot.
pub const VARIANTS_PER_SLOT: usize = 4;

const ALL_SIZE_CLASSES: [KeySizeClass; 5] = [
    KeySizeClass::Standard,
    KeySizeClass::Space,
    KeySizeClass::Enter,
    KeySizeClass::Backspace,
    KeySizeClass::Modifier,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct CacheKey {
    profile: BuiltinProfile,
    /// Quantized to `0..=100` to avoid rebuilding on sub-percent float noise.
    click_q: u8,
    thock_q: u8,
    release_q: u8,
    size: KeySizeClass,
    action: KeyAction,
    variant: usize,
}

/// Pre-synthesized bank of procedural DSP voices for [`BuiltinProfile`] presets.
pub struct DspSoundBank {
    profile: BuiltinProfile,
    params: AcousticParams,
    voices: HashMap<CacheKey, StaticSoundData>,
    raw_voices: HashMap<CacheKey, SynthesizedVoice>,
}

impl DspSoundBank {
    /// Creates and pre-synthesizes a bank for the given built-in profile and parameters.
    #[must_use]
    pub fn new(profile: BuiltinProfile, params: AcousticParams) -> Self {
        let mut bank = Self {
            profile,
            params: params.clamped(),
            voices: HashMap::new(),
            raw_voices: HashMap::new(),
        };
        bank.rebuild(profile, params);
        bank
    }

    /// Re-synthesizes variants if profile or quantized acoustic parameters changed.
    pub fn update(&mut self, profile: BuiltinProfile, params: AcousticParams) {
        let clamped = params.clamped();
        if self.profile == profile
            && quantize(self.params.click) == quantize(clamped.click)
            && quantize(self.params.thock) == quantize(clamped.thock)
            && quantize(self.params.release) == quantize(clamped.release)
        {
            return;
        }
        self.rebuild(profile, clamped);
    }

    /// Returns a ready-to-play `StaticSoundData` for the given key event and variant index.
    #[must_use]
    pub fn pick_static(
        &self,
        key: PhysicalKey,
        action: KeyAction,
        variant_index: usize,
    ) -> Option<StaticSoundData> {
        let variant = (variant_index + key.variant_seed()) % VARIANTS_PER_SLOT;
        let cache_key = CacheKey {
            profile: self.profile,
            click_q: quantize(self.params.click),
            thock_q: quantize(self.params.thock),
            release_q: quantize(self.params.release),
            size: key.size_class(),
            action,
            variant,
        };
        self.voices.get(&cache_key).cloned()
    }

    fn rebuild(&mut self, profile: BuiltinProfile, params: AcousticParams) {
        self.profile = profile;
        self.params = params.clamped();
        self.voices.clear();
        self.raw_voices.clear();

        let click_q = quantize(self.params.click);
        let thock_q = quantize(self.params.thock);
        let release_q = quantize(self.params.release);

        for size in ALL_SIZE_CLASSES {
            for action in [KeyAction::Down, KeyAction::Up] {
                for variant in 0..VARIANTS_PER_SLOT {
                    let samples = synthesize_voice(profile, size, action, self.params, variant);
                    let frames: Arc<[Frame]> =
                        samples.iter().copied().map(Frame::from_mono).collect();
                    let sound = StaticSoundData {
                        sample_rate: SAMPLE_RATE,
                        frames,
                        settings: StaticSoundSettings::default(),
                        slice: None,
                    };
                    let key = CacheKey {
                        profile,
                        click_q,
                        thock_q,
                        release_q,
                        size,
                        action,
                        variant,
                    };
                    self.voices.insert(key, sound);
                    self.raw_voices.insert(
                        key,
                        SynthesizedVoice {
                            sample_rate: SAMPLE_RATE,
                            samples,
                        },
                    );
                }
            }
        }
    }
}

impl SoundSource for DspSoundBank {
    fn name(&self) -> &str {
        self.profile.display_name()
    }

    fn resolve_voice(
        &self,
        key: PhysicalKey,
        action: KeyAction,
        params: AcousticParams,
        variant_index: usize,
    ) -> Option<SynthesizedVoice> {
        let variant = (variant_index + key.variant_seed()) % VARIANTS_PER_SLOT;
        let clamped = params.clamped();
        let cache_key = CacheKey {
            profile: self.profile,
            click_q: quantize(clamped.click),
            thock_q: quantize(clamped.thock),
            release_q: quantize(clamped.release),
            size: key.size_class(),
            action,
            variant,
        };
        if let Some(cached) = self.raw_voices.get(&cache_key) {
            return Some(cached.clone());
        }
        Some(SynthesizedVoice {
            sample_rate: SAMPLE_RATE,
            samples: synthesize_voice(self.profile, key.size_class(), action, clamped, variant),
        })
    }
}

fn quantize(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 100.0).round() as u8
}

/// Deterministic synthesis entry point producing mono `f32` samples in `[-0.95, 0.95]`.
#[must_use]
pub fn synthesize_voice(
    profile: BuiltinProfile,
    size: KeySizeClass,
    action: KeyAction,
    params: AcousticParams,
    variant: usize,
) -> Vec<f32> {
    let params = params.clamped();
    let seed = seed_for(profile, size, action, variant);
    let mut rng = Xorshift64(seed);
    let micro_pitch = 1.0 + (rng.next_signed() * 0.035);

    let mut buf = match profile {
        BuiltinProfile::Rainy75Pro => {
            synth_resonant_model(&RAINY75_MODEL, size, action, params, micro_pitch, &mut rng)
        }
        BuiltinProfile::MchoseK99 => synth_resonant_model(
            &MCHOSE_K99_MODEL,
            size,
            action,
            params,
            micro_pitch,
            &mut rng,
        ),
        BuiltinProfile::Creamy => {
            synth_resonant_model(&CREAMY_MODEL, size, action, params, micro_pitch, &mut rng)
        }
        BuiltinProfile::WallhackK001 => synth_resonant_model(
            &WALLHACK_K001_MODEL,
            size,
            action,
            params,
            micro_pitch,
            &mut rng,
        ),
        BuiltinProfile::AulaF75Max => {
            synth_resonant_model(&AULA_F75_MODEL, size, action, params, micro_pitch, &mut rng)
        }
        BuiltinProfile::Thock => synth_thock(size, action, params, micro_pitch, &mut rng),
        BuiltinProfile::Clicky => synth_clicky(size, action, params, micro_pitch, &mut rng),
        BuiltinProfile::Typewriter => synth_typewriter(size, action, params, micro_pitch, &mut rng),
    };

    if matches!(action, KeyAction::Up) {
        let release_scale = 0.25 + params.release * 0.65;
        for s in &mut buf {
            *s *= release_scale;
        }
    }

    // Apply short 1.5ms fade-in/out de-click envelope and soft-limit.
    let fade_samples = ((SAMPLE_RATE as f32) * 0.0012) as usize;
    let len = buf.len();
    for (i, sample) in buf.iter_mut().enumerate() {
        let mut env = 1.0;
        if i < fade_samples {
            env *= (i as f32) / (fade_samples.max(1) as f32);
        }
        if i + fade_samples >= len {
            let rem = len.saturating_sub(i);
            env *= (rem as f32) / (fade_samples.max(1) as f32);
        }
        let val = (*sample * env).tanh() * 0.92;
        *sample = if val.is_finite() {
            val.clamp(-0.95, 0.95)
        } else {
            0.0
        };
    }

    buf
}

fn synth_thock(
    size: KeySizeClass,
    action: KeyAction,
    params: AcousticParams,
    micro_pitch: f32,
    rng: &mut Xorshift64,
) -> Vec<f32> {
    let is_up = action == KeyAction::Up;
    let base_dur_ms = match (size, is_up) {
        (KeySizeClass::Space, false) => 62.0,
        (KeySizeClass::Enter | KeySizeClass::Backspace, false) => 54.0,
        (_, false) => 44.0,
        (KeySizeClass::Space, true) => 36.0,
        (_, true) => 28.0,
    };
    let len = ms_to_samples(base_dur_ms);
    let mut out = vec![0.0_f32; len];

    // Deep PBT thock body frequency shifted lower as `params.thock` increases.
    let size_pitch = match size {
        KeySizeClass::Space => 0.64,
        KeySizeClass::Enter | KeySizeClass::Backspace => 0.78,
        KeySizeClass::Modifier => 0.88,
        KeySizeClass::Standard => 1.0,
    };
    let up_shift = if is_up { 1.32 } else { 1.0 };
    let body_freq = (540.0 - params.thock * 220.0) * size_pitch * up_shift * micro_pitch;
    let cavity_freq = (240.0 - params.thock * 60.0) * size_pitch * up_shift;

    // 1) Damped noise impact filtered through warm low-pass + mid-low band-pass.
    let mut lp = Biquad::lowpass(SAMPLE_RATE as f32, 950.0 + params.click * 1400.0, 0.75);
    let mut body_bp = Biquad::bandpass(SAMPLE_RATE as f32, body_freq.max(120.0), 2.4);

    let impact_decay = if is_up { 0.0045 } else { 0.0075 };
    let body_decay = if is_up { 0.0065 } else { 0.0115 };
    let cavity_gain = match (size, is_up) {
        (KeySizeClass::Space, false) => 0.62,
        (KeySizeClass::Enter | KeySizeClass::Backspace, false) => 0.44,
        (KeySizeClass::Modifier, false) => 0.28,
        (_, false) => 0.18,
        (_, true) => 0.14,
    };

    for (i, slot) in out.iter_mut().enumerate() {
        let t = (i as f32) / (SAMPLE_RATE as f32);
        let noise = rng.next_signed();
        let impulse = (-t / impact_decay).exp();
        let exc = noise * impulse * 0.85;

        let warm_noise = lp.process(exc) * (0.45 + params.thock * 0.45);
        let body = body_bp.process(exc * 1.8) * (0.75 + params.thock * 0.65);

        // 2) Modal bottom-out thump + large-key hollow cavity resonance.
        let thump_env = (-t / body_decay).exp();
        let thump = (TAU * body_freq * t).sin() * thump_env * (0.32 + params.thock * 0.35);

        let cavity_env = (-t / (body_decay * 1.45)).exp();
        let cavity =
            (TAU * cavity_freq * t + 0.3).sin() * cavity_env * cavity_gain * (0.6 + params.thock);

        // 3) Subtle stem click controlled by `params.click`.
        let click_env = (-t / 0.0014).exp();
        let stem_click = (TAU * (2400.0 * up_shift) * t).sin() * click_env * params.click * 0.30;

        *slot = warm_noise + body + thump + cavity + stem_click;
    }

    out
}

fn synth_clicky(
    size: KeySizeClass,
    action: KeyAction,
    params: AcousticParams,
    micro_pitch: f32,
    rng: &mut Xorshift64,
) -> Vec<f32> {
    let is_up = action == KeyAction::Up;
    let base_dur_ms = match (size, is_up) {
        (KeySizeClass::Space, false) => 48.0,
        (KeySizeClass::Enter | KeySizeClass::Backspace, false) => 44.0,
        (_, false) => 38.0,
        (_, true) => 26.0,
    };
    let len = ms_to_samples(base_dur_ms);
    let mut out = vec![0.0_f32; len];

    let size_pitch = match size {
        KeySizeClass::Space => 0.76,
        KeySizeClass::Enter | KeySizeClass::Backspace => 0.86,
        KeySizeClass::Modifier => 0.93,
        KeySizeClass::Standard => 1.0,
    };

    let click_freq =
        (4400.0 + params.click * 1200.0) * micro_pitch * if is_up { 1.12 } else { 1.0 };
    let body_freq = (920.0 - params.thock * 320.0) * size_pitch * micro_pitch;
    let second_impulse_t = if is_up { 0.0032 } else { 0.0058 };

    let mut click_bp = Biquad::bandpass(SAMPLE_RATE as f32, click_freq, 3.2);
    let mut body_bp = Biquad::bandpass(SAMPLE_RATE as f32, body_freq.max(180.0), 2.1);

    for (i, slot) in out.iter_mut().enumerate() {
        let t = (i as f32) / (SAMPLE_RATE as f32);
        let noise = rng.next_signed();

        // Crisp initial click-jacket / click-bar snap at t = 0.
        let click_env = (-t / 0.0018).exp();
        let click_exc = noise * click_env * (0.7 + params.click * 0.9);
        let snap = click_bp.process(click_exc * 1.9)
            + (TAU * click_freq * t).sin() * (-t / 0.0014).exp() * (0.35 + params.click * 0.55);

        // Delayed bottom-out / return body thud at ~5.8 ms (key-down) or ~3.2 ms (key-up).
        let bottom_out = if t >= second_impulse_t {
            let tb = t - second_impulse_t;
            let body_env = (-tb / 0.0072).exp();
            let exc = noise * (-tb / 0.0040).exp();
            let housing = body_bp.process(exc * 1.6) * (0.45 + params.thock * 0.55);
            let modal = (TAU * body_freq * tb).sin() * body_env * (0.28 + params.thock * 0.35);
            housing + modal
        } else {
            0.0
        };

        *slot = snap + bottom_out;
    }

    out
}

fn synth_typewriter(
    size: KeySizeClass,
    action: KeyAction,
    params: AcousticParams,
    micro_pitch: f32,
    rng: &mut Xorshift64,
) -> Vec<f32> {
    let is_up = action == KeyAction::Up;
    let is_carriage_bell = !is_up && size == KeySizeClass::Enter;
    let base_dur_ms = if is_carriage_bell {
        115.0
    } else if is_up {
        34.0
    } else {
        56.0
    };
    let len = ms_to_samples(base_dur_ms);
    let mut out = vec![0.0_f32; len];

    let strike_freq = (2800.0 + params.click * 1400.0) * micro_pitch;
    let platen_freq = (390.0 - params.thock * 110.0) * micro_pitch;
    let linkage_delay = if is_up { 0.004 } else { 0.0085 };

    let mut metal_bp = Biquad::bandpass(SAMPLE_RATE as f32, strike_freq, 3.6);
    let mut platen_lp = Biquad::lowpass(SAMPLE_RATE as f32, 1100.0, 0.9);

    for (i, slot) in out.iter_mut().enumerate() {
        let t = (i as f32) / (SAMPLE_RATE as f32);
        let noise = rng.next_signed();

        // Linkage / typebar snap at t = 0.
        let link_env = (-t / 0.0022).exp();
        let metal = metal_bp.process(noise * link_env * 2.2) * (0.55 + params.click * 0.6);

        // Platen / ink-ribbon impact slightly later.
        let platen = if t >= linkage_delay {
            let tp = t - linkage_delay;
            let p_env = (-tp / 0.0088).exp();
            let strike_tone = (TAU * platen_freq * tp).sin() * p_env * (0.42 + params.thock * 0.40);
            let overtone = (TAU * (platen_freq * 2.75) * tp).sin() * (-tp / 0.0038).exp() * 0.24;
            let thud = platen_lp.process(noise * (-tp / 0.005).exp()) * 0.65;
            strike_tone + overtone + thud
        } else {
            0.0
        };

        // Restrained carriage-return mechanical bell chime on Enter key-down.
        let bell = if is_carriage_bell && t >= 0.012 {
            let tb = t - 0.012;
            let f1 = 2580.0 * micro_pitch;
            let f2 = 5160.0 * micro_pitch;
            let ping = (TAU * f1 * tb).sin() * (-tb / 0.028).exp() * 0.22
                + (TAU * f2 * tb).sin() * (-tb / 0.015).exp() * 0.10;
            ping * (0.5 + params.click * 0.5)
        } else {
            0.0
        };

        *slot = metal + platen + bell;
    }

    out
}

struct ResonantModel {
    dur_standard_ms: f32,
    dur_space_ms: f32,
    dur_up_ms: f32,
    body_hz: f32,
    formant_hz: f32,
    formant_q: f32,
    secondary_hz: f32,
    lowpass_hz: f32,
    up_pitch_mul: f32,
    impact_decay_s: f32,
    body_decay_s: f32,
    cavity_gain: f32,
    snap_gain: f32,
}

const RAINY75_MODEL: ResonantModel = ResonantModel {
    dur_standard_ms: 38.0,
    dur_space_ms: 52.0,
    dur_up_ms: 25.0,
    body_hz: 410.0,
    formant_hz: 1080.0,
    formant_q: 3.2,
    secondary_hz: 2150.0,
    lowpass_hz: 2400.0,
    up_pitch_mul: 1.38,
    impact_decay_s: 0.0048,
    body_decay_s: 0.0082,
    cavity_gain: 0.24,
    snap_gain: 0.44,
};

const MCHOSE_K99_MODEL: ResonantModel = ResonantModel {
    dur_standard_ms: 52.0,
    dur_space_ms: 68.0,
    dur_up_ms: 32.0,
    body_hz: 285.0,
    formant_hz: 640.0,
    formant_q: 2.2,
    secondary_hz: 1120.0,
    lowpass_hz: 880.0,
    up_pitch_mul: 1.24,
    impact_decay_s: 0.0072,
    body_decay_s: 0.0125,
    cavity_gain: 0.42,
    snap_gain: 0.20,
};

const CREAMY_MODEL: ResonantModel = ResonantModel {
    dur_standard_ms: 44.0,
    dur_space_ms: 58.0,
    dur_up_ms: 28.0,
    body_hz: 370.0,
    formant_hz: 900.0,
    formant_q: 2.8,
    secondary_hz: 1480.0,
    lowpass_hz: 1550.0,
    up_pitch_mul: 1.30,
    impact_decay_s: 0.0056,
    body_decay_s: 0.0095,
    cavity_gain: 0.30,
    snap_gain: 0.34,
};

const WALLHACK_K001_MODEL: ResonantModel = ResonantModel {
    dur_standard_ms: 28.0,
    dur_space_ms: 36.0,
    dur_up_ms: 20.0,
    body_hz: 520.0,
    formant_hz: 2150.0,
    formant_q: 2.9,
    secondary_hz: 3400.0,
    lowpass_hz: 4800.0,
    up_pitch_mul: 1.36,
    impact_decay_s: 0.0022,
    body_decay_s: 0.0046,
    cavity_gain: 0.12,
    snap_gain: 0.65,
};

const AULA_F75_MODEL: ResonantModel = ResonantModel {
    dur_standard_ms: 42.0,
    dur_space_ms: 54.0,
    dur_up_ms: 26.0,
    body_hz: 410.0,
    formant_hz: 1420.0,
    formant_q: 3.5,
    secondary_hz: 2280.0,
    lowpass_hz: 2900.0,
    up_pitch_mul: 1.42,
    impact_decay_s: 0.0042,
    body_decay_s: 0.0076,
    cavity_gain: 0.26,
    snap_gain: 0.52,
};

fn synth_resonant_model(
    model: &ResonantModel,
    size: KeySizeClass,
    action: KeyAction,
    params: AcousticParams,
    micro_pitch: f32,
    rng: &mut Xorshift64,
) -> Vec<f32> {
    let is_up = action == KeyAction::Up;
    let dur_ms = match (size, is_up) {
        (_, true) => model.dur_up_ms,
        (KeySizeClass::Space, false) => model.dur_space_ms,
        (KeySizeClass::Enter | KeySizeClass::Backspace, false) => {
            (model.dur_standard_ms + model.dur_space_ms) * 0.5
        }
        (_, false) => model.dur_standard_ms,
    };
    let len = ms_to_samples(dur_ms);
    let mut out = vec![0.0_f32; len];

    let size_pitch = match size {
        KeySizeClass::Space => 0.68,
        KeySizeClass::Enter | KeySizeClass::Backspace => 0.80,
        KeySizeClass::Modifier => 0.90,
        KeySizeClass::Standard => 1.0,
    };
    let up_shift = if is_up { model.up_pitch_mul } else { 1.0 };

    // Apply user's 3-slider Switch Tuner parameters around each keyboard's voiced center.
    let body_freq =
        (model.body_hz * (1.28 - params.thock * 0.45)) * size_pitch * up_shift * micro_pitch;
    let formant_freq = (model.formant_hz * (0.85 + params.click * 0.35))
        * size_pitch.sqrt()
        * up_shift
        * micro_pitch;
    let secondary_freq =
        (model.secondary_hz * (0.85 + params.click * 0.35)) * up_shift * micro_pitch;
    let lp_cutoff = (model.lowpass_hz * (0.75 + params.click * 0.65)).clamp(350.0, 9000.0);

    let mut lp = Biquad::lowpass(SAMPLE_RATE as f32, lp_cutoff, 0.8);
    let mut formant_bp = Biquad::bandpass(SAMPLE_RATE as f32, formant_freq, model.formant_q);
    let mut secondary_bp = Biquad::bandpass(SAMPLE_RATE as f32, secondary_freq, 2.6);

    let stab_boost = match (size, is_up) {
        (KeySizeClass::Space, false) => 1.85,
        (KeySizeClass::Enter | KeySizeClass::Backspace, false) => 1.45,
        _ => 1.0,
    };

    for (i, slot) in out.iter_mut().enumerate() {
        let t = (i as f32) / (SAMPLE_RATE as f32);
        let noise = rng.next_signed();

        let impact = noise * (-t / model.impact_decay_s).exp();
        let smoothed = lp.process(impact) * (0.35 + params.thock * 0.55);
        let marble = formant_bp.process(impact * 1.9) * (0.45 + params.click * 0.45);
        let snap = secondary_bp.process(noise * (-t / 0.0018).exp() * 1.7)
            * model.snap_gain
            * (0.4 + params.click * 0.9);

        let body_env = (-t / model.body_decay_s).exp();
        let body_tone = (TAU * body_freq * t).sin()
            * body_env
            * model.cavity_gain
            * stab_boost
            * (0.55 + params.thock * 0.65);

        let cavity_tone = (TAU * (body_freq * 0.58) * t + 0.4).sin()
            * (-t / (model.body_decay_s * 1.35)).exp()
            * model.cavity_gain
            * 0.55
            * stab_boost
            * params.thock;

        *slot = smoothed + marble + snap + body_tone + cavity_tone;
    }

    out
}

fn ms_to_samples(ms: f32) -> usize {
    ((SAMPLE_RATE as f32) * (ms / 1000.0)).round().max(64.0) as usize
}

fn seed_for(profile: BuiltinProfile, size: KeySizeClass, action: KeyAction, variant: usize) -> u64 {
    let p = match profile {
        BuiltinProfile::Thock => 1_u64,
        BuiltinProfile::Clicky => 2,
        BuiltinProfile::Typewriter => 3,
        BuiltinProfile::Rainy75Pro => 4,
        BuiltinProfile::MchoseK99 => 5,
        BuiltinProfile::Creamy => 6,
        BuiltinProfile::WallhackK001 => 7,
        BuiltinProfile::AulaF75Max => 8,
    };
    let s = match size {
        KeySizeClass::Standard => 10_u64,
        KeySizeClass::Space => 20,
        KeySizeClass::Enter => 30,
        KeySizeClass::Backspace => 40,
        KeySizeClass::Modifier => 50,
    };
    let a = match action {
        KeyAction::Down => 100_u64,
        KeyAction::Up => 200,
    };
    0x9E37_79B9_7F4A_7C15_u64
        ^ (p.wrapping_mul(0xBF58_476D_1CE4_E5B9))
        ^ (s.wrapping_mul(0x94D0_49BB_1331_11EB))
        ^ (a.wrapping_mul(0xD6E8_FEB8_6659_FD93))
        ^ ((variant as u64 + 1).wrapping_mul(0xA5A5_5A5A_1234_5679))
}

struct Xorshift64(u64);

impl Xorshift64 {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn next_signed(&mut self) -> f32 {
        let bits = (self.next_u64() >> 40) as u32;
        let unit = (bits as f32) / ((1_u32 << 24) as f32);
        unit * 2.0 - 1.0
    }
}

struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl Biquad {
    fn bandpass(sample_rate: f32, freq: f32, q: f32) -> Self {
        let omega = TAU * (freq.clamp(20.0, sample_rate * 0.45) / sample_rate);
        let sin_w = omega.sin();
        let cos_w = omega.cos();
        let alpha = sin_w / (2.0 * q.max(0.2));
        let a0 = 1.0 + alpha;
        Self {
            b0: alpha / a0,
            b1: 0.0,
            b2: -alpha / a0,
            a1: (-2.0 * cos_w) / a0,
            a2: (1.0 - alpha) / a0,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
        }
    }

    fn lowpass(sample_rate: f32, freq: f32, q: f32) -> Self {
        let omega = TAU * (freq.clamp(20.0, sample_rate * 0.45) / sample_rate);
        let sin_w = omega.sin();
        let cos_w = omega.cos();
        let alpha = sin_w / (2.0 * q.max(0.2));
        let a0 = 1.0 + alpha;
        Self {
            b0: ((1.0 - cos_w) * 0.5) / a0,
            b1: (1.0 - cos_w) / a0,
            b2: ((1.0 - cos_w) * 0.5) / a0,
            a1: (-2.0 * cos_w) / a0,
            a2: (1.0 - alpha) / a0,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
        }
    }

    fn process(&mut self, x0: f32) -> f32 {
        let y0 = self.b0 * x0 + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x0;
        self.y2 = self.y1;
        self.y1 = y0;
        y0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rms(samples: &[f32]) -> f32 {
        let sum: f32 = samples.iter().map(|s| s * s).sum();
        (sum / (samples.len().max(1) as f32)).sqrt()
    }

    fn low_band_ratio(samples: &[f32]) -> f32 {
        // Simple 1-pole lowpass (~400 Hz) energy ratio to verify bass/cavity weighting.
        let rc = 1.0 / (TAU * 400.0);
        let dt = 1.0 / (SAMPLE_RATE as f32);
        let alpha = dt / (rc + dt);
        let mut lp = 0.0_f32;
        let mut low_e = 0.0_f32;
        let mut total_e = 0.0_f32;
        for &s in samples {
            lp += alpha * (s - lp);
            low_e += lp * lp;
            total_e += s * s;
        }
        low_e / total_e.max(1e-9)
    }

    #[test]
    fn all_profiles_produce_finite_non_clipping_audio() {
        for profile in BuiltinProfile::ALL {
            let bank = DspSoundBank::new(profile, profile.default_params());
            for key in [
                PhysicalKey::KeyA,
                PhysicalKey::Space,
                PhysicalKey::Enter,
                PhysicalKey::Backspace,
                PhysicalKey::ShiftLeft,
            ] {
                for action in [KeyAction::Down, KeyAction::Up] {
                    let voice = bank
                        .resolve_voice(key, action, profile.default_params(), 0)
                        .expect("voice resolved");
                    assert_eq!(voice.sample_rate, SAMPLE_RATE);
                    assert!(!voice.samples.is_empty());
                    for &s in &voice.samples {
                        assert!(s.is_finite(), "non-finite sample in {profile:?}");
                        assert!(s.abs() <= 0.96, "clipping sample {s} in {profile:?}");
                    }
                    assert!(rms(&voice.samples) > 0.005, "silent voice in {profile:?}");
                }
            }
        }
    }

    #[test]
    fn spacebar_has_stronger_low_frequency_resonance_than_standard_key() {
        let params = BuiltinProfile::Thock.default_params();
        let std_key = synthesize_voice(
            BuiltinProfile::Thock,
            KeySizeClass::Standard,
            KeyAction::Down,
            params,
            0,
        );
        let space = synthesize_voice(
            BuiltinProfile::Thock,
            KeySizeClass::Space,
            KeyAction::Down,
            params,
            0,
        );
        assert!(
            low_band_ratio(&space) > low_band_ratio(&std_key),
            "expected spacebar to have stronger low-frequency cavity energy"
        );
    }

    #[test]
    fn acoustic_params_measurably_affect_synthesis() {
        let low_release = AcousticParams {
            click: 0.2,
            thock: 0.8,
            release: 0.05,
        };
        let high_release = AcousticParams {
            click: 0.2,
            thock: 0.8,
            release: 0.95,
        };
        let r_low = rms(&synthesize_voice(
            BuiltinProfile::Thock,
            KeySizeClass::Standard,
            KeyAction::Up,
            low_release,
            0,
        ));
        let r_high = rms(&synthesize_voice(
            BuiltinProfile::Thock,
            KeySizeClass::Standard,
            KeyAction::Up,
            high_release,
            0,
        ));
        assert!(r_high > r_low * 1.5);

        let low_click = AcousticParams {
            click: 0.05,
            thock: 0.5,
            release: 0.6,
        };
        let high_click = AcousticParams {
            click: 0.95,
            thock: 0.5,
            release: 0.6,
        };
        let c_low = synthesize_voice(
            BuiltinProfile::Clicky,
            KeySizeClass::Standard,
            KeyAction::Down,
            low_click,
            0,
        );
        let c_high = synthesize_voice(
            BuiltinProfile::Clicky,
            KeySizeClass::Standard,
            KeyAction::Down,
            high_click,
            0,
        );
        assert!(rms(&c_high[..400]) > rms(&c_low[..400]));
    }

    #[test]
    fn custom_keyboard_models_have_distinct_spectral_and_envelope_profiles() {
        let k99 = synthesize_voice(
            BuiltinProfile::MchoseK99,
            KeySizeClass::Standard,
            KeyAction::Down,
            BuiltinProfile::MchoseK99.default_params(),
            0,
        );
        let wallhack = synthesize_voice(
            BuiltinProfile::WallhackK001,
            KeySizeClass::Standard,
            KeyAction::Down,
            BuiltinProfile::WallhackK001.default_params(),
            0,
        );
        // MCHOSE K99 is deeper and longer-tailed than dry speed-clack Wallhack K-001.
        assert!(low_band_ratio(&k99) > low_band_ratio(&wallhack) * 1.4);
        assert!(k99.len() > wallhack.len());

        // Pairwise distinct across all 5 newly modeled profiles.
        let five = [
            BuiltinProfile::Rainy75Pro,
            BuiltinProfile::MchoseK99,
            BuiltinProfile::Creamy,
            BuiltinProfile::WallhackK001,
            BuiltinProfile::AulaF75Max,
        ];
        let voices: Vec<Vec<f32>> = five
            .iter()
            .map(|p| {
                synthesize_voice(
                    *p,
                    KeySizeClass::Standard,
                    KeyAction::Down,
                    p.default_params(),
                    0,
                )
            })
            .collect();
        for i in 0..voices.len() {
            for j in (i + 1)..voices.len() {
                assert_ne!(voices[i], voices[j], "profiles {i} and {j} must differ");
            }
        }
    }
}
