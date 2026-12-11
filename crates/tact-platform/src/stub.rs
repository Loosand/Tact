//! Stub platform implementation for non-macOS targets (prepared for M3 Windows/Linux).

use std::sync::mpsc::Sender;

use tact_core::{KeyListener, ListenerEvent, PermissionState, TrayEvent, TrayHost};

/// Stub key listener for platforms not yet implemented in M1.
pub struct StubKeyListener;

impl StubKeyListener {
    /// Creates a stub listener.
    #[must_use]
    pub fn start(_tx: Sender<ListenerEvent>) -> Self {
        Self
    }
}

impl KeyListener for StubKeyListener {
    fn permission_state(&self) -> PermissionState {
        PermissionState::Unavailable
    }

    fn recheck_permission(&mut self) {}
}

/// No-op guard for non-macOS targets.
pub struct WorkspaceResetGuard;

impl WorkspaceResetGuard {
    /// Installs no-op observers.
    #[must_use]
    pub fn install(_tx: Sender<ListenerEvent>) -> Self {
        Self
    }
}

/// No-op audio device change guard for non-macOS targets.
pub struct AudioDeviceChangeGuard;

impl AudioDeviceChangeGuard {
    /// Installs a no-op listener.
    #[must_use]
    pub fn install(_on_change: impl Fn() + Send + Sync + 'static) -> Self {
        Self
    }
}

/// Detailed breakdown of global key-listening permissions and Secure Input state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputPermissionDetails {
    /// Accessibility trust.
    pub accessibility: bool,
    /// Input Monitoring permission.
    pub input_monitoring: bool,
    /// Whether OS secure input mode is currently active.
    pub secure_input: bool,
}

/// Queries detailed global input permission status on stub targets.
#[must_use]
pub fn input_permission_details() -> InputPermissionDetails {
    InputPermissionDetails {
        accessibility: false,
        input_monitoring: false,
        secure_input: false,
    }
}

/// Checks global input permission state.
#[must_use]
pub fn check_input_permission() -> PermissionState {
    PermissionState::Unavailable
}

/// Prompts for global input permission (unavailable on stub targets).
#[must_use]
pub fn request_input_permission() -> PermissionState {
    PermissionState::Unavailable
}

/// Prompts for accessibility permission (unavailable on stub targets).
#[must_use]
pub fn request_accessibility_permission() -> PermissionState {
    PermissionState::Unavailable
}

/// Reveals the running executable in the system file manager (no-op on stub targets).
pub fn reveal_current_app_in_finder() {}

/// Opens system accessibility settings (no-op on stub targets).
pub fn open_accessibility_settings() {}

/// Opens system input monitoring settings (no-op on stub targets).
pub fn open_input_monitoring_settings() {}

/// Opens an external HTTP/HTTPS URL (no-op on stub targets).
pub fn open_external_url(_url: &str) {}

/// Returns `true` when POSIX locale hints prefer Chinese.
#[must_use]
pub fn system_prefers_chinese() -> bool {
    ["LC_ALL", "LANG"].iter().any(|var| {
        std::env::var(var)
            .ok()
            .is_some_and(|v| v.to_ascii_lowercase().starts_with("zh"))
    })
}

/// Returns whether OS secure password input mode is active.
#[must_use]
pub fn is_secure_input_enabled() -> bool {
    false
}

/// Stub tray host for non-macOS targets.
pub struct StubTrayHost;

impl StubTrayHost {
    /// Installs a no-op tray host.
    #[must_use]
    pub fn install(
        _tx: Sender<TrayEvent>,
        _wake: impl Fn() + Send + Sync + 'static,
    ) -> Option<Self> {
        Some(Self)
    }
}

impl TrayHost for StubTrayHost {
    fn set_active(&mut self, _active: bool) {}
}

/// No-op on non-macOS targets.
pub fn set_accessory_activation_policy() {}

/// No-op on non-macOS targets.
pub fn activate_app() {}

/// No-op on non-macOS targets.
pub fn configure_popover_window() {}

/// Registration status for launching Tact at login.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginItemStatus {
    /// Registered and enabled.
    Enabled,
    /// Not registered.
    Disabled,
    /// Awaiting user approval.
    RequiresApproval,
    /// Unsupported on this platform/runtime.
    Unavailable,
}

/// Queries the OS login item registration status.
#[must_use]
pub fn login_item_status() -> LoginItemStatus {
    LoginItemStatus::Unavailable
}

/// Registers or unregisters Launch at Login (unsupported on stub targets).
///
/// # Errors
///
/// Always returns an unsupported error on stub targets.
pub fn set_login_item_enabled(_enabled: bool) -> Result<LoginItemStatus, String> {
    Err("Launch at Login is not supported on this platform".to_string())
}
