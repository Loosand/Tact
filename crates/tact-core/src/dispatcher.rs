//! Key event state machine: press deduplication, repeat throttling, and panning calculation.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use crate::key::{KeyAction, KeyEvent, PhysicalKey};
use crate::traits::{AcousticParams, SoundTrigger};

/// Minimum interval between consecutive auto-repeat triggers.
const REPEAT_INTERVAL: Duration = Duration::from_millis(45);

/// Stateful dispatcher converting raw [`KeyEvent`]s into filtered [`SoundTrigger`]s.
///
/// Tracks pressed keys to prevent duplicate press triggers and clears state on
/// window switch, sleep/wake, screen lock, or secure input transitions.
#[derive(Debug, Clone)]
pub struct EventDispatcher {
    pressed: HashSet<PhysicalKey>,
    last_repeat_at: Option<Instant>,
    enabled: bool,
    spatial_panning: bool,
    volume: f32,
    params: AcousticParams,
}

impl Default for EventDispatcher {
    fn default() -> Self {
        Self::new(true, true, 0.75, AcousticParams::default())
    }
}

impl EventDispatcher {
    /// Creates a new dispatcher with initial runtime settings.
    #[must_use]
    pub fn new(enabled: bool, spatial_panning: bool, volume: f32, params: AcousticParams) -> Self {
        Self {
            pressed: HashSet::with_capacity(16),
            last_repeat_at: None,
            enabled,
            spatial_panning,
            volume: volume.clamp(0.0, 1.0),
            params: params.clamped(),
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

    /// Updates active acoustic parameters.
    pub fn set_params(&mut self, params: AcousticParams) {
        self.params = params.clamped();
    }

    /// Clears all tracked pressed keys (call on app switch, lock, wake, or secure input).
    pub fn reset_pressed(&mut self) {
        self.pressed.clear();
        self.last_repeat_at = None;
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

        match event.action {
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
            }
            KeyAction::Up => {
                if !self.pressed.remove(&event.key) {
                    return None;
                }
            }
        }

        let pan = if self.spatial_panning {
            event.key.panning()
        } else {
            0.0
        };

        Some(SoundTrigger {
            key: event.key,
            action: event.action,
            is_repeat: event.is_repeat,
            pan,
            volume: self.volume,
            params: self.params,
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
    fn panning_toggle_zeroes_pan_when_disabled() {
        let mut dispatcher = EventDispatcher::default();
        let t0 = Instant::now();
        let ev = KeyEvent {
            key: PhysicalKey::KeyQ,
            action: KeyAction::Down,
            is_repeat: false,
        };
        let trig = dispatcher.handle_event(ev, t0).unwrap();
        assert!(trig.pan < 0.0);

        dispatcher.reset_pressed();
        dispatcher.set_spatial_panning(false);
        let trig = dispatcher.handle_event(ev, t0).unwrap();
        assert_eq!(trig.pan, 0.0);
    }
}
