//! macOS Accessibility, Input Monitoring, and Secure Input FFI checks.

#![allow(unsafe_code)]

use std::ffi::{CStr, c_char, c_void};
use std::path::PathBuf;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{class, msg_send};
use tact_core::PermissionState;

use super::ns_string;

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrusted() -> bool;
    fn AXIsProcessTrustedWithOptions(options: *const c_void) -> bool;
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

/// Prompts macOS to register Tact for Accessibility and returns the resulting permission state.
#[must_use]
pub fn request_accessibility_permission() -> PermissionState {
    if let Some(key) = ns_string("AXTrustedCheckOptionPrompt") {
        // SAFETY: Constructs `{ "AXTrustedCheckOptionPrompt": @YES }` with Foundation types
        // and passes the retained `NSDictionary` pointer to `AXIsProcessTrustedWithOptions`.
        unsafe {
            let yes: Option<Retained<AnyObject>> =
                msg_send![class!(NSNumber), numberWithBool: true];
            if let Some(yes) = yes {
                let opts: Option<Retained<AnyObject>> =
                    msg_send![class!(NSDictionary), dictionaryWithObject: &*yes, forKey: &*key];
                if let Some(opts) = opts {
                    let _ = AXIsProcessTrustedWithOptions(Retained::as_ptr(&opts).cast::<c_void>());
                }
            }
        }
    }
    check_input_permission()
}

fn current_app_bundle_or_exe() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    for ancestor in exe.ancestors() {
        if ancestor.extension().and_then(|e| e.to_str()) == Some("app") {
            return Some(ancestor.to_path_buf());
        }
    }
    Some(exe)
}

/// Reveals the running `Tact.app` bundle (or executable in dev builds) in Finder.
pub fn reveal_current_app_in_finder() {
    let Some(target) = current_app_bundle_or_exe() else {
        return;
    };
    let Some(path_str) = target.to_str() else {
        return;
    };
    let Some(ns_path) = ns_string(path_str) else {
        return;
    };
    // SAFETY: Wraps the valid `NSString` path into a file `NSURL`, creates a single-element
    // `NSArray`, and calls `activateFileViewerSelectingURLs:` on `[NSWorkspace sharedWorkspace]`.
    unsafe {
        let url: Option<Retained<AnyObject>> = msg_send![class!(NSURL), fileURLWithPath: &*ns_path];
        let Some(url) = url else {
            return;
        };
        let urls: Option<Retained<AnyObject>> = msg_send![class!(NSArray), arrayWithObject: &*url];
        let Some(urls) = urls else {
            return;
        };
        let workspace: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
        if !workspace.is_null() {
            let _: () = msg_send![workspace, activateFileViewerSelectingURLs: &*urls];
        }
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

/// Opens an external HTTP/HTTPS URL in the user's default browser.
pub fn open_external_url(url: &str) {
    if url.starts_with("https://") || url.starts_with("http://") {
        open_settings_url(url);
    }
}

/// Returns `true` when the macOS user's primary preferred language is Chinese.
#[must_use]
pub fn system_prefers_chinese() -> bool {
    // SAFETY: Queries `[NSLocale preferredLanguages]` and reads its first `NSString`'s UTF-8
    // C string pointer if non-empty; falls back to POSIX locale env vars when unavailable.
    unsafe {
        let langs: *mut AnyObject = msg_send![class!(NSLocale), preferredLanguages];
        if let Some(langs_ref) = langs.as_ref() {
            let count: usize = msg_send![langs_ref, count];
            if count > 0 {
                let first: *mut AnyObject = msg_send![langs_ref, objectAtIndex: 0_usize];
                if let Some(first_ref) = first.as_ref() {
                    let utf8: *const c_char = msg_send![first_ref, UTF8String];
                    if !utf8.is_null() {
                        let lang = CStr::from_ptr(utf8).to_string_lossy();
                        return lang.to_ascii_lowercase().starts_with("zh");
                    }
                }
            }
        }
    }
    ["LC_ALL", "LANG"].iter().any(|var| {
        std::env::var(var)
            .ok()
            .is_some_and(|v| v.to_ascii_lowercase().starts_with("zh"))
    })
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

    #[test]
    fn current_app_bundle_or_exe_resolves_path() {
        assert!(current_app_bundle_or_exe().is_some());
    }
}
