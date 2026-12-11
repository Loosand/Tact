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
}

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn IsSecureEventInputEnabled() -> bool;
}

#[link(name = "AppKit", kind = "framework")]
unsafe extern "C" {}

/// Checks whether the process currently holds permission for global key listening.
#[must_use]
pub fn check_input_permission() -> PermissionState {
    // SAFETY: `AXIsProcessTrusted` and `CGPreflightListenEventAccess` are thread-safe C queries
    // taking no pointers and returning a boolean status.
    let granted = unsafe { AXIsProcessTrusted() || CGPreflightListenEventAccess() };
    if granted {
        PermissionState::Granted
    } else {
        PermissionState::Denied
    }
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
        let perm = check_input_permission();
        assert!(matches!(
            perm,
            PermissionState::Granted | PermissionState::Denied
        ));
        let _ = is_secure_input_enabled();
    }
}
