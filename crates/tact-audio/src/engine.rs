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
use tact_core::{DEFAULT_BUNDLED_PACK_ID, KeyAction, PhysicalKey, SoundSelection, SoundTrigger};

use crate::mechvibes::MechvibesPack;

/// Idle duration before suspending the audio device stream to save battery.
pub const IDLE_SUSPEND_AFTER: Duration = Duration::from_secs(30);

const FADE_OUT_MS: u64 = 30;
const INIT_RETRY_COOLDOWN: Duration = Duration::from_secs(2);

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
    },
    PreviewCadence {
        selection: SoundSelection,
        volume: f32,
        spatial_panning: bool,
    },
    ResetDevice,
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
        bundled_dir: Option<PathBuf>,
        sounds_dir: Option<PathBuf>,
        initial_selection: SoundSelection,
    ) -> Self {
        let (tx, rx) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("tact-audio".to_string())
            .spawn(move || {
                run_audio_worker(rx, bundled_dir, sounds_dir, initial_selection);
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

    /// Switches the active bundled pack or locally imported Mechvibes pack.
    pub fn set_source(&self, selection: SoundSelection) {
        let _ = self.tx.send(AudioCommand::SetSource { selection });
    }

    /// Plays a natural multi-key cadence preview for the specified sound selection.
    pub fn play_cadence_preview(
        &self,
        selection: SoundSelection,
        volume: f32,
        spatial_panning: bool,
    ) {
        let seq = self.preview_seq.fetch_add(1, Ordering::Relaxed) + 1;
        let _ = self.tx.send(AudioCommand::PreviewCadence {
            selection,
            volume,
            spatial_panning,
        });
        let _ = seq;
    }

    /// Immediately suspends the audio stream (for example when system sleeps).
    pub fn suspend_now(&self) {
        let _ = self.tx.send(AudioCommand::SuspendNow);
    }

    /// Drops the current output stream so the next sound binds to the new default audio device.
    pub fn reset_output_device(&self) {
        let _ = self.tx.send(AudioCommand::ResetDevice);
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
    last_init_error: Option<Instant>,
    last_activity: Option<Instant>,
    loaded_pack: Option<(SoundSelection, MechvibesPack)>,
    active_selection: SoundSelection,
    bundled_dir: Option<PathBuf>,
    sounds_dir: Option<PathBuf>,
    rng: u64,
}

impl WorkerState {
    fn new(
        bundled_dir: Option<PathBuf>,
        sounds_dir: Option<PathBuf>,
        initial_selection: SoundSelection,
    ) -> Self {
        let mut state = Self {
            manager: None,
            last_init_error: None,
            last_activity: None,
            loaded_pack: None,
            active_selection: initial_selection.clone(),
            bundled_dir,
            sounds_dir,
            rng: 0x9E37_79B9_7F4A_7C15,
        };
        state.set_source(initial_selection);
        state
    }

    fn ensure_manager(&mut self) -> bool {
        if self.manager.is_some() {
            return true;
        }
        if let Some(err_at) = self.last_init_error
            && err_at.elapsed() < INIT_RETRY_COOLDOWN
        {
            return false;
        }
        match AudioManager::<DefaultBackend>::new(AudioManagerSettings::default()) {
            Ok(manager) => {
                self.manager = Some(manager);
                self.last_init_error = None;
                self.last_activity = Some(Instant::now());
                true
            }
            Err(_) => {
                self.last_init_error = Some(Instant::now());
                false
            }
        }
    }

    fn reset_device(&mut self) {
        self.manager = None;
        self.last_activity = None;
        self.last_init_error = None;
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

    fn resolve_pack_dir(&self, selection: &SoundSelection) -> Option<PathBuf> {
        match selection {
            SoundSelection::Bundled(id) => self.bundled_dir.as_ref().map(|root| root.join(id)),
            SoundSelection::CustomPack(id) => self.sounds_dir.as_ref().map(|root| root.join(id)),
        }
    }

    fn ensure_loaded_pack(&mut self) {
        let needs_load = self
            .loaded_pack
            .as_ref()
            .is_none_or(|(cached, _)| cached != &self.active_selection);
        if !needs_load {
            return;
        }

        let loaded = self
            .resolve_pack_dir(&self.active_selection)
            .filter(|dir| dir.is_dir())
            .and_then(|dir| MechvibesPack::load(&dir).ok())
            .map(|pack| (self.active_selection.clone(), pack));

        if loaded.is_some() {
            self.loaded_pack = loaded;
            return;
        }

        // Fall back to the default bundled pack if the requested pack is missing on disk.
        let fallback_sel = SoundSelection::Bundled(DEFAULT_BUNDLED_PACK_ID.to_string());
        if self.active_selection != fallback_sel {
            self.loaded_pack = self
                .resolve_pack_dir(&fallback_sel)
                .filter(|dir| dir.is_dir())
                .and_then(|dir| MechvibesPack::load(&dir).ok())
                .map(|pack| (fallback_sel, pack));
        } else {
            self.loaded_pack = None;
        }
    }

    fn set_source(&mut self, selection: SoundSelection) {
        self.active_selection = selection;
        self.ensure_loaded_pack();
    }

    fn play_trigger(&mut self, trigger: SoundTrigger) {
        if !self.ensure_manager() {
            return;
        }

        let rng_idx = self.next_u64() as usize;
        let sample = self.resolve_sample(trigger.key, trigger.action, rng_idx);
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

        let play_ok = self
            .manager
            .as_mut()
            .is_some_and(|manager| manager.play(configured).is_ok());
        if play_ok {
            self.last_activity = Some(Instant::now());
        } else {
            self.reset_device();
        }
    }

    fn resolve_sample(
        &mut self,
        key: PhysicalKey,
        action: KeyAction,
        rng_idx: usize,
    ) -> Option<StaticSoundData> {
        self.ensure_loaded_pack();
        self.loaded_pack
            .as_ref()
            .and_then(|(_, pack)| pack.pick(key, action, rng_idx))
    }

    fn run_cadence_preview(
        &mut self,
        rx: &mpsc::Receiver<AudioCommand>,
        selection: SoundSelection,
        volume: f32,
        spatial_panning: bool,
    ) -> Option<AudioCommand> {
        self.set_source(selection);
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
    bundled_dir: Option<PathBuf>,
    sounds_dir: Option<PathBuf>,
    initial_selection: SoundSelection,
) {
    let mut state = WorkerState::new(bundled_dir, sounds_dir, initial_selection);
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
            Ok(AudioCommand::SetSource { selection }) => state.set_source(selection),
            Ok(AudioCommand::PreviewCadence {
                selection,
                volume,
                spatial_panning,
            }) => {
                pending_cmd = state.run_cadence_preview(&rx, selection, volume, spatial_panning);
            }
            Ok(AudioCommand::ResetDevice) => state.reset_device(),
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
    use crate::mechvibes::resolve_bundled_packs_dir;

    #[test]
    fn worker_state_handles_bundled_switch_and_suspend() {
        let bundled = resolve_bundled_packs_dir().expect("bundled packs dir exists");
        let mut state = WorkerState::new(
            Some(bundled),
            None,
            SoundSelection::Bundled(DEFAULT_BUNDLED_PACK_ID.to_string()),
        );
        state.set_source(SoundSelection::Bundled("cherrymx-blue-pbt".to_string()));
        let sample = state.resolve_sample(PhysicalKey::KeyK, KeyAction::Down, 1);
        assert!(sample.is_some());
        state.suspend_stream();
        assert!(state.manager.is_none());

        state.last_init_error = Some(Instant::now());
        state.reset_device();
        assert!(state.manager.is_none());
        assert!(state.last_init_error.is_none());
    }
}
