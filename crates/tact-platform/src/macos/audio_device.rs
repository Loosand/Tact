//! `CoreAudio` default output device hot-swap listener for macOS.

#![allow(unsafe_code)]

use std::ffi::c_void;
use std::ptr;

type AudioObjectID = u32;
type OSStatus = i32;
type AudioObjectPropertyListenerProc = unsafe extern "C" fn(
    in_object_id: AudioObjectID,
    in_number_addresses: u32,
    in_addresses: *const AudioObjectPropertyAddress,
    in_client_data: *mut c_void,
) -> OSStatus;

const K_AUDIO_OBJECT_SYSTEM_OBJECT: AudioObjectID = 1;
const K_AUDIO_HARDWARE_PROPERTY_DEFAULT_OUTPUT_DEVICE: u32 = u32::from_be_bytes(*b"dOut");
const K_AUDIO_OBJECT_PROPERTY_SCOPE_GLOBAL: u32 = u32::from_be_bytes(*b"glob");
const K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN: u32 = 0;

#[repr(C)]
#[derive(Clone, Copy)]
struct AudioObjectPropertyAddress {
    m_selector: u32,
    m_scope: u32,
    m_element: u32,
}

const DEFAULT_OUTPUT_ADDR: AudioObjectPropertyAddress = AudioObjectPropertyAddress {
    m_selector: K_AUDIO_HARDWARE_PROPERTY_DEFAULT_OUTPUT_DEVICE,
    m_scope: K_AUDIO_OBJECT_PROPERTY_SCOPE_GLOBAL,
    m_element: K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN,
};

#[link(name = "CoreAudio", kind = "framework")]
unsafe extern "C" {
    fn AudioObjectAddPropertyListener(
        in_object_id: AudioObjectID,
        in_address: *const AudioObjectPropertyAddress,
        in_listener: AudioObjectPropertyListenerProc,
        in_client_data: *mut c_void,
    ) -> OSStatus;
    fn AudioObjectRemovePropertyListener(
        in_object_id: AudioObjectID,
        in_address: *const AudioObjectPropertyAddress,
        in_listener: AudioObjectPropertyListenerProc,
        in_client_data: *mut c_void,
    ) -> OSStatus;
}

type ChangeCallback = Box<dyn Fn() + Send + Sync>;

unsafe extern "C" fn on_default_output_changed(
    _in_object_id: AudioObjectID,
    _in_number_addresses: u32,
    _in_addresses: *const AudioObjectPropertyAddress,
    in_client_data: *mut c_void,
) -> OSStatus {
    if !in_client_data.is_null() {
        // SAFETY: `in_client_data` points to the heap-allocated `ChangeCallback` kept alive
        // until `AudioObjectRemovePropertyListener` completes in `Drop`.
        let cb = unsafe { &*(in_client_data.cast::<ChangeCallback>()) };
        cb();
    }
    0
}

/// Subscribes to macOS default audio output device changes (e.g. `AirPods` / headphones plug-in).
pub struct AudioDeviceChangeGuard {
    callback_ptr: *mut c_void,
}

impl AudioDeviceChangeGuard {
    /// Installs a `CoreAudio` listener invoking `on_change` whenever the default output changes.
    #[must_use]
    pub fn install(on_change: impl Fn() + Send + Sync + 'static) -> Self {
        let boxed: Box<ChangeCallback> = Box::new(Box::new(on_change));
        let ptr = Box::into_raw(boxed).cast::<c_void>();
        // SAFETY: `DEFAULT_OUTPUT_ADDR` is a valid property address on the system object and `ptr`
        // remains valid until `Drop` removes the listener and reclaims the box.
        let status = unsafe {
            AudioObjectAddPropertyListener(
                K_AUDIO_OBJECT_SYSTEM_OBJECT,
                &DEFAULT_OUTPUT_ADDR,
                on_default_output_changed,
                ptr,
            )
        };
        if status != 0 {
            // SAFETY: Registration failed; callback will never fire, so reclaim `ptr` immediately.
            unsafe { drop(Box::from_raw(ptr.cast::<ChangeCallback>())) };
            return Self {
                callback_ptr: ptr::null_mut(),
            };
        }
        Self { callback_ptr: ptr }
    }
}

impl Drop for AudioDeviceChangeGuard {
    fn drop(&mut self) {
        if !self.callback_ptr.is_null() {
            // SAFETY: Unregisters the exact listener pointer added in `install`, then reclaims it.
            unsafe {
                let _ = AudioObjectRemovePropertyListener(
                    K_AUDIO_OBJECT_SYSTEM_OBJECT,
                    &DEFAULT_OUTPUT_ADDR,
                    on_default_output_changed,
                    self.callback_ptr,
                );
                drop(Box::from_raw(self.callback_ptr.cast::<ChangeCallback>()));
            }
            self.callback_ptr = ptr::null_mut();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_device_listener_installs_and_drops_cleanly() {
        let guard = AudioDeviceChangeGuard::install(|| {});
        drop(guard);
    }
}
