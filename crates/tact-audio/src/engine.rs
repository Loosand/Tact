//! Background low-latency audio engine with micro-jitter and 30-second idle stream suspension.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use kira::sound::static_sound::StaticSoundData;
use kira::{
    AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Panning, PlaybackRate, Tween,
};
use tact_core::{
    AcousticParams, BuiltinProfile, KeyAction, PhysicalKey, SoundSelection, SoundTrigger,
};

use crate::dsp::DspSoundBank;
use crate::mechvibes::MechvibesPack;

/// Idle duration before suspending the audio device stream to save battery.
pub const IDLE_SUSPEND_AFTER: Duration = Duration::from_secs(30);

const FADE_OUT_MS: u64 = 30;

/// Current audio stream lifecycle state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioStatus {
    /// Device stream paused / released due to inactivity.
    Suspended,
    /// Audio device stream is active and ready with sub-5ms playback latency.
    Active,
    /// System audio backend failed to initialize.
    Unavailable,
}

enum AudioCommand {
    Play(SoundTrigger),
    SetSource {
        selection: SoundSelection,
        params: AcousticParams,
    },
    PreviewCadence {
        selection: SoundSelection,
        params: AcousticParams,
        volume: f32,
        spatial_panning: bool,
    },
    SuspendNow,
    Shutdown,
}

/// Asynchronous handle to the background `kira` audio mixing thread.
pub struct AudioEngine {
    tx: Sender<AudioCommand>,
    worker: Option<JoinHandle<()>>,
    preview_seq: AtomicU64,
}

impl AudioEngine {
    /// Starts the audio worker thread in suspended state (wakes on first trigger).
    #[must_use]
    pub fn start(
        sounds_dir: Option<PathBuf>,
        initial_selection: SoundSelection,
        initial_params: AcousticParams,
    ) -> Self {
        let (tx, rx) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("tact-audio".to_string())
            .spawn(move || {
                run_audio_worker(rx, sounds_dir, initial_selection, initial_params);
            })
            .ok();

        Self {
            tx,
            worker,
            preview_seq: AtomicU64::new(0),
        }
    }

    /// Triggers playback of a key sound event on the audio thread.
    pub fn play(&self, trigger: SoundTrigger) {
        let _ = self.tx.send(AudioCommand::Play(trigger));
    }

    /// Switches the active sound profile or Mechvibes pack and acoustic parameters.
    pub fn set_source(&self, selection: SoundSelection, params: AcousticParams) {
        let _ = self.tx.send(AudioCommand::SetSource { selection, params });
    }

    /// Plays a natural multi-key cadence preview for the specified profile.
    pub fn play_cadence_preview(
        &self,
        selection: SoundSelection,
        params: AcousticParams,
        volume: f32,
        spatial_panning: bool,
    ) {
        let seq = self.preview_seq.fetch_add(1, Ordering::Relaxed) + 1;
        let _ = self.tx.send(AudioCommand::PreviewCadence {
            selection,
            params,
            volume,
            spatial_panning,
        });
        let _ = seq;
    }

    /// Immediately suspends the audio stream (for example when system sleeps).
    pub fn suspend_now(&self) {
        let _ = self.tx.send(AudioCommand::SuspendNow);
    }
}

impl Drop for AudioEngine {
    fn drop(&mut self) {
        let _ = self.tx.send(AudioCommand::Shutdown);
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

struct WorkerState {
    manager: Option<AudioManager<DefaultBackend>>,
    audio_unavailable: bool,
    last_activity: Option<Instant>,
    dsp_bank: DspSoundBank,
    custom_pack: Option<(String, MechvibesPack)>,
    active_selection: SoundSelection,
    active_params: AcousticParams,
    sounds_dir: Option<PathBuf>,
    rng: u64,
}

impl WorkerState {
    fn new(
        sounds_dir: Option<PathBuf>,
        initial_selection: SoundSelection,
        initial_params: AcousticParams,
    ) -> Self {
        let initial_profile = match &initial_selection {
            SoundSelection::Builtin(p) => *p,
            SoundSelection::CustomPack(_) => BuiltinProfile::Thock,
        };
        let mut state = Self {
            manager: None,
            audio_unavailable: false,
            last_activity: None,
            dsp_bank: DspSoundBank::new(initial_profile, initial_params),
            custom_pack: None,
            active_selection: initial_selection.clone(),
            active_params: initial_params.clamped(),
            sounds_dir,
            rng: 0x9E37_79B9_7F4A_7C15,
        };
        state.set_source(initial_selection, initial_params);
        state
    }

    fn ensure_manager(&mut self) -> bool {
        if self.manager.is_some() {
            return true;
        }
        if self.audio_unavailable {
            return false;
        }
        match AudioManager::<DefaultBackend>::new(AudioManagerSettings::default()) {
            Ok(manager) => {
                self.manager = Some(manager);
                self.last_activity = Some(Instant::now());
                true
            }
            Err(_) => {
                self.audio_unavailable = true;
                false
            }
        }
    }

    fn suspend_stream(&mut self) {
        if let Some(mut manager) = self.manager.take() {
            manager.main_track().set_volume(
                Decibels::SILENCE,
                Tween {
                    duration: Duration::from_millis(FADE_OUT_MS),
                    ..Default::default()
                },
            );
            thread::sleep(Duration::from_millis(FADE_OUT_MS));
            drop(manager);
        }
        self.last_activity = None;
    }

    fn next_u64(&mut self) -> u64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        self.rng
    }

    fn next_signed(&mut self) -> f32 {
        let bits = (self.next_u64() >> 40) as u32;
        let unit = (bits as f32) / ((1_u32 << 24) as f32);
        unit * 2.0 - 1.0
    }

    fn set_source(&mut self, selection: SoundSelection, params: AcousticParams) {
        self.active_selection = selection;
        self.active_params = params.clamped();
        match &self.active_selection {
            SoundSelection::Builtin(profile) => {
                self.dsp_bank.update(*profile, self.active_params);
            }
            SoundSelection::CustomPack(id) => {
                let needs_load = self
                    .custom_pack
                    .as_ref()
                    .is_none_or(|(cached_id, _)| cached_id != id);
                if needs_load {
                    self.custom_pack = self
                        .sounds_dir
                        .as_ref()
                        .map(|root| root.join(id))
                        .filter(|dir| dir.is_dir())
                        .and_then(|dir| MechvibesPack::load(&dir).ok())
                        .map(|pack| (id.clone(), pack));
                }
            }
        }
    }

    fn play_trigger(&mut self, trigger: SoundTrigger) {
        if !self.ensure_manager() {
            return;
        }

        let rng_idx = self.next_u64() as usize;
        let sample = self.resolve_sample(trigger.key, trigger.action, trigger.params, rng_idx);
        let Some(sample) = sample else {
            return;
        };

        // Natural human typing micro-jitter: ±2% pitch, ±8% amplitude (~±0.7 dB).
        let pitch_jitter = f64::from(self.next_signed() * 0.02);
        let amp_jitter = (1.0 + self.next_signed() * 0.08).clamp(0.85, 1.15);
        let effective_amp = (trigger.volume.clamp(0.01, 1.0) * amp_jitter).max(0.001);
        let mut db = 20.0 * effective_amp.log10();
        if trigger.is_repeat {
            db -= 5.0;
        }

        let configured = sample
            .volume(Decibels(db))
            .playback_rate(PlaybackRate(1.0 + pitch_jitter))
            .panning(Panning(trigger.pan.clamp(-1.0, 1.0)));

        if let Some(manager) = &mut self.manager {
            let _ = manager.play(configured);
            self.last_activity = Some(Instant::now());
        }
    }

    fn resolve_sample(
        &mut self,
        key: PhysicalKey,
        action: KeyAction,
        params: AcousticParams,
        rng_idx: usize,
    ) -> Option<StaticSoundData> {
        if let SoundSelection::CustomPack(id) = &self.active_selection {
            let needs_load = self
                .custom_pack
                .as_ref()
                .is_none_or(|(cached_id, _)| cached_id != id);
            if needs_load {
                self.custom_pack = self
                    .sounds_dir
                    .as_ref()
                    .map(|root| root.join(id))
                    .filter(|dir| dir.is_dir())
                    .and_then(|dir| MechvibesPack::load(&dir).ok())
                    .map(|pack| (id.clone(), pack));
            }
            if let Some((cached_id, pack)) = &self.custom_pack
                && cached_id == id
            {
                return pack.pick(key, action, rng_idx);
            }
        }

        let profile = match self.active_selection {
            SoundSelection::Builtin(p) => p,
            SoundSelection::CustomPack(_) => BuiltinProfile::Thock,
        };
        self.dsp_bank.update(profile, params);
        self.dsp_bank.pick_static(key, action, rng_idx)
    }

    fn run_cadence_preview(
        &mut self,
        rx: &mpsc::Receiver<AudioCommand>,
        selection: SoundSelection,
        params: AcousticParams,
        volume: f32,
        spatial_panning: bool,
    ) -> Option<AudioCommand> {
        self.set_source(selection, params);
        let strokes = [
            (PhysicalKey::KeyT, 42_u64, 88_u64),
            (PhysicalKey::KeyA, 38, 82),
            (PhysicalKey::KeyC, 40, 86),
            (PhysicalKey::KeyT, 39, 92),
            (PhysicalKey::Space, 46, 118),
            (PhysicalKey::Enter, 48, 0),
        ];

        for (key, hold_ms, gap_ms) in strokes {
            let pan = if spatial_panning { key.panning() } else { 0.0 };
            self.play_trigger(SoundTrigger {
                key,
                action: KeyAction::Down,
                is_repeat: false,
                pan,
                volume,
                params,
            });
            if let Ok(cmd) = rx.recv_timeout(Duration::from_millis(hold_ms)) {
                return Some(cmd);
            }
            self.play_trigger(SoundTrigger {
                key,
                action: KeyAction::Up,
                is_repeat: false,
                pan,
                volume,
                params,
            });
            if gap_ms > 0
                && let Ok(cmd) = rx.recv_timeout(Duration::from_millis(gap_ms))
            {
                return Some(cmd);
            }
        }
        None
    }
}

fn run_audio_worker(
    rx: mpsc::Receiver<AudioCommand>,
    sounds_dir: Option<PathBuf>,
    initial_selection: SoundSelection,
    initial_params: AcousticParams,
) {
    let mut state = WorkerState::new(sounds_dir, initial_selection, initial_params);
    let mut pending_cmd: Option<AudioCommand> = None;

    loop {
        let cmd = if let Some(cmd) = pending_cmd.take() {
            Ok(cmd)
        } else if let Some(last) = state.last_activity {
            let elapsed = last.elapsed();
            if elapsed >= IDLE_SUSPEND_AFTER {
                state.suspend_stream();
                continue;
            }
            rx.recv_timeout(IDLE_SUSPEND_AFTER - elapsed)
        } else {
            rx.recv().map_err(|_| RecvTimeoutError::Disconnected)
        };

        match cmd {
            Ok(AudioCommand::Play(trigger)) => state.play_trigger(trigger),
            Ok(AudioCommand::SetSource { selection, params }) => {
                state.set_source(selection, params);
            }
            Ok(AudioCommand::PreviewCadence {
                selection,
                params,
                volume,
                spatial_panning,
            }) => {
                pending_cmd =
                    state.run_cadence_preview(&rx, selection, params, volume, spatial_panning);
            }
            Ok(AudioCommand::SuspendNow) => state.suspend_stream(),
            Ok(AudioCommand::Shutdown) | Err(RecvTimeoutError::Disconnected) => {
                state.suspend_stream();
                break;
            }
            Err(RecvTimeoutError::Timeout) => {
                state.suspend_stream();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worker_state_handles_source_switch_and_suspend() {
        let mut state = WorkerState::new(
            None,
            SoundSelection::Builtin(BuiltinProfile::Thock),
            BuiltinProfile::Thock.default_params(),
        );
        state.set_source(
            SoundSelection::Builtin(BuiltinProfile::Clicky),
            BuiltinProfile::Clicky.default_params(),
        );
        let sample = state.resolve_sample(
            PhysicalKey::KeyK,
            KeyAction::Down,
            BuiltinProfile::Clicky.default_params(),
            1,
        );
        assert!(sample.is_some());
        state.suspend_stream();
        assert!(state.manager.is_none());
    }
}
