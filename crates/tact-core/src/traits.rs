//! Core traits and acoustic / UI selection types for Tact.

use serde::{Deserialize, Serialize};

use crate::key::{KeyAction, KeyEvent, PhysicalKey};

/// Real-time tunable acoustic parameters normalized to `0.0..=1.0`.
///
/// Reserved in M1 so each built-in profile uses tuned defaults today and M2
/// can bind live sliders directly without breaking config or engine APIs.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AcousticParams {
    /// High-frequency transient click sharpness (`0.0..=1.0`).
    pub click: f32,
    /// Low-mid body resonance / thock depth (`0.0..=1.0`).
    pub thock: f32,
    /// Relative energy of key-up release sound (`0.0..=1.0`).
    pub release: f32,
}

impl Default for AcousticParams {
    fn default() -> Self {
        BuiltinProfile::Thock.default_params()
    }
}

impl AcousticParams {
    /// Clamps all fields to `[0.0, 1.0]` and replaces non-finite values with defaults.
    #[must_use]
    pub fn clamped(self) -> Self {
        let clamp01 = |v: f32, fallback: f32| {
            if v.is_finite() {
                v.clamp(0.0, 1.0)
            } else {
                fallback
            }
        };
        Self {
            click: clamp01(self.click, 0.35),
            thock: clamp01(self.thock, 0.70),
            release: clamp01(self.release, 0.65),
        }
    }
}

/// Built-in zero-asset DSP physical synthesis sound profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BuiltinProfile {
    /// Deep, muted PBT / mahjong-tile thock profile.
    #[default]
    Thock,
    /// Crisp click-jacket tactile profile.
    Clicky,
    /// Vintage mechanical typewriter hammer and platen profile.
    Typewriter,
}

impl BuiltinProfile {
    /// All built-in profiles in display order.
    pub const ALL: [Self; 3] = [Self::Thock, Self::Clicky, Self::Typewriter];

    /// Stable identifier used in config and CLI flags.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Thock => "thock",
            Self::Clicky => "clicky",
            Self::Typewriter => "typewriter",
        }
    }

    /// Parses a profile identifier (case-insensitive).
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        match id.trim().to_ascii_lowercase().as_str() {
            "thock" => Some(Self::Thock),
            "clicky" => Some(Self::Clicky),
            "typewriter" => Some(Self::Typewriter),
            _ => None,
        }
    }

    /// Human-readable profile name shown in the UI.
    #[must_use]
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Thock => "Thock",
            Self::Clicky => "Clicky",
            Self::Typewriter => "Typewriter",
        }
    }

    /// Short subtitle describing the acoustic character.
    #[must_use]
    pub const fn subtitle(self) -> &'static str {
        match self {
            Self::Thock => "Deep muted PBT",
            Self::Clicky => "Crisp click jacket",
            Self::Typewriter => "Vintage hammer & bell",
        }
    }

    /// Default acoustic parameters tuned for this profile.
    #[must_use]
    pub const fn default_params(self) -> AcousticParams {
        match self {
            Self::Thock => AcousticParams {
                click: 0.22,
                thock: 0.85,
                release: 0.65,
            },
            Self::Clicky => AcousticParams {
                click: 0.88,
                thock: 0.35,
                release: 0.72,
            },
            Self::Typewriter => AcousticParams {
                click: 0.74,
                thock: 0.55,
                release: 0.58,
            },
        }
    }
}

/// Active sound source selected by the user.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "kebab-case")]
pub enum SoundSelection {
    /// Built-in procedural DSP synthesis profile.
    Builtin(BuiltinProfile),
    /// Locally imported Mechvibes pack identifier (directory name under `sounds/`).
    CustomPack(String),
}

impl Default for SoundSelection {
    fn default() -> Self {
        Self::Builtin(BuiltinProfile::Thock)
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
    /// Current acoustic tuning parameters.
    pub params: AcousticParams,
}

/// Abstract audio sample/buffer returned by a [`SoundSource`].
#[derive(Debug, Clone)]
pub struct SynthesizedVoice {
    /// Sample rate in Hz (for example `44_100`).
    pub sample_rate: u32,
    /// Mono samples normalized in `[-1.0, 1.0]`.
    pub samples: Vec<f32>,
}

/// Abstraction for sound providers (built-in DSP synthesizer or Mechvibes pack).
pub trait SoundSource: Send + Sync {
    /// Human-readable source name.
    fn name(&self) -> &str;

    /// Selects or synthesizes a mono voice buffer for the given key event.
    fn resolve_voice(
        &self,
        key: PhysicalKey,
        action: KeyAction,
        params: AcousticParams,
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
}
