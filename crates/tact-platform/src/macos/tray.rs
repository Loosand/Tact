//! macOS menu bar `NSStatusItem` tray host, Dock hiding, and popover `NSWindow` helpers.

#![allow(unsafe_code)]

use std::ffi::c_void;
use std::ptr;
use std::sync::mpsc::Sender;
use std::sync::{Mutex, OnceLock};

use objc2::encode::{Encode, Encoding};
use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyClass, AnyObject, Bool, ClassBuilder, Sel};
use objc2::{class, msg_send, sel};
use tact_core::{TrayAnchor, TrayEvent, TrayHost, TrayMenuLabels};

use super::ns_string;

#[repr(C)]
#[derive(Clone, Copy)]
struct NSRect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

// SAFETY: Matches 64-bit macOS `CGRect`/`NSRect` layout (`CGPoint` + `CGSize` of `f64`).
unsafe impl Encode for NSRect {
    const ENCODING: Encoding = Encoding::Struct(
        "CGRect",
        &[
            Encoding::Struct("CGPoint", &[Encoding::Double, Encoding::Double]),
            Encoding::Struct("CGSize", &[Encoding::Double, Encoding::Double]),
        ],
    );
}

type ActionCallback = Box<dyn Fn() + Send + Sync>;

struct TrayCallbackSlot {
    tx: Sender<TrayEvent>,
    wake: ActionCallback,
    status_item: usize,
    labels: TrayMenuLabels,
}

static TRAY_CALLBACK: OnceLock<Mutex<Option<TrayCallbackSlot>>> = OnceLock::new();

fn callback_slot() -> &'static Mutex<Option<TrayCallbackSlot>> {
    TRAY_CALLBACK.get_or_init(|| Mutex::new(None))
}

/// Switches `NSApplication` to `NSApplicationActivationPolicyAccessory` (no Dock icon).
pub fn set_accessory_activation_policy() {
    const ACCESSORY_POLICY: isize = 1;
    // SAFETY: Public `NSApplication` methods called on the main thread.
    unsafe {
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        if !app.is_null() {
            let current: isize = msg_send![app, activationPolicy];
            if current != ACCESSORY_POLICY {
                let _: Bool = msg_send![app, setActivationPolicy: ACCESSORY_POLICY];
            }
        }
    }
}

/// Activates the application so the borderless popover becomes key window and receives blur events.
pub fn activate_app() {
    // SAFETY: Public `NSApplication` activation methods called on the main thread.
    unsafe {
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        if app.is_null() {
            return;
        }
        let has_modern: Bool = msg_send![app, respondsToSelector: sel!(activate)];
        if has_modern.as_bool() {
            let _: () = msg_send![app, activate];
        } else {
            let _: () = msg_send![app, activateIgnoringOtherApps: Bool::YES];
        }
    }
}

/// Configures the `Tact` popover `NSWindow` to float above apps across all Spaces cleanly.
pub fn configure_popover_window() {
    const NS_STATUS_WINDOW_LEVEL: isize = 25;
    // CanJoinAllSpaces (1 << 0) | Transient (1 << 3) | IgnoresCycle (1 << 6)
    const COLLECTION_BEHAVIOR: usize = (1 << 0) | (1 << 3) | (1 << 6);

    // SAFETY: Iterates `[NSApp windows]` on the main thread and configures the `"Tact"` popover window.
    unsafe {
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        if app.is_null() {
            return;
        }
        let windows: *mut AnyObject = msg_send![app, windows];
        let Some(windows) = windows.as_ref() else {
            return;
        };
        let count: usize = msg_send![windows, count];
        for idx in 0..count {
            let win: *mut AnyObject = msg_send![windows, objectAtIndex: idx];
            let Some(win_ref) = win.as_ref() else {
                continue;
            };
            let title: *mut AnyObject = msg_send![win_ref, title];
            if title.is_null() {
                continue;
            }
            let utf8: *const std::ffi::c_char = msg_send![title, UTF8String];
            if utf8.is_null() {
                continue;
            }
            let title_str = std::ffi::CStr::from_ptr(utf8).to_string_lossy();
            if title_str == "Tact Popover" {
                let _: () = msg_send![win_ref, setLevel: NS_STATUS_WINDOW_LEVEL];
                let _: () = msg_send![win_ref, setCollectionBehavior: COLLECTION_BEHAVIOR];
                let _: () = msg_send![win_ref, setMovable: Bool::NO];
                let _: () = msg_send![win_ref, setHidesOnDeactivate: Bool::NO];
            }
        }
    }
}

/// macOS menu bar `NSStatusItem` tray host.
pub struct MacTrayHost {
    status_item: Retained<AnyObject>,
    _target: Retained<AnyObject>,
}

impl MacTrayHost {
    /// Installs the `NSStatusItem` on the main thread and wires click/menu events to `tx`.
    #[must_use]
    pub fn install(tx: Sender<TrayEvent>, wake: impl Fn() + Send + Sync + 'static) -> Option<Self> {
        let target_cls = target_class()?;
        // SAFETY: Installs the status item on the main thread via public AppKit `NSStatusBar`,
        // `NSStatusItem`, `NSStatusBarButton`, and `NSImage` APIs.
        unsafe {
            let bar: *mut AnyObject = msg_send![class!(NSStatusBar), systemStatusBar];
            if bar.is_null() {
                return None;
            }
            // NSVariableStatusItemLength = -1.0
            let raw_item: *mut AnyObject = msg_send![bar, statusItemWithLength: -1.0_f64];
            let status_item = Retained::retain(raw_item)?;

            let target: Retained<AnyObject> = msg_send![target_cls, new];
            if let Ok(mut guard) = callback_slot().lock() {
                *guard = Some(TrayCallbackSlot {
                    tx,
                    wake: Box::new(wake),
                    status_item: Retained::as_ptr(&status_item) as usize,
                    labels: TrayMenuLabels::default(),
                });
            }

            let button: *mut AnyObject = msg_send![&*status_item, button];
            if let Some(button_ref) = button.as_ref() {
                configure_button_image(button_ref, true);
                // NSEventMaskLeftMouseUp (1 << 2) | NSEventMaskRightMouseUp (1 << 4)
                let mask: usize = (1 << 2) | (1 << 4);
                let _: isize = msg_send![button_ref, sendActionOn: mask];
                let _: () = msg_send![button_ref, setTarget: &*target];
                let _: () = msg_send![button_ref, setAction: sel!(onStatusClick:)];
            }

            Some(Self {
                status_item,
                _target: target,
            })
        }
    }
}

impl TrayHost for MacTrayHost {
    fn set_active(&mut self, active: bool) {
        // SAFETY: Updates `NSStatusBarButton.appearsDisabled` on the main thread.
        unsafe {
            let button: *mut AnyObject = msg_send![&*self.status_item, button];
            if let Some(button_ref) = button.as_ref() {
                let _: () = msg_send![button_ref, setAppearsDisabled: Bool::new(!active)];
            }
        }
    }

    fn set_menu_labels(&mut self, labels: TrayMenuLabels) {
        if let Ok(mut guard) = callback_slot().lock()
            && let Some(slot) = guard.as_mut()
        {
            slot.labels = labels;
        }
    }
}

impl Drop for MacTrayHost {
    fn drop(&mut self) {
        if let Ok(mut guard) = callback_slot().lock() {
            *guard = None;
        }
        // SAFETY: Removes our retained `NSStatusItem` from `NSStatusBar`.
        unsafe {
            let bar: *mut AnyObject = msg_send![class!(NSStatusBar), systemStatusBar];
            if !bar.is_null() {
                let _: () = msg_send![bar, removeStatusItem: &*self.status_item];
            }
        }
    }
}

unsafe fn configure_button_image(button: &AnyObject, active: bool) {
    let symbol_name = if active {
        "keyboard"
    } else {
        "keyboard.badge.ellipsis"
    };
    let Some(name) = ns_string(symbol_name) else {
        return;
    };
    let desc = ns_string("Tact");
    let desc_ptr = desc.as_deref().map_or(ptr::null(), ptr::from_ref);
    // SAFETY: Calls `NSImage.imageWithSystemSymbolName:accessibilityDescription:` (macOS 11+).
    unsafe {
        let has_symbol: Bool = msg_send![
            class!(NSImage),
            respondsToSelector: sel!(imageWithSystemSymbolName:accessibilityDescription:)
        ];
        if has_symbol.as_bool() {
            let img: *mut AnyObject = msg_send![
                class!(NSImage),
                imageWithSystemSymbolName: &*name,
                accessibilityDescription: desc_ptr
            ];
            if let Some(img_ref) = img.as_ref() {
                let _: () = msg_send![img_ref, setTemplate: Bool::YES];
                let _: () = msg_send![button, setImage: img_ref];
                let _: () = msg_send![button, setAppearsDisabled: Bool::new(!active)];
                return;
            }
        }
        if let Some(title) = ns_string("Tact") {
            let _: () = msg_send![button, setTitle: &*title];
        }
    }
}

fn target_class() -> Option<&'static AnyClass> {
    static CLASS: OnceLock<Option<&'static AnyClass>> = OnceLock::new();
    *CLASS.get_or_init(|| {
        let mut builder = ClassBuilder::new(c"TactStatusTarget", class!(NSObject))?;
        type ActionFn = extern "C-unwind" fn(*mut AnyObject, Sel, *mut AnyObject);
        // SAFETY: Selector signatures return void and take `(self, _cmd, sender)`.
        unsafe {
            builder.add_method(sel!(onStatusClick:), on_status_click as ActionFn);
            builder.add_method(sel!(onMenuOpenPanel:), on_menu_open_panel as ActionFn);
            builder.add_method(sel!(onMenuToggle:), on_menu_toggle as ActionFn);
            builder.add_method(sel!(onMenuQuit:), on_menu_quit as ActionFn);
        }
        Some(builder.register())
    })
}

extern "C-unwind" fn on_status_click(target: *mut AnyObject, _cmd: Sel, sender: *mut AnyObject) {
    // SAFETY: Called by AppKit on the main thread when the status bar button is clicked.
    let is_right_click = unsafe {
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        if app.is_null() {
            false
        } else {
            let ev: *mut AnyObject = msg_send![app, currentEvent];
            if let Some(ev_ref) = ev.as_ref() {
                // NSEventTypeRightMouseUp = 4, NSEventTypeRightMouseDown = 3
                let ty: usize = msg_send![ev_ref, type];
                ty == 4 || ty == 3
            } else {
                false
            }
        }
    };

    if is_right_click {
        // SAFETY: Main thread; shows context menu anchored to the status item.
        unsafe { show_context_menu(target) };
        return;
    }

    // SAFETY: `sender` is passed by AppKit on the main thread from the status bar button action.
    let anchor = unsafe { status_anchor(sender) }.unwrap_or(TrayAnchor {
        x: 1200.0,
        y: 24.0,
        width: 28.0,
        height: 22.0,
    });
    emit_tray_event(TrayEvent::TogglePopover(anchor));
}

extern "C-unwind" fn on_menu_open_panel(
    _target: *mut AnyObject,
    _cmd: Sel,
    _sender: *mut AnyObject,
) {
    emit_tray_event(TrayEvent::OpenPanel);
}

extern "C-unwind" fn on_menu_toggle(_target: *mut AnyObject, _cmd: Sel, _sender: *mut AnyObject) {
    emit_tray_event(TrayEvent::ToggleEnabled);
}

extern "C-unwind" fn on_menu_quit(_target: *mut AnyObject, _cmd: Sel, _sender: *mut AnyObject) {
    emit_tray_event(TrayEvent::Quit);
}

fn emit_tray_event(event: TrayEvent) {
    if let Ok(guard) = callback_slot().lock()
        && let Some(slot) = guard.as_ref()
    {
        let _ = slot.tx.send(event);
        (slot.wake)();
    }
}

unsafe fn add_menu_item(menu: &AnyObject, title: &str, action: Sel, target: *mut AnyObject) {
    let Some(ns_title) = ns_string(title) else {
        return;
    };
    let Some(empty) = ns_string("") else {
        return;
    };
    // SAFETY: Caller guarantees main thread, valid `menu`, `target`, and `action` selector.
    unsafe {
        let item: Allocated<AnyObject> = msg_send![class!(NSMenuItem), alloc];
        let item: Option<Retained<AnyObject>> = msg_send![
            item,
            initWithTitle: &*ns_title,
            action: action,
            keyEquivalent: &*empty
        ];
        if let Some(item) = item {
            let _: () = msg_send![&*item, setTarget: target];
            let _: () = msg_send![menu, addItem: &*item];
        }
    }
}

unsafe fn show_context_menu(target: *mut AnyObject) {
    let (status_item_ptr, labels) = callback_slot()
        .lock()
        .ok()
        .and_then(|g| {
            g.as_ref()
                .map(|s| (s.status_item as *mut AnyObject, s.labels.clone()))
        })
        .unwrap_or_else(|| (ptr::null_mut(), TrayMenuLabels::default()));
    if status_item_ptr.is_null() {
        return;
    }

    // SAFETY: Creates a transient `NSMenu` with items targeting `target` and pops it via
    // `popUpStatusItemMenu:` on the main thread.
    unsafe {
        let menu: Retained<AnyObject> = msg_send![class!(NSMenu), new];
        add_menu_item(&menu, &labels.open_panel, sel!(onMenuOpenPanel:), target);
        add_menu_item(&menu, &labels.toggle_mute, sel!(onMenuToggle:), target);
        let sep: *mut AnyObject = msg_send![class!(NSMenuItem), separatorItem];
        if !sep.is_null() {
            let _: () = msg_send![&*menu, addItem: sep];
        }
        add_menu_item(&menu, &labels.quit, sel!(onMenuQuit:), target);
        let _: () = msg_send![status_item_ptr, popUpStatusItemMenu: &*menu];
    }
}

unsafe fn status_anchor(sender: *mut AnyObject) -> Option<TrayAnchor> {
    if sender.is_null() {
        return None;
    }
    // SAFETY: Reads `sender.window.frame` and primary `NSScreen.screens[0].frame` on main thread.
    unsafe {
        let win: *mut AnyObject = msg_send![sender, window];
        let win_ref = win.as_ref()?;
        let frame: NSRect = msg_send![win_ref, frame];
        let screens: *mut AnyObject = msg_send![class!(NSScreen), screens];
        let screens_ref = screens.as_ref()?;
        let count: usize = msg_send![screens_ref, count];
        if count == 0 {
            return None;
        }
        let primary: *mut AnyObject = msg_send![screens_ref, objectAtIndex: 0_usize];
        let primary_ref = primary.as_ref()?;
        let primary_frame: NSRect = msg_send![primary_ref, frame];
        let top_y = primary_frame.h - (frame.y + frame.h);
        Some(TrayAnchor {
            x: frame.x as f32,
            y: top_y as f32,
            width: frame.w as f32,
            height: frame.h as f32,
        })
    }
}

#[allow(dead_code)]
fn _unused_c_void_marker(_: *const c_void) {}
