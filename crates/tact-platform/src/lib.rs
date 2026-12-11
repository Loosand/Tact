#![deny(unsafe_code)]
//! Platform abstraction layer for global key listening, permissions, and tray integration.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(not(target_os = "macos"))]
mod stub;

#[cfg(target_os = "macos")]
pub use macos::{
    LoginItemStatus, MacKeyListener as PlatformKeyListener, MacTrayHost as PlatformTrayHost,
    WorkspaceResetGuard, activate_app, check_input_permission, configure_popover_window,
    is_secure_input_enabled, login_item_status, open_accessibility_settings,
    open_input_monitoring_settings, set_accessory_activation_policy, set_login_item_enabled,
};
#[cfg(not(target_os = "macos"))]
pub use stub::{
    LoginItemStatus, StubKeyListener as PlatformKeyListener, StubTrayHost as PlatformTrayHost,
    WorkspaceResetGuard, activate_app, check_input_permission, configure_popover_window,
    is_secure_input_enabled, login_item_status, open_accessibility_settings,
    open_input_monitoring_settings, set_accessory_activation_policy, set_login_item_enabled,
};
