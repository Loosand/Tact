//! Local TOML configuration persistence (zero network activity).

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::traits::{AcousticParams, BuiltinProfile, SoundSelection};

/// Per-profile saved acoustic tuning parameters (`click`, `thock`, `release`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfileParams {
    /// Tuned parameters for [`BuiltinProfile::Thock`].
    pub thock: AcousticParams,
    /// Tuned parameters for [`BuiltinProfile::Clicky`].
    pub clicky: AcousticParams,
    /// Tuned parameters for [`BuiltinProfile::Typewriter`].
    pub typewriter: AcousticParams,
}

impl Default for ProfileParams {
    fn default() -> Self {
        Self {
            thock: BuiltinProfile::Thock.default_params(),
            clicky: BuiltinProfile::Clicky.default_params(),
            typewriter: BuiltinProfile::Typewriter.default_params(),
        }
    }
}

impl ProfileParams {
    /// Clamps all profile parameter sets to `[0.0, 1.0]`.
    #[must_use]
    pub fn clamped(self) -> Self {
        Self {
            thock: self.thock.clamped(),
            clicky: self.clicky.clamped(),
            typewriter: self.typewriter.clamped(),
        }
    }

    /// Returns the tuned parameters for `profile`.
    #[must_use]
    pub const fn get(&self, profile: BuiltinProfile) -> AcousticParams {
        match profile {
            BuiltinProfile::Thock => self.thock,
            BuiltinProfile::Clicky => self.clicky,
            BuiltinProfile::Typewriter => self.typewriter,
        }
    }

    /// Stores tuned parameters for `profile`.
    pub fn set(&mut self, profile: BuiltinProfile, params: AcousticParams) {
        let clamped = params.clamped();
        match profile {
            BuiltinProfile::Thock => self.thock = clamped,
            BuiltinProfile::Clicky => self.clicky = clamped,
            BuiltinProfile::Typewriter => self.typewriter = clamped,
        }
    }
}

/// Persistent user configuration stored locally as `config.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    /// Master typing sound enablement toggle.
    pub enabled: bool,
    /// Master volume normalized to `0.0..=1.0`.
    pub volume: f32,
    /// Whether physical key horizontal panning is applied.
    pub spatial_panning: bool,
    /// Currently selected built-in DSP profile or imported Mechvibes pack.
    pub active_sound: SoundSelection,
    /// Active acoustic parameters (kept synced with the active built-in profile).
    pub acoustic_params: AcousticParams,
    /// Saved acoustic tuning parameters per built-in profile.
    pub profile_params: ProfileParams,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            volume: 0.75,
            spatial_panning: true,
            active_sound: SoundSelection::Builtin(BuiltinProfile::Thock),
            acoustic_params: BuiltinProfile::Thock.default_params(),
            profile_params: ProfileParams::default(),
        }
    }
}

impl AppConfig {
    /// Clamps numeric fields to safe ranges.
    #[must_use]
    pub fn sanitized(mut self) -> Self {
        if !self.volume.is_finite() {
            self.volume = 0.75;
        }
        self.volume = self.volume.clamp(0.0, 1.0);
        self.acoustic_params = self.acoustic_params.clamped();
        self.profile_params = self.profile_params.clamped();
        if let SoundSelection::Builtin(profile) = self.active_sound {
            self.acoustic_params = self.profile_params.get(profile);
        }
        self
    }

    /// Returns the saved acoustic parameters for `profile`.
    #[must_use]
    pub const fn params_for(&self, profile: BuiltinProfile) -> AcousticParams {
        self.profile_params.get(profile)
    }

    /// Updates saved acoustic parameters for `profile` and syncs `acoustic_params` if active.
    pub fn set_params_for(&mut self, profile: BuiltinProfile, params: AcousticParams) {
        let clamped = params.clamped();
        self.profile_params.set(profile, clamped);
        if self.active_sound == SoundSelection::Builtin(profile) {
            self.acoustic_params = clamped;
        }
    }

    /// Resets `profile` parameters back to its factory defaults.
    pub fn reset_params_for(&mut self, profile: BuiltinProfile) {
        self.set_params_for(profile, profile.default_params());
    }
}

/// Errors encountered while reading or writing [`AppConfig`].
#[derive(Debug)]
pub enum ConfigError {
    /// Failed to resolve the OS application configuration directory.
    NoConfigDir,
    /// Filesystem I/O failure.
    Io(io::Error),
    /// TOML serialization or deserialization failure.
    Toml(String),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoConfigDir => f.write_str("could not locate application config directory"),
            Self::Io(err) => write!(f, "config I/O error: {err}"),
            Self::Toml(err) => write!(f, "config parse/serialize error: {err}"),
        }
    }
}

impl std::error::Error for ConfigError {}

impl From<io::Error> for ConfigError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}

/// Manages reading and writing `config.toml` and locating `sounds/` in the app config directory.
#[derive(Debug, Clone)]
pub struct ConfigStore {
    root_dir: PathBuf,
}

impl ConfigStore {
    /// Creates a store using the standard OS application support / config directory.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError::NoConfigDir`] if no user home / config directory is available.
    pub fn default_location() -> Result<Self, ConfigError> {
        let root_dir = resolve_default_config_dir().ok_or(ConfigError::NoConfigDir)?;
        Ok(Self { root_dir })
    }

    /// Creates a store rooted at an explicit directory (useful for tests).
    #[must_use]
    pub fn in_dir(root_dir: PathBuf) -> Self {
        Self { root_dir }
    }

    /// Root configuration directory (for example `~/Library/Application Support/Tact`).
    #[must_use]
    pub fn root_dir(&self) -> &Path {
        &self.root_dir
    }

    /// Path to `config.toml`.
    #[must_use]
    pub fn config_path(&self) -> PathBuf {
        self.root_dir.join("config.toml")
    }

    /// Path to locally imported Mechvibes sound packs (`<config_dir>/sounds`).
    #[must_use]
    pub fn sounds_dir(&self) -> PathBuf {
        self.root_dir.join("sounds")
    }

    /// Loads `config.toml`, returning [`AppConfig::default()`] if the file does not exist yet.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError::Io`] or [`ConfigError::Toml`] if an existing config cannot be read
    /// or parsed.
    pub fn load(&self) -> Result<AppConfig, ConfigError> {
        let path = self.config_path();
        match fs::read_to_string(&path) {
            Ok(raw) => {
                let parsed: AppConfig =
                    toml::from_str(&raw).map_err(|e| ConfigError::Toml(e.to_string()))?;
                Ok(parsed.sanitized())
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(AppConfig::default()),
            Err(err) => Err(ConfigError::Io(err)),
        }
    }

    /// Atomically persists `config` to `config.toml` via a temporary file rename.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError`] if directory creation, serialization, or file replacement fails.
    pub fn save(&self, config: &AppConfig) -> Result<(), ConfigError> {
        fs::create_dir_all(&self.root_dir)?;
        let sanitized = config.clone().sanitized();
        let encoded =
            toml::to_string_pretty(&sanitized).map_err(|e| ConfigError::Toml(e.to_string()))?;
        let tmp_path = self
            .root_dir
            .join(format!("config.toml.{}.tmp", std::process::id()));
        fs::write(&tmp_path, encoded)?;
        fs::rename(&tmp_path, self.config_path())?;
        Ok(())
    }
}

fn resolve_default_config_dir() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME").map(PathBuf::from).map(|home| {
            home.join("Library")
                .join("Application Support")
                .join("Tact")
        })
    }
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .map(|dir| dir.join("Tact"))
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
            return Some(PathBuf::from(xdg).join("tact"));
        }
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .map(|home| home.join(".config").join("tact"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_config_returns_defaults_and_round_trips() {
        let temp = std::env::temp_dir().join(format!("tact-config-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp);

        let store = ConfigStore::in_dir(temp.clone());
        let initial = store.load().expect("missing config uses defaults");
        assert_eq!(initial, AppConfig::default());

        let mut updated = AppConfig {
            enabled: false,
            volume: 0.42,
            spatial_panning: false,
            active_sound: SoundSelection::Builtin(BuiltinProfile::Typewriter),
            acoustic_params: BuiltinProfile::Typewriter.default_params(),
            profile_params: ProfileParams::default(),
        };
        let custom_thock = AcousticParams {
            click: 0.45,
            thock: 0.92,
            release: 0.30,
        };
        updated.set_params_for(BuiltinProfile::Thock, custom_thock);
        store.save(&updated).expect("save succeeds");
        let reloaded = store.load().expect("reload succeeds");
        assert_eq!(reloaded, updated);
        assert_eq!(reloaded.params_for(BuiltinProfile::Thock), custom_thock);
        assert_eq!(
            reloaded.params_for(BuiltinProfile::Typewriter),
            BuiltinProfile::Typewriter.default_params()
        );

        let _ = fs::remove_dir_all(&temp);
    }
}
