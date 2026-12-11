//! macOS platform FFI boundary (`CGEventTap`, Accessibility/Input Monitoring, Secure Input).

pub mod audio_device;
pub mod key_listener;
pub mod keycode;
pub mod login_item;
pub mod permissions;
pub mod tray;

pub use audio_device::AudioDeviceChangeGuard;
pub use key_listener::{MacKeyListener, WorkspaceResetGuard};
pub use login_item::{LoginItemStatus, login_item_status, set_login_item_enabled};
pub use permissions::{
    InputPermissionDetails, check_input_permission, input_permission_details,
    is_secure_input_enabled, open_accessibility_settings, open_external_url,
    open_input_monitoring_settings, request_accessibility_permission, request_input_permission,
    reveal_current_app_in_finder, system_prefers_chinese,
};
pub use tray::{
    MacTrayHost, activate_app, configure_popover_window, set_accessory_activation_policy,
};

#[allow(unsafe_code)]
mod cocoa_str {
    use std::ffi::c_void;

    use objc2::rc::{Allocated, Retained};
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};

    const UTF8_ENCODING: usize = 4;

    pub(crate) fn ns_string(text: &str) -> Option<Retained<AnyObject>> {
        // SAFETY: `alloc` returns an `Allocated<NSString>` initialized immediately with valid
        // UTF-8 bytes and exact length; returns `nil` on failure.
        unsafe {
            let string: Allocated<AnyObject> = msg_send![class!(NSString), alloc];
            let bytes = text.as_ptr().cast::<c_void>();
            msg_send![string, initWithBytes: bytes, length: text.len(), encoding: UTF8_ENCODING]
        }
    }
}

pub(super) use cocoa_str::ns_string;
