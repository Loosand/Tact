#![deny(unsafe_code)]
//! Core domain types, traits, event dispatcher, and TOML config persistence for Tact.

pub mod config;
pub mod dispatcher;
pub mod key;
pub mod traits;

pub use config::{AppConfig, ConfigError, ConfigStore, ProfileParams};
pub use dispatcher::EventDispatcher;
pub use key::{KeyAction, KeyEvent, KeySizeClass, PhysicalKey};
pub use traits::{
    AcousticParams, BuiltinProfile, KeyListener, ListenerEvent, PermissionState, SoundSelection,
    SoundSource, SoundTrigger, TrayAnchor, TrayEvent, TrayHost,
};
