#![deny(unsafe_code)]
//! Platform abstraction layer for global key listening, permissions, and tray integration.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(not(target_os = "macos"))]
mod stub;

#[cfg(target_os = "macos")]
pub use macos::{
    MacKeyListener as PlatformKeyListener, MacTrayHost as PlatformTrayHost, WorkspaceResetGuard,
    activate_app, check_input_permission, configure_popover_window, is_secure_input_enabled,
    open_accessibility_settings, open_input_monitoring_settings, set_accessory_activation_policy,
};
#[cfg(not(target_os = "macos"))]
pub use stub::{
    StubKeyListener as PlatformKeyListener, StubTrayHost as PlatformTrayHost, WorkspaceResetGuard,
    activate_app, check_input_permission, configure_popover_window, is_secure_input_enabled,
    open_accessibility_settings, open_input_monitoring_settings, set_accessory_activation_policy,
};
