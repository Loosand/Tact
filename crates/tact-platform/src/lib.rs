#![deny(unsafe_code)]
//! Platform abstraction layer for global key listening, permissions, and tray integration.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(not(target_os = "macos"))]
mod stub;

#[cfg(target_os = "macos")]
pub use macos::{
    AudioDeviceChangeGuard, InputPermissionDetails, LoginItemStatus,
    MacKeyListener as PlatformKeyListener, MacTrayHost as PlatformTrayHost, WorkspaceResetGuard,
    activate_app, check_input_permission, configure_popover_window, input_permission_details,
    is_secure_input_enabled, login_item_status, open_accessibility_settings, open_external_url,
    open_input_monitoring_settings, request_accessibility_permission, request_input_permission,
    reveal_current_app_in_finder, set_accessory_activation_policy, set_login_item_enabled,
    system_prefers_chinese,
};
#[cfg(not(target_os = "macos"))]
pub use stub::{
    AudioDeviceChangeGuard, InputPermissionDetails, LoginItemStatus,
    StubKeyListener as PlatformKeyListener, StubTrayHost as PlatformTrayHost, WorkspaceResetGuard,
    activate_app, check_input_permission, configure_popover_window, input_permission_details,
    is_secure_input_enabled, login_item_status, open_accessibility_settings, open_external_url,
    open_input_monitoring_settings, request_accessibility_permission, request_input_permission,
    reveal_current_app_in_finder, set_accessory_activation_policy, set_login_item_enabled,
    system_prefers_chinese,
};
