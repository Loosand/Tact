//! Core domain traits, sound selection, and UI/tray types for Tact.

use serde::{Deserialize, Serialize};

use crate::key::{KeyAction, KeyEvent, PhysicalKey};

/// Identifier of the default open-licensed bundled sound pack.
pub const DEFAULT_BUNDLED_PACK_ID: &str = "eg-oreo";

/// Active sound source selected by the user.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "kebab-case")]
pub enum SoundSelection {
    /// Open-licensed bundled real recording pack (CC BY 4.0).
    #[serde(alias = "builtin")]
    Bundled(String),
    /// Locally imported Mechvibes pack identifier (directory name under `sounds/`).
    CustomPack(String),
}

impl Default for SoundSelection {
    fn default() -> Self {
        Self::Bundled(DEFAULT_BUNDLED_PACK_ID.to_string())
    }
}

/// Fully resolved trigger passed from [`crate::EventDispatcher`] to the audio engine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SoundTrigger {
    /// Physical key that triggered the sound.
    pub key: PhysicalKey,
    /// Press or release.
    pub action: KeyAction,
    /// Whether this event is an OS auto-repeat.
    pub is_repeat: bool,
    /// Stereo pan in `-1.0..=1.0` (`0.0` centered).
    pub pan: f32,
    /// Master volume in `0.0..=1.0`.
    pub volume: f32,
}

/// Abstract audio sample/buffer returned by a [`SoundSource`].
#[derive(Debug, Clone)]
pub struct SynthesizedVoice {
    /// Sample rate in Hz (for example `44_100`).
    pub sample_rate: u32,
    /// Mono samples normalized in `[-1.0, 1.0]`.
    pub samples: Vec<f32>,
}

/// Abstraction for sound providers (bundled CC BY 4.0 recordings or imported Mechvibes packs).
pub trait SoundSource: Send + Sync {
    /// Human-readable source name.
    fn name(&self) -> &str;

    /// Selects a mono voice buffer for the given key event.
    fn resolve_voice(
        &self,
        key: PhysicalKey,
        action: KeyAction,
        variant_index: usize,
    ) -> Option<SynthesizedVoice>;
}

/// Operating-system input monitoring / accessibility permission status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PermissionState {
    /// Global key events can be observed.
    Granted,
    /// User has not yet granted accessibility / input monitoring permission.
    Denied,
    /// Listener unsupported or unavailable on the current platform/session.
    Unavailable,
}

/// Events produced by a platform [`KeyListener`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListenerEvent {
    /// A physical key press/release event.
    Key(KeyEvent),
    /// Focus switch, lock screen, wake from sleep, or secure input triggered state reset.
    ResetPressed,
    /// Permission state changed (for example, user granted access in System Settings).
    PermissionChanged(PermissionState),
}

/// Cross-platform abstraction for global physical key listening.
pub trait KeyListener: Send {
    /// Returns the current OS permission status.
    fn permission_state(&self) -> PermissionState;

    /// Triggers an immediate permission re-check and attaches the tap if newly granted.
    fn recheck_permission(&mut self);
}

/// Logical-pixel anchor rectangle of the menu bar / tray icon on screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrayAnchor {
    /// Left edge in top-left global screen coordinates (logical pixels).
    pub x: f32,
    /// Top edge in top-left global screen coordinates (logical pixels).
    pub y: f32,
    /// Width in logical pixels.
    pub width: f32,
    /// Height in logical pixels.
    pub height: f32,
}

/// Localized labels shown in the platform tray right-click menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayMenuLabels {
    /// Label for opening the independent control panel window.
    pub open_panel: String,
    /// Label for toggling mute on/off.
    pub toggle_mute: String,
    /// Label for quitting Tact.
    pub quit: String,
}

impl Default for TrayMenuLabels {
    fn default() -> Self {
        Self {
            open_panel: "Open Control Panel".to_string(),
            toggle_mute: "Toggle Mute".to_string(),
            quit: "Quit Tact".to_string(),
        }
    }
}

/// Events emitted by the platform [`TrayHost`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TrayEvent {
    /// Left-click on tray icon requesting popover toggle anchored to `TrayAnchor`.
    TogglePopover(TrayAnchor),
    /// Menu / pop-out action requesting the independent control panel window.
    OpenPanel,
    /// Menu action toggling master sound enablement.
    ToggleEnabled,
    /// Menu action requesting clean application shutdown.
    Quit,
}

/// Cross-platform abstraction for the system menu bar / tray icon host.
pub trait TrayHost {
    /// Updates the tray icon visual state to reflect whether Tact is active.
    fn set_active(&mut self, active: bool);

    /// Updates localized tray menu item labels.
    fn set_menu_labels(&mut self, _labels: TrayMenuLabels) {}
}
