//! Pure-Rust mapping from macOS Carbon virtual keycodes (`kVK_*`) to [`PhysicalKey`].

use tact_core::{KeyAction, PhysicalKey};

/// Maps a macOS virtual `CGKeyCode` (`u16`) to a unified [`PhysicalKey`].
#[must_use]
pub const fn map_macos_keycode(keycode: u16) -> PhysicalKey {
    match keycode {
        0x00 => PhysicalKey::KeyA,
        0x01 => PhysicalKey::KeyS,
        0x02 => PhysicalKey::KeyD,
        0x03 => PhysicalKey::KeyF,
        0x04 => PhysicalKey::KeyH,
        0x05 => PhysicalKey::KeyG,
        0x06 => PhysicalKey::KeyZ,
        0x07 => PhysicalKey::KeyX,
        0x08 => PhysicalKey::KeyC,
        0x09 => PhysicalKey::KeyV,
        0x0B => PhysicalKey::KeyB,
        0x0C => PhysicalKey::KeyQ,
        0x0D => PhysicalKey::KeyW,
        0x0E => PhysicalKey::KeyE,
        0x0F => PhysicalKey::KeyR,
        0x10 => PhysicalKey::KeyY,
        0x11 => PhysicalKey::KeyT,
        0x12 => PhysicalKey::Digit1,
        0x13 => PhysicalKey::Digit2,
        0x14 => PhysicalKey::Digit3,
        0x15 => PhysicalKey::Digit4,
        0x16 => PhysicalKey::Digit6,
        0x17 => PhysicalKey::Digit5,
        0x18 => PhysicalKey::Equal,
        0x19 => PhysicalKey::Digit9,
        0x1A => PhysicalKey::Digit7,
        0x1B => PhysicalKey::Minus,
        0x1C => PhysicalKey::Digit8,
        0x1D => PhysicalKey::Digit0,
        0x1E => PhysicalKey::BracketRight,
        0x1F => PhysicalKey::KeyO,
        0x20 => PhysicalKey::KeyU,
        0x21 => PhysicalKey::BracketLeft,
        0x22 => PhysicalKey::KeyI,
        0x23 => PhysicalKey::KeyP,
        0x24 | 0x4C => PhysicalKey::Enter,
        0x25 => PhysicalKey::KeyL,
        0x26 => PhysicalKey::KeyJ,
        0x27 => PhysicalKey::Quote,
        0x28 => PhysicalKey::KeyK,
        0x29 => PhysicalKey::Semicolon,
        0x2A => PhysicalKey::Backslash,
        0x2B => PhysicalKey::Comma,
        0x2C => PhysicalKey::Slash,
        0x2D => PhysicalKey::KeyN,
        0x2E => PhysicalKey::KeyM,
        0x2F => PhysicalKey::Period,
        0x30 => PhysicalKey::Tab,
        0x31 => PhysicalKey::Space,
        0x32 => PhysicalKey::Backquote,
        0x33 => PhysicalKey::Backspace,
        0x35 => PhysicalKey::Escape,
        0x36 => PhysicalKey::MetaRight,
        0x37 => PhysicalKey::MetaLeft,
        0x38 => PhysicalKey::ShiftLeft,
        0x39 => PhysicalKey::CapsLock,
        0x3A => PhysicalKey::AltLeft,
        0x3B => PhysicalKey::ControlLeft,
        0x3C => PhysicalKey::ShiftRight,
        0x3D => PhysicalKey::AltRight,
        0x3E => PhysicalKey::ControlRight,
        0x60 => PhysicalKey::F5,
        0x61 => PhysicalKey::F6,
        0x62 => PhysicalKey::F7,
        0x63 => PhysicalKey::F3,
        0x64 => PhysicalKey::F8,
        0x65 => PhysicalKey::F9,
        0x67 => PhysicalKey::F11,
        0x6D => PhysicalKey::F10,
        0x6F => PhysicalKey::F12,
        0x73 => PhysicalKey::Home,
        0x74 => PhysicalKey::PageUp,
        0x75 => PhysicalKey::Delete,
        0x76 => PhysicalKey::F4,
        0x77 => PhysicalKey::End,
        0x78 => PhysicalKey::F2,
        0x79 => PhysicalKey::PageDown,
        0x7A => PhysicalKey::F1,
        0x7B => PhysicalKey::ArrowLeft,
        0x7C => PhysicalKey::ArrowRight,
        0x7D => PhysicalKey::ArrowDown,
        0x7E => PhysicalKey::ArrowUp,
        other => PhysicalKey::Unknown(other),
    }
}

/// Determines whether a `FlagsChanged` event represents pressing or releasing a modifier key.
#[must_use]
pub const fn modifier_action_from_flags(keycode: u16, flags: u64) -> Option<KeyAction> {
    let pressed = match keycode {
        // Left / Right Command (`MetaLeft` / `MetaRight`)
        0x37 => {
            (flags & 0x0000_0008) != 0 || ((flags & 0x0000_0018) == 0 && (flags & 0x0010_0000) != 0)
        }
        0x36 => {
            (flags & 0x0000_0010) != 0 || ((flags & 0x0000_0018) == 0 && (flags & 0x0010_0000) != 0)
        }
        // Left / Right Shift
        0x38 => {
            (flags & 0x0000_0002) != 0 || ((flags & 0x0000_0006) == 0 && (flags & 0x0002_0000) != 0)
        }
        0x3C => {
            (flags & 0x0000_0004) != 0 || ((flags & 0x0000_0006) == 0 && (flags & 0x0002_0000) != 0)
        }
        // Left / Right Option (`AltLeft` / `AltRight`)
        0x3A => {
            (flags & 0x0000_0020) != 0 || ((flags & 0x0000_0060) == 0 && (flags & 0x0008_0000) != 0)
        }
        0x3D => {
            (flags & 0x0000_0040) != 0 || ((flags & 0x0000_0060) == 0 && (flags & 0x0008_0000) != 0)
        }
        // Left / Right Control
        0x3B => {
            (flags & 0x0000_0001) != 0 || ((flags & 0x0000_2001) == 0 && (flags & 0x0004_0000) != 0)
        }
        0x3E => {
            (flags & 0x0000_2000) != 0 || ((flags & 0x0000_2001) == 0 && (flags & 0x0004_0000) != 0)
        }
        // CapsLock toggles AlphaShift flag (`0x0001_0000`)
        0x39 => (flags & 0x0001_0000) != 0,
        _ => return None,
    };

    Some(if pressed {
        KeyAction::Down
    } else {
        KeyAction::Up
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_core_keys_and_modifiers() {
        assert_eq!(map_macos_keycode(0x00), PhysicalKey::KeyA);
        assert_eq!(map_macos_keycode(0x31), PhysicalKey::Space);
        assert_eq!(map_macos_keycode(0x24), PhysicalKey::Enter);
        assert_eq!(map_macos_keycode(0x33), PhysicalKey::Backspace);
        assert_eq!(map_macos_keycode(0x38), PhysicalKey::ShiftLeft);
        assert_eq!(map_macos_keycode(0x7E), PhysicalKey::ArrowUp);
        assert_eq!(map_macos_keycode(0xFFFF), PhysicalKey::Unknown(0xFFFF));

        assert_eq!(
            modifier_action_from_flags(0x38, 0x0002_0002),
            Some(KeyAction::Down)
        );
        assert_eq!(
            modifier_action_from_flags(0x38, 0x0000_0000),
            Some(KeyAction::Up)
        );
    }
}
