//! Key event state machine: press deduplication, repeat throttling, and acoustic feel shaping.

use std::collections::HashSet;
use std::time::Duration;

use crate::Instant;

use crate::key::{KeyAction, KeyEvent, PhysicalKey};
use crate::traits::SoundTrigger;

/// Minimum interval between consecutive auto-repeat triggers.
const REPEAT_INTERVAL: Duration = Duration::from_millis(45);
/// Rapid typing burst window within which consecutive presses are gently softened.
const FAST_BURST_WINDOW: Duration = Duration::from_millis(65);

/// Stateful dispatcher converting raw [`KeyEvent`]s into filtered [`SoundTrigger`]s.
///
/// Tracks pressed keys to prevent duplicate press triggers and clears state on
/// window switch, sleep/wake, screen lock, or secure input transitions.
#[derive(Debug, Clone)]
pub struct EventDispatcher {
    pressed: HashSet<PhysicalKey>,
    last_repeat_at: Option<Instant>,
    last_down_at: Option<Instant>,
    enabled: bool,
    spatial_panning: bool,
    volume: f32,
    release_volume: f32,
    pan_width: f32,
    dynamic_softening: bool,
}

impl Default for EventDispatcher {
    fn default() -> Self {
        Self::new(true, true, 0.75)
    }
}

impl EventDispatcher {
    /// Creates a new dispatcher with initial runtime settings.
    #[must_use]
    pub fn new(enabled: bool, spatial_panning: bool, volume: f32) -> Self {
        Self {
            pressed: HashSet::with_capacity(16),
            last_repeat_at: None,
            last_down_at: None,
            enabled,
            spatial_panning,
            volume: volume.clamp(0.0, 1.0),
            release_volume: 0.75,
            pan_width: 0.85,
            dynamic_softening: true,
        }
    }

    /// Updates whether typing sounds are enabled.
    ///
    /// Disabling clears currently tracked pressed keys to avoid stale release triggers.
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.reset_pressed();
        }
    }

    /// Returns whether typing sounds are enabled.
    #[must_use]
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    /// Updates spatial panning enablement.
    pub fn set_spatial_panning(&mut self, spatial_panning: bool) {
        self.spatial_panning = spatial_panning;
    }

    /// Updates master volume (`0.0..=1.0`).
    pub fn set_volume(&mut self, volume: f32) {
        if volume.is_finite() {
            self.volume = volume.clamp(0.0, 1.0);
        }
    }

    /// Updates key-up release sound multiplier (`0.0..=1.0`, `0.0` silences release sounds).
    pub fn set_release_volume(&mut self, release_volume: f32) {
        if release_volume.is_finite() {
            self.release_volume = release_volume.clamp(0.0, 1.0);
        }
    }

    /// Updates horizontal stereo width multiplier (`0.0..=1.0`).
    pub fn set_pan_width(&mut self, pan_width: f32) {
        if pan_width.is_finite() {
            self.pan_width = pan_width.clamp(0.0, 1.0);
        }
    }

    /// Updates whether rapid consecutive key presses are gently softened.
    pub fn set_dynamic_softening(&mut self, enabled: bool) {
        self.dynamic_softening = enabled;
    }

    /// Clears all tracked pressed keys (call on app switch, lock, wake, or secure input).
    pub fn reset_pressed(&mut self) {
        self.pressed.clear();
        self.last_repeat_at = None;
        self.last_down_at = None;
    }

    /// Returns the number of keys currently considered pressed.
    #[must_use]
    pub fn pressed_count(&self) -> usize {
        self.pressed.len()
    }

    /// Processes a physical key event and returns a [`SoundTrigger`] if audio should play.
    pub fn handle_event(&mut self, event: KeyEvent, now: Instant) -> Option<SoundTrigger> {
        if !self.enabled || self.volume <= 0.001 {
            return None;
        }

        let action_gain = match event.action {
            KeyAction::Down => {
                if event.is_repeat {
                    if self
                        .last_repeat_at
                        .is_some_and(|prev| now.duration_since(prev) < REPEAT_INTERVAL)
                    {
                        return None;
                    }
                    self.last_repeat_at = Some(now);
                    self.pressed.insert(event.key);
                } else if !self.pressed.insert(event.key) {
                    // Key was already down (duplicate non-repeat Down); suppress duplicate.
                    return None;
                }

                let burst_gain = if self.dynamic_softening
                    && let Some(prev) = self.last_down_at
                {
                    let elapsed = now.saturating_duration_since(prev);
                    if elapsed < FAST_BURST_WINDOW {
                        let frac = elapsed.as_secs_f32() / FAST_BURST_WINDOW.as_secs_f32();
                        0.80 + 0.20 * frac
                    } else {
                        1.0
                    }
                } else {
                    1.0
                };
                self.last_down_at = Some(now);
                burst_gain
            }
            KeyAction::Up => {
                if !self.pressed.remove(&event.key) {
                    return None;
                }
                if self.release_volume <= 0.01 {
                    return None;
                }
                self.release_volume
            }
        };

        let pan = if self.spatial_panning {
            event.key.panning() * self.pan_width
        } else {
            0.0
        };

        Some(SoundTrigger {
            key: event.key,
            action: event.action,
            is_repeat: event.is_repeat,
            pan,
            volume: (self.volume * action_gain).clamp(0.0, 1.0),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deduplicates_non_repeat_down_and_tracks_release() {
        let mut dispatcher = EventDispatcher::default();
        let t0 = Instant::now();

        let down = KeyEvent {
            key: PhysicalKey::KeyA,
            action: KeyAction::Down,
            is_repeat: false,
        };
        assert!(dispatcher.handle_event(down, t0).is_some());
        assert_eq!(dispatcher.pressed_count(), 1);

        // Duplicate non-repeat Down while held should be suppressed.
        assert!(dispatcher.handle_event(down, t0).is_none());

        let up = KeyEvent {
            key: PhysicalKey::KeyA,
            action: KeyAction::Up,
            is_repeat: false,
        };
        assert!(dispatcher.handle_event(up, t0).is_some());
        assert_eq!(dispatcher.pressed_count(), 0);

        // Extra Up without matching Down should be suppressed.
        assert!(dispatcher.handle_event(up, t0).is_none());
    }

    #[test]
    fn throttles_repeat_events_and_respects_reset() {
        let mut dispatcher = EventDispatcher::default();
        let t0 = Instant::now();

        let first = KeyEvent {
            key: PhysicalKey::KeyJ,
            action: KeyAction::Down,
            is_repeat: false,
        };
        assert!(dispatcher.handle_event(first, t0).is_some());

        let repeat = KeyEvent {
            key: PhysicalKey::KeyJ,
            action: KeyAction::Down,
            is_repeat: true,
        };
        assert!(
            dispatcher
                .handle_event(repeat, t0 + Duration::from_millis(10))
                .is_some()
        );
        assert!(
            dispatcher
                .handle_event(repeat, t0 + Duration::from_millis(30))
                .is_none()
        );
        assert!(
            dispatcher
                .handle_event(repeat, t0 + Duration::from_millis(60))
                .is_some()
        );

        dispatcher.reset_pressed();
        assert_eq!(dispatcher.pressed_count(), 0);
        // After reset, a fresh Down triggers normally without hanging.
        assert!(
            dispatcher
                .handle_event(first, t0 + Duration::from_millis(80))
                .is_some()
        );
    }

    #[test]
    fn panning_toggle_and_width_scale_pan() {
        let mut dispatcher = EventDispatcher::default();
        dispatcher.set_pan_width(0.5);
        let t0 = Instant::now();
        let ev = KeyEvent {
            key: PhysicalKey::KeyQ,
            action: KeyAction::Down,
            is_repeat: false,
        };
        let trig = dispatcher.handle_event(ev, t0).unwrap();
        assert!((trig.pan - PhysicalKey::KeyQ.panning() * 0.5).abs() < 1e-4);

        dispatcher.reset_pressed();
        dispatcher.set_spatial_panning(false);
        let trig = dispatcher.handle_event(ev, t0).unwrap();
        assert_eq!(trig.pan, 0.0);
    }

    #[test]
    fn zero_release_volume_suppresses_keyup_and_rapid_bursts_soften() {
        let mut dispatcher = EventDispatcher::default();
        dispatcher.set_release_volume(0.0);
        let t0 = Instant::now();

        let down_a = KeyEvent {
            key: PhysicalKey::KeyA,
            action: KeyAction::Down,
            is_repeat: false,
        };
        let trig_a = dispatcher.handle_event(down_a, t0).unwrap();
        assert!((trig_a.volume - 0.75).abs() < 1e-4);

        let up_a = KeyEvent {
            key: PhysicalKey::KeyA,
            action: KeyAction::Up,
            is_repeat: false,
        };
        assert!(
            dispatcher
                .handle_event(up_a, t0 + Duration::from_millis(10))
                .is_none()
        );
        assert_eq!(dispatcher.pressed_count(), 0);

        let down_s = KeyEvent {
            key: PhysicalKey::KeyS,
            action: KeyAction::Down,
            is_repeat: false,
        };
        let trig_s = dispatcher
            .handle_event(down_s, t0 + Duration::from_millis(15))
            .unwrap();
        assert!(trig_s.volume < trig_a.volume);
    }
}
