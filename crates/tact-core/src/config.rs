//! Local TOML configuration persistence (zero network activity).

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::traits::{DEFAULT_BUNDLED_PACK_ID, SoundSelection};

/// UI language preference persisted in `config.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Language {
    /// Follow the operating system's preferred language.
    #[default]
    System,
    /// English.
    En,
    /// Simplified Chinese.
    ZhCn,
}

/// UI appearance preference persisted in `config.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemePreference {
    /// Follow macOS Light/Dark appearance.
    #[default]
    System,
    /// Always use light theme.
    Light,
    /// Always use dark theme.
    Dark,
}

const DEFAULT_RELEASE_VOLUME: f32 = 0.75;
const DEFAULT_PAN_WIDTH: f32 = 0.85;

/// Persistent user configuration stored locally as `config.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    /// Master typing sound enablement toggle.
    pub enabled: bool,
    /// Master volume normalized to `0.0..=1.0`.
    pub volume: f32,
    /// Key-up release sound volume multiplier (`0.0..=1.0`, `0.0` disables release sounds).
    pub release_volume: f32,
    /// Whether physical key horizontal panning is applied.
    pub spatial_panning: bool,
    /// Horizontal stereo width multiplier (`0.0..=1.0`).
    pub pan_width: f32,
    /// Slightly softens rapid consecutive key presses (`< 65 ms`) so fast typing stays smooth.
    pub dynamic_softening: bool,
    /// Highlights frequently pressed keys softly on the mini keyboard.
    pub show_heatmap: bool,
    /// UI appearance preference (`system`, `light`, `dark`).
    pub theme: ThemePreference,
    /// UI language preference (`system`, `en`, `zh-cn`).
    pub language: Language,
    /// Currently selected bundled real-recording pack or imported Mechvibes pack.
    pub active_sound: SoundSelection,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            volume: 0.75,
            release_volume: DEFAULT_RELEASE_VOLUME,
            spatial_panning: true,
            pan_width: DEFAULT_PAN_WIDTH,
            dynamic_softening: true,
            show_heatmap: true,
            theme: ThemePreference::System,
            language: Language::System,
            active_sound: SoundSelection::Bundled(DEFAULT_BUNDLED_PACK_ID.to_string()),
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

        if !self.release_volume.is_finite() {
            self.release_volume = DEFAULT_RELEASE_VOLUME;
        }
        self.release_volume = self.release_volume.clamp(0.0, 1.0);

        if !self.pan_width.is_finite() {
            self.pan_width = DEFAULT_PAN_WIDTH;
        }
        self.pan_width = self.pan_width.clamp(0.0, 1.0);
        self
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

        let updated = AppConfig {
            enabled: false,
            volume: 0.42,
            release_volume: 0.35,
            spatial_panning: false,
            pan_width: 0.5,
            dynamic_softening: false,
            show_heatmap: false,
            theme: ThemePreference::Dark,
            language: Language::ZhCn,
            active_sound: SoundSelection::Bundled("cherrymx-blue-pbt".to_string()),
        };
        store.save(&updated).expect("save succeeds");
        let reloaded = store.load().expect("reload succeeds");
        assert_eq!(reloaded, updated);

        let _ = fs::remove_dir_all(&temp);
    }

    #[test]
    fn legacy_dsp_config_parses_cleanly() {
        let temp = std::env::temp_dir().join(format!("tact-legacy-cfg-{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp);
        fs::create_dir_all(&temp).unwrap();
        let store = ConfigStore::in_dir(temp.clone());
        fs::write(
            store.config_path(),
            r#"
enabled = true
volume = 0.54
spatial_panning = true

[active_sound]
kind = "builtin"
id = "rainy75-pro"

[acoustic_params]
click = 0.42
thock = 0.72
release = 0.68
"#,
        )
        .unwrap();

        let loaded = store.load().expect("legacy config loads");
        assert_eq!(
            loaded.active_sound,
            SoundSelection::Bundled("rainy75-pro".to_string())
        );
        assert_eq!(loaded.language, Language::System);

        let _ = fs::remove_dir_all(&temp);
    }
}
