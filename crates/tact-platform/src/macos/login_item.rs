//! macOS Launch at Login registration via `SMAppService` (macOS 13+).

#![allow(unsafe_code)]

use std::ffi::CStr;
use std::ptr;

use objc2::msg_send;
use objc2::runtime::{AnyClass, AnyObject, Bool};

#[link(name = "ServiceManagement", kind = "framework")]
unsafe extern "C" {}

/// Registration status for launching Tact at login.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginItemStatus {
    /// Registered and enabled in System Settings -> Login Items.
    Enabled,
    /// Not registered for automatic launch at login.
    Disabled,
    /// Registered, awaiting user approval in System Settings -> Login Items.
    RequiresApproval,
    /// Unavailable (e.g., running as a raw CLI binary outside a `.app` bundle or macOS < 13).
    Unavailable,
}

fn running_from_app_bundle() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.to_str().map(|s| s.contains(".app/Contents/MacOS/")))
        .unwrap_or(false)
}

/// Queries the current macOS Login Item registration status.
#[must_use]
pub fn login_item_status() -> LoginItemStatus {
    if !running_from_app_bundle() {
        return LoginItemStatus::Unavailable;
    }
    let Some(cls) = AnyClass::get(c"SMAppService") else {
        return LoginItemStatus::Unavailable;
    };
    // SAFETY: `SMAppService.mainAppService` and `.status` are public macOS 13+ APIs.
    unsafe {
        let service: *mut AnyObject = msg_send![cls, mainAppService];
        let Some(service_ref) = service.as_ref() else {
            return LoginItemStatus::Unavailable;
        };
        let status: isize = msg_send![service_ref, status];
        map_sm_status(status)
    }
}

/// Registers or unregisters Tact as a macOS Login Item (`SMAppService.mainAppService`).
///
/// # Errors
///
/// Returns an error message if not running inside a `.app` bundle or if macOS rejects the change.
pub fn set_login_item_enabled(enabled: bool) -> Result<LoginItemStatus, String> {
    if !running_from_app_bundle() {
        return Err("Launch at Login requires running Tact.app".to_string());
    }
    let Some(cls) = AnyClass::get(c"SMAppService") else {
        return Err("SMAppService requires macOS 13 or newer".to_string());
    };

    // SAFETY: Calls `mainAppService`, then `registerAndReturnError:` or `unregisterAndReturnError:`
    // passing a valid pointer to a nullable `*mut AnyObject` (`NSError**`).
    unsafe {
        let service: *mut AnyObject = msg_send![cls, mainAppService];
        let Some(service_ref) = service.as_ref() else {
            return Err("SMAppService.mainAppService returned nil".to_string());
        };
        let mut err: *mut AnyObject = ptr::null_mut();
        let ok: Bool = if enabled {
            msg_send![service_ref, registerAndReturnError: &mut err]
        } else {
            msg_send![service_ref, unregisterAndReturnError: &mut err]
        };
        if ok.as_bool() {
            let status: isize = msg_send![service_ref, status];
            Ok(map_sm_status(status))
        } else {
            Err(describe_ns_error(err))
        }
    }
}

const fn map_sm_status(raw: isize) -> LoginItemStatus {
    match raw {
        1 => LoginItemStatus::Enabled,
        2 => LoginItemStatus::RequiresApproval,
        0 => LoginItemStatus::Disabled,
        _ => LoginItemStatus::Unavailable,
    }
}

unsafe fn describe_ns_error(err: *mut AnyObject) -> String {
    if err.is_null() {
        return "System rejected Login Item update".to_string();
    }
    // SAFETY: `err` is a non-null `NSError` pointer from `registerAndReturnError:`.
    unsafe {
        let desc: *mut AnyObject = msg_send![err, localizedDescription];
        if let Some(desc_ref) = desc.as_ref() {
            let utf8: *const std::ffi::c_char = msg_send![desc_ref, UTF8String];
            if !utf8.is_null() {
                return CStr::from_ptr(utf8).to_string_lossy().into_owned();
            }
        }
    }
    "System rejected Login Item update".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_item_status_does_not_crash() {
        let status = login_item_status();
        assert!(matches!(
            status,
            LoginItemStatus::Enabled
                | LoginItemStatus::Disabled
                | LoginItemStatus::RequiresApproval
                | LoginItemStatus::Unavailable
        ));
    }
}
