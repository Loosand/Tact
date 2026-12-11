//! macOS Accessibility, Input Monitoring, and Secure Input FFI checks.

#![allow(unsafe_code)]

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{class, msg_send};
use tact_core::PermissionState;

use super::ns_string;

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrusted() -> bool;
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGPreflightListenEventAccess() -> bool;
    fn CGRequestListenEventAccess() -> bool;
}

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn IsSecureEventInputEnabled() -> bool;
}

#[link(name = "AppKit", kind = "framework")]
unsafe extern "C" {}

/// Detailed breakdown of macOS global key-listening permissions and Secure Input state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputPermissionDetails {
    /// Accessibility trust (`AXIsProcessTrusted`).
    pub accessibility: bool,
    /// Input Monitoring permission (`CGPreflightListenEventAccess`).
    pub input_monitoring: bool,
    /// Whether macOS Secure Event Input is currently active.
    pub secure_input: bool,
}

/// Queries Accessibility, Input Monitoring, and Secure Event Input status on macOS.
#[must_use]
pub fn input_permission_details() -> InputPermissionDetails {
    // SAFETY: `AXIsProcessTrusted`, `CGPreflightListenEventAccess`, and
    // `IsSecureEventInputEnabled` are thread-safe read-only C queries taking no pointers.
    unsafe {
        InputPermissionDetails {
            accessibility: AXIsProcessTrusted(),
            input_monitoring: CGPreflightListenEventAccess(),
            secure_input: IsSecureEventInputEnabled(),
        }
    }
}

/// Checks whether the process currently holds permission for global key listening.
#[must_use]
pub fn check_input_permission() -> PermissionState {
    let details = input_permission_details();
    if details.accessibility || details.input_monitoring {
        PermissionState::Granted
    } else {
        PermissionState::Denied
    }
}

/// Prompts macOS to register Tact for Input Monitoring and returns the resulting permission state.
#[must_use]
pub fn request_input_permission() -> PermissionState {
    // SAFETY: `CGRequestListenEventAccess` takes no arguments and triggers the OS permission prompt
    // / registration in System Settings -> Privacy & Security -> Input Monitoring.
    let _ = unsafe { CGRequestListenEventAccess() };
    check_input_permission()
}

/// Returns `true` when macOS Secure Event Input is active (for example in password fields).
#[must_use]
pub fn is_secure_input_enabled() -> bool {
    // SAFETY: `IsSecureEventInputEnabled` is a read-only Carbon API taking no arguments.
    unsafe { IsSecureEventInputEnabled() }
}

/// Opens System Settings -> Privacy & Security -> Accessibility.
pub fn open_accessibility_settings() {
    open_settings_url(
        "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility",
    );
}

/// Opens System Settings -> Privacy & Security -> Input Monitoring.
pub fn open_input_monitoring_settings() {
    open_settings_url(
        "x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent",
    );
}

fn open_settings_url(url_str: &str) {
    let Some(ns_str) = ns_string(url_str) else {
        return;
    };
    // SAFETY: Wraps the valid `NSString` in an `NSURL` and passes it to
    // `[[NSWorkspace sharedWorkspace] openURL:]`. Returned pointers are null-checked.
    unsafe {
        let url: Option<Retained<AnyObject>> = msg_send![class!(NSURL), URLWithString: &*ns_str];
        let Some(url) = url else {
            return;
        };
        let workspace: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
        if !workspace.is_null() {
            let _: bool = msg_send![workspace, openURL: &*url];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permission_and_secure_input_queries_do_not_crash() {
        let details = input_permission_details();
        let perm = check_input_permission();
        assert_eq!(
            perm,
            if details.accessibility || details.input_monitoring {
                PermissionState::Granted
            } else {
                PermissionState::Denied
            }
        );
        let _ = is_secure_input_enabled();
    }
}
