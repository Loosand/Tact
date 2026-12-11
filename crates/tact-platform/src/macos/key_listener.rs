//! Global read-only `CGEventTap` physical key listener and state-reset observers for macOS.

#![allow(unsafe_code)]

use std::ffi::c_void;
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{class, msg_send};
use tact_core::{KeyAction, KeyEvent, KeyListener, ListenerEvent, PermissionState};

use crate::macos::keycode::{map_macos_keycode, modifier_action_from_flags};
use crate::macos::permissions::{check_input_permission, is_secure_input_enabled};

type CFIndex = isize;
type CFAllocatorRef = *const c_void;
type CFMachPortRef = *mut c_void;
type CFRunLoopRef = *mut c_void;
type CFRunLoopSourceRef = *mut c_void;
type CFStringRef = *const c_void;
type CGEventTapProxy = *mut c_void;
type CGEventRef = *mut c_void;

const K_CG_SESSION_EVENT_TAP: u32 = 1;
const K_CG_HEAD_INSERT_EVENT_TAP: u32 = 0;
const K_CG_EVENT_TAP_OPTION_LISTEN_ONLY: u32 = 1;

const K_CG_EVENT_KEY_DOWN: u32 = 10;
const K_CG_EVENT_KEY_UP: u32 = 11;
const K_CG_EVENT_FLAGS_CHANGED: u32 = 12;
const K_CG_EVENT_TAP_DISABLED_BY_TIMEOUT: u32 = 0xFFFF_FFFE;
const K_CG_EVENT_TAP_DISABLED_BY_USER_INPUT: u32 = 0xFFFF_FFFF;

const K_CG_KEYBOARD_EVENT_AUTOREPEAT: u32 = 8;
const K_CG_KEYBOARD_EVENT_KEYCODE: u32 = 9;

type CGEventTapCallBack = unsafe extern "C" fn(
    proxy: CGEventTapProxy,
    event_type: u32,
    event: CGEventRef,
    user_info: *mut c_void,
) -> CGEventRef;

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGEventTapCreate(
        tap: u32,
        place: u32,
        options: u32,
        events_of_interest: u64,
        callback: CGEventTapCallBack,
        user_info: *mut c_void,
    ) -> CFMachPortRef;
    fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);
    fn CGEventGetIntegerValueField(event: CGEventRef, field: u32) -> i64;
    fn CGEventGetFlags(event: CGEventRef) -> u64;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFRunLoopCommonModes: CFStringRef;
    fn CFMachPortCreateRunLoopSource(
        allocator: CFAllocatorRef,
        port: CFMachPortRef,
        order: CFIndex,
    ) -> CFRunLoopSourceRef;
    fn CFRunLoopGetCurrent() -> CFRunLoopRef;
    fn CFRunLoopAddSource(rl: CFRunLoopRef, source: CFRunLoopSourceRef, mode: CFStringRef);
    fn CFRunLoopRemoveSource(rl: CFRunLoopRef, source: CFRunLoopSourceRef, mode: CFStringRef);
    fn CFRunLoopRun();
    fn CFRunLoopStop(rl: CFRunLoopRef);
    fn CFRelease(cf: *const c_void);
}

struct TapContext {
    tx: Sender<ListenerEvent>,
    tap_port: AtomicUsize,
    in_secure_input: AtomicBool,
}

unsafe extern "C" fn event_tap_callback(
    _proxy: CGEventTapProxy,
    event_type: u32,
    event: CGEventRef,
    user_info: *mut c_void,
) -> CGEventRef {
    if user_info.is_null() {
        return event;
    }
    // SAFETY: `user_info` points to the heap-allocated `TapContext` kept alive until after
    // `CFRunLoopRun()` exits and the source is removed.
    let ctx = unsafe { &*(user_info as *const TapContext) };

    if event_type == K_CG_EVENT_TAP_DISABLED_BY_TIMEOUT
        || event_type == K_CG_EVENT_TAP_DISABLED_BY_USER_INPUT
    {
        let port = ctx.tap_port.load(Ordering::Acquire) as CFMachPortRef;
        if !port.is_null() {
            // SAFETY: `port` is a valid `CFMachPortRef` while the runloop is active.
            unsafe { CGEventTapEnable(port, true) };
        }
        return event;
    }

    if is_secure_input_enabled() {
        if !ctx.in_secure_input.swap(true, Ordering::AcqRel) {
            let _ = ctx.tx.send(ListenerEvent::ResetPressed);
        }
        return event;
    }
    ctx.in_secure_input.store(false, Ordering::Release);

    if event.is_null() {
        return event;
    }

    // Privacy boundary: read ONLY physical keycode, autorepeat flag, and modifier flags.
    // Never read translated Unicode strings or characters.
    // SAFETY: `event` is a non-null `CGEventRef` valid for the duration of the callback.
    let keycode = unsafe { CGEventGetIntegerValueField(event, K_CG_KEYBOARD_EVENT_KEYCODE) } as u16;
    let key = map_macos_keycode(keycode);

    let key_event = match event_type {
        K_CG_EVENT_KEY_DOWN => {
            // SAFETY: `event` is a non-null keyboard `CGEventRef`.
            let repeat =
                unsafe { CGEventGetIntegerValueField(event, K_CG_KEYBOARD_EVENT_AUTOREPEAT) } != 0;
            Some(KeyEvent {
                key,
                action: KeyAction::Down,
                is_repeat: repeat,
            })
        }
        K_CG_EVENT_KEY_UP => Some(KeyEvent {
            key,
            action: KeyAction::Up,
            is_repeat: false,
        }),
        K_CG_EVENT_FLAGS_CHANGED => {
            // SAFETY: `event` is a non-null `FlagsChanged` `CGEventRef`.
            let flags = unsafe { CGEventGetFlags(event) };
            modifier_action_from_flags(keycode, flags).map(|action| KeyEvent {
                key,
                action,
                is_repeat: false,
            })
        }
        _ => None,
    };

    if let Some(ev) = key_event {
        let _ = ctx.tx.send(ListenerEvent::Key(ev));
    }

    event
}

struct SharedState {
    permission: PermissionState,
    run_loop: usize,
    stopped: bool,
}

/// macOS `CGEventTap` global physical key listener running on a dedicated `CFRunLoop` thread.
pub struct MacKeyListener {
    tx: Sender<ListenerEvent>,
    shared: Arc<Mutex<SharedState>>,
    worker: Option<JoinHandle<()>>,
}

impl MacKeyListener {
    /// Starts the background listener thread and attaches `CGEventTap` once permission is granted.
    #[must_use]
    pub fn start(tx: Sender<ListenerEvent>) -> Self {
        let initial_perm = check_input_permission();
        let shared = Arc::new(Mutex::new(SharedState {
            permission: initial_perm,
            run_loop: 0,
            stopped: false,
        }));
        let thread_shared = Arc::clone(&shared);
        let thread_tx = tx.clone();

        let worker = thread::Builder::new()
            .name("tact-cgeventtap".to_string())
            .spawn(move || {
                listener_thread(thread_tx, thread_shared);
            })
            .ok();

        Self { tx, shared, worker }
    }
}

impl KeyListener for MacKeyListener {
    fn permission_state(&self) -> PermissionState {
        self.shared
            .lock()
            .map_or(PermissionState::Unavailable, |g| g.permission)
    }

    fn recheck_permission(&mut self) {
        let current = check_input_permission();
        if let Ok(mut guard) = self.shared.lock() {
            if guard.permission != current {
                guard.permission = current;
                let _ = self.tx.send(ListenerEvent::PermissionChanged(current));
            }
            if current != PermissionState::Granted && guard.run_loop != 0 {
                let rl = guard.run_loop as CFRunLoopRef;
                // SAFETY: `CFRunLoopStop` is thread-safe and stops the listener's active run loop
                // so a tap created without valid TCC trust can tear down cleanly.
                unsafe { CFRunLoopStop(rl) };
            }
        }
    }
}

impl Drop for MacKeyListener {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.shared.lock() {
            guard.stopped = true;
            let rl = guard.run_loop as CFRunLoopRef;
            if !rl.is_null() {
                // SAFETY: `CFRunLoopStop` is thread-safe and stops the listener's run loop.
                unsafe { CFRunLoopStop(rl) };
            }
        }
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

fn listener_thread(tx: Sender<ListenerEvent>, shared: Arc<Mutex<SharedState>>) {
    let mut last_reported = shared
        .lock()
        .map_or(PermissionState::Denied, |g| g.permission);

    loop {
        if shared.lock().is_ok_and(|g| g.stopped) {
            break;
        }

        let perm = check_input_permission();
        if perm != PermissionState::Granted {
            if perm != last_reported {
                last_reported = perm;
                if let Ok(mut guard) = shared.lock() {
                    guard.permission = perm;
                }
                let _ = tx.send(ListenerEvent::PermissionChanged(perm));
            }
            thread::sleep(Duration::from_millis(1000));
            continue;
        }

        let ctx = Box::new(TapContext {
            tx: tx.clone(),
            tap_port: AtomicUsize::new(0),
            in_secure_input: AtomicBool::new(false),
        });
        let ctx_ptr = Box::into_raw(ctx);

        let mask = (1_u64 << K_CG_EVENT_KEY_DOWN)
            | (1_u64 << K_CG_EVENT_KEY_UP)
            | (1_u64 << K_CG_EVENT_FLAGS_CHANGED);

        // SAFETY: `ctx_ptr` points to a valid `TapContext` that outlives `CFRunLoopRun` and is
        // freed right after the run loop exits and the tap source is removed.
        let tap = unsafe {
            CGEventTapCreate(
                K_CG_SESSION_EVENT_TAP,
                K_CG_HEAD_INSERT_EVENT_TAP,
                K_CG_EVENT_TAP_OPTION_LISTEN_ONLY,
                mask,
                event_tap_callback,
                ctx_ptr.cast::<c_void>(),
            )
        };

        if tap.is_null() {
            // SAFETY: `tap` failed to create, so callback will never run; reclaim `ctx_ptr`.
            unsafe { drop(Box::from_raw(ctx_ptr)) };
            let denied = PermissionState::Denied;
            if denied != last_reported {
                last_reported = denied;
                if let Ok(mut guard) = shared.lock() {
                    guard.permission = denied;
                }
                let _ = tx.send(ListenerEvent::PermissionChanged(denied));
            }
            thread::sleep(Duration::from_millis(1000));
            continue;
        }

        if last_reported != PermissionState::Granted {
            last_reported = PermissionState::Granted;
            if let Ok(mut guard) = shared.lock() {
                guard.permission = PermissionState::Granted;
            }
            let _ = tx.send(ListenerEvent::PermissionChanged(PermissionState::Granted));
        }

        // SAFETY: `ctx_ptr` and `tap` are valid; `CFMachPortCreateRunLoopSource` creates an
        // owned run loop source added to this thread's `CFRunLoop`.
        unsafe {
            (*ctx_ptr).tap_port.store(tap as usize, Ordering::Release);
            let source = CFMachPortCreateRunLoopSource(ptr::null(), tap, 0);
            if source.is_null() {
                CFRelease(tap);
                drop(Box::from_raw(ctx_ptr));
                thread::sleep(Duration::from_millis(1500));
                continue;
            }
            let rl = CFRunLoopGetCurrent();
            if let Ok(mut guard) = shared.lock() {
                if guard.stopped {
                    CFRelease(source);
                    CFRelease(tap);
                    drop(Box::from_raw(ctx_ptr));
                    break;
                }
                guard.run_loop = rl as usize;
            }
            CFRunLoopAddSource(rl, source, kCFRunLoopCommonModes);
            CGEventTapEnable(tap, true);
            CFRunLoopRun();

            if let Ok(mut guard) = shared.lock() {
                guard.run_loop = 0;
            }
            CGEventTapEnable(tap, false);
            CFRunLoopRemoveSource(rl, source, kCFRunLoopCommonModes);
            CFRelease(source);
            CFRelease(tap);
            drop(Box::from_raw(ctx_ptr));
        }

        if shared.lock().is_ok_and(|g| g.stopped) {
            break;
        }
        thread::sleep(Duration::from_millis(500));
    }
}

#[derive(Clone, Copy)]
enum NotificationCenterKind {
    Workspace,
    Distributed,
}

struct RegisteredObserver {
    kind: NotificationCenterKind,
    token: Retained<AnyObject>,
}

impl Drop for RegisteredObserver {
    fn drop(&mut self) {
        // SAFETY: Removes an observer token previously returned by the matching notification center.
        unsafe {
            let center = match self.kind {
                NotificationCenterKind::Workspace => {
                    let ws: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
                    if ws.is_null() {
                        return;
                    }
                    let nc: *mut AnyObject = msg_send![ws, notificationCenter];
                    nc
                }
                NotificationCenterKind::Distributed => {
                    msg_send![class!(NSDistributedNotificationCenter), defaultCenter]
                }
            };
            if !center.is_null() {
                let _: () = msg_send![center, removeObserver: &*self.token];
            }
        }
    }
}

/// Registers macOS workspace & screen-lock observers that emit [`ListenerEvent::ResetPressed`].
///
/// Must be installed on the main thread when running with an `AppKit` run loop.
pub struct WorkspaceResetGuard {
    _observers: Vec<RegisteredObserver>,
}

impl WorkspaceResetGuard {
    /// Subscribes to active-app switch, space switch, wake from sleep, and screen lock events.
    #[must_use]
    pub fn install(tx: Sender<ListenerEvent>) -> Self {
        let mut observers = Vec::new();
        for name in [
            "NSWorkspaceDidWakeNotification",
            "NSWorkspaceActiveSpaceDidChangeNotification",
            "NSWorkspaceDidActivateApplicationNotification",
        ] {
            if let Some(obs) = register_observer(NotificationCenterKind::Workspace, name, &tx) {
                observers.push(obs);
            }
        }
        if let Some(obs) = register_observer(
            NotificationCenterKind::Distributed,
            "com.apple.screenIsLocked",
            &tx,
        ) {
            observers.push(obs);
        }
        Self {
            _observers: observers,
        }
    }
}

fn register_observer(
    kind: NotificationCenterKind,
    name: &str,
    tx: &Sender<ListenerEvent>,
) -> Option<RegisteredObserver> {
    let ns_name = super::ns_string(name)?;
    let tx = tx.clone();
    let block = RcBlock::new(move |_note: *mut AnyObject| {
        let _ = tx.send(ListenerEvent::ResetPressed);
    });

    // SAFETY: `ns_name` is a valid `NSString` and `block` is registered on the selected Cocoa
    // notification center with a null queue (main-thread delivery).
    unsafe {
        let center: *mut AnyObject = match kind {
            NotificationCenterKind::Workspace => {
                let ws: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
                if ws.is_null() {
                    return None;
                }
                msg_send![ws, notificationCenter]
            }
            NotificationCenterKind::Distributed => {
                msg_send![class!(NSDistributedNotificationCenter), defaultCenter]
            }
        };
        if center.is_null() {
            return None;
        }
        let null_obj: *mut AnyObject = ptr::null_mut();
        let token: Option<Retained<AnyObject>> = msg_send![
            center,
            addObserverForName: &*ns_name,
            object: null_obj,
            queue: null_obj,
            usingBlock: &*block
        ];
        token.map(|token| RegisteredObserver { kind, token })
    }
}
