//! Unified physical keyboard keycodes, spatial panning, and Mechvibes code mapping.

/// Whether a physical key was pressed down or released.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyAction {
    /// Physical key pressed down.
    Down,
    /// Physical key released.
    Up,
}

/// Physical key event emitted by a platform [`crate::KeyListener`].
///
/// Only hardware key identity, press/release action, and repeat status are
/// represented; Tact never reads or stores translated characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KeyEvent {
    /// Unified physical key location.
    pub key: PhysicalKey,
    /// Press or release.
    pub action: KeyAction,
    /// Whether this event is an OS auto-repeat while held.
    pub is_repeat: bool,
}

/// Physical key size/cavity class used for acoustic resonance weighting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeySizeClass {
    /// Standard 1u alphanumeric / symbol key.
    Standard,
    /// Spacebar (deepest stabilizer cavity resonance).
    Space,
    /// Enter / Return key (medium-large stabilizer resonance).
    Enter,
    /// Backspace / Delete key (medium-large stabilizer resonance).
    Backspace,
    /// Shift, Control, Alt, Meta, Tab, `CapsLock`.
    Modifier,
}

/// Unified physical keyboard location independent of OS or input method layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PhysicalKey {
    /// `Escape` key.
    Escape,
    /// `Backquote` (`~`) key.
    Backquote,
    /// `Tab` key.
    Tab,
    /// `CapsLock` key.
    CapsLock,
    /// Left `Shift` key.
    ShiftLeft,
    /// Right `Shift` key.
    ShiftRight,
    /// Left `Control` key.
    ControlLeft,
    /// Right `Control` key.
    ControlRight,
    /// Left `Alt` / `Option` key.
    AltLeft,
    /// Right `Alt` / `Option` key.
    AltRight,
    /// Left `Super` / `Command` key.
    MetaLeft,
    /// Right `Super` / `Command` key.
    MetaRight,
    /// `Space` bar.
    Space,
    /// `Enter` / `Return` key.
    Enter,
    /// `Backspace` (macOS `Delete`) key.
    Backspace,
    /// Forward `Delete` key.
    Delete,
    /// `Up` arrow key.
    ArrowUp,
    /// `Down` arrow key.
    ArrowDown,
    /// `Left` arrow key.
    ArrowLeft,
    /// `Right` arrow key.
    ArrowRight,
    /// `Home` key.
    Home,
    /// `End` key.
    End,
    /// `PageUp` key.
    PageUp,
    /// `PageDown` key.
    PageDown,
    /// `F1` function key.
    F1,
    /// `F2` function key.
    F2,
    /// `F3` function key.
    F3,
    /// `F4` function key.
    F4,
    /// `F5` function key.
    F5,
    /// `F6` function key.
    F6,
    /// `F7` function key.
    F7,
    /// `F8` function key.
    F8,
    /// `F9` function key.
    F9,
    /// `F10` function key.
    F10,
    /// `F11` function key.
    F11,
    /// `F12` function key.
    F12,
    /// `0` key.
    Digit0,
    /// `1` key.
    Digit1,
    /// `2` key.
    Digit2,
    /// `3` key.
    Digit3,
    /// `4` key.
    Digit4,
    /// `5` key.
    Digit5,
    /// `6` key.
    Digit6,
    /// `7` key.
    Digit7,
    /// `8` key.
    Digit8,
    /// `9` key.
    Digit9,
    /// `-` key.
    Minus,
    /// `=` key.
    Equal,
    /// `[` key.
    BracketLeft,
    /// `]` key.
    BracketRight,
    /// `\` key.
    Backslash,
    /// `;` key.
    Semicolon,
    /// `'` key.
    Quote,
    /// `,` key.
    Comma,
    /// `.` key.
    Period,
    /// `/` key.
    Slash,
    /// `A` key.
    KeyA,
    /// `B` key.
    KeyB,
    /// `C` key.
    KeyC,
    /// `D` key.
    KeyD,
    /// `E` key.
    KeyE,
    /// `F` key.
    KeyF,
    /// `G` key.
    KeyG,
    /// `H` key.
    KeyH,
    /// `I` key.
    KeyI,
    /// `J` key.
    KeyJ,
    /// `K` key.
    KeyK,
    /// `L` key.
    KeyL,
    /// `M` key.
    KeyM,
    /// `N` key.
    KeyN,
    /// `O` key.
    KeyO,
    /// `P` key.
    KeyP,
    /// `Q` key.
    KeyQ,
    /// `R` key.
    KeyR,
    /// `S` key.
    KeyS,
    /// `T` key.
    KeyT,
    /// `U` key.
    KeyU,
    /// `V` key.
    KeyV,
    /// `W` key.
    KeyW,
    /// `X` key.
    KeyX,
    /// `Y` key.
    KeyY,
    /// `Z` key.
    KeyZ,
    /// Unmapped platform hardware keycode.
    Unknown(u16),
}

impl PhysicalKey {
    /// Returns the acoustic cavity size class of this key.
    #[must_use]
    pub const fn size_class(self) -> KeySizeClass {
        match self {
            Self::Space => KeySizeClass::Space,
            Self::Enter => KeySizeClass::Enter,
            Self::Backspace => KeySizeClass::Backspace,
            Self::Tab
            | Self::CapsLock
            | Self::ShiftLeft
            | Self::ShiftRight
            | Self::ControlLeft
            | Self::ControlRight
            | Self::AltLeft
            | Self::AltRight
            | Self::MetaLeft
            | Self::MetaRight => KeySizeClass::Modifier,
            _ => KeySizeClass::Standard,
        }
    }

    /// Maps the standard QWERTY physical horizontal column to stereo panning (`-0.25..=0.25`).
    #[must_use]
    pub const fn panning(self) -> f32 {
        match self {
            Self::Escape
            | Self::Backquote
            | Self::Tab
            | Self::CapsLock
            | Self::ShiftLeft
            | Self::ControlLeft
            | Self::MetaLeft
            | Self::F1
            | Self::Digit1
            | Self::KeyQ
            | Self::KeyA
            | Self::KeyZ => -0.25,
            Self::F2 | Self::Digit2 | Self::KeyW | Self::KeyS | Self::KeyX | Self::AltLeft => -0.18,
            Self::F3 | Self::Digit3 | Self::KeyE | Self::KeyD | Self::KeyC => -0.12,
            Self::F4
            | Self::F5
            | Self::Digit4
            | Self::Digit5
            | Self::KeyR
            | Self::KeyT
            | Self::KeyF
            | Self::KeyV => -0.06,
            Self::F6
            | Self::Digit6
            | Self::KeyY
            | Self::KeyG
            | Self::KeyH
            | Self::KeyB
            | Self::KeyN
            | Self::Space => 0.0,
            Self::F7
            | Self::F8
            | Self::Digit7
            | Self::Digit8
            | Self::KeyU
            | Self::KeyJ
            | Self::KeyM
            | Self::Comma => 0.08,
            Self::F9
            | Self::F10
            | Self::Digit9
            | Self::KeyI
            | Self::KeyO
            | Self::KeyK
            | Self::KeyL
            | Self::Period
            | Self::Slash
            | Self::AltRight => 0.16,
            Self::F11
            | Self::F12
            | Self::Digit0
            | Self::Minus
            | Self::Equal
            | Self::Backspace
            | Self::KeyP
            | Self::BracketLeft
            | Self::BracketRight
            | Self::Backslash
            | Self::Semicolon
            | Self::Quote
            | Self::Enter
            | Self::ShiftRight
            | Self::ControlRight
            | Self::MetaRight
            | Self::ArrowLeft
            | Self::ArrowDown
            | Self::ArrowUp
            | Self::ArrowRight
            | Self::Delete
            | Self::Home
            | Self::End
            | Self::PageUp
            | Self::PageDown => 0.25,
            Self::Unknown(_) => 0.0,
        }
    }

    /// Returns a deterministic hash used for variant selection on fallback pools.
    #[must_use]
    pub const fn variant_seed(self) -> usize {
        match self {
            Self::Escape => 1,
            Self::Backquote => 2,
            Self::Tab => 3,
            Self::CapsLock => 4,
            Self::ShiftLeft => 5,
            Self::ShiftRight => 6,
            Self::ControlLeft => 7,
            Self::ControlRight => 8,
            Self::AltLeft => 9,
            Self::AltRight => 10,
            Self::MetaLeft => 11,
            Self::MetaRight => 12,
            Self::Space => 13,
            Self::Enter => 14,
            Self::Backspace => 15,
            Self::Delete => 16,
            Self::ArrowUp => 17,
            Self::ArrowDown => 18,
            Self::ArrowLeft => 19,
            Self::ArrowRight => 20,
            Self::Home => 21,
            Self::End => 22,
            Self::PageUp => 23,
            Self::PageDown => 24,
            Self::F1 => 25,
            Self::F2 => 26,
            Self::F3 => 27,
            Self::F4 => 28,
            Self::F5 => 29,
            Self::F6 => 30,
            Self::F7 => 31,
            Self::F8 => 32,
            Self::F9 => 33,
            Self::F10 => 34,
            Self::F11 => 35,
            Self::F12 => 36,
            Self::Digit0 => 37,
            Self::Digit1 => 38,
            Self::Digit2 => 39,
            Self::Digit3 => 40,
            Self::Digit4 => 41,
            Self::Digit5 => 42,
            Self::Digit6 => 43,
            Self::Digit7 => 44,
            Self::Digit8 => 45,
            Self::Digit9 => 46,
            Self::Minus => 47,
            Self::Equal => 48,
            Self::BracketLeft => 49,
            Self::BracketRight => 50,
            Self::Backslash => 51,
            Self::Semicolon => 52,
            Self::Quote => 53,
            Self::Comma => 54,
            Self::Period => 55,
            Self::Slash => 56,
            Self::KeyA => 57,
            Self::KeyB => 58,
            Self::KeyC => 59,
            Self::KeyD => 60,
            Self::KeyE => 61,
            Self::KeyF => 62,
            Self::KeyG => 63,
            Self::KeyH => 64,
            Self::KeyI => 65,
            Self::KeyJ => 66,
            Self::KeyK => 67,
            Self::KeyL => 68,
            Self::KeyM => 69,
            Self::KeyN => 70,
            Self::KeyO => 71,
            Self::KeyP => 72,
            Self::KeyQ => 73,
            Self::KeyR => 74,
            Self::KeyS => 75,
            Self::KeyT => 76,
            Self::KeyU => 77,
            Self::KeyV => 78,
            Self::KeyW => 79,
            Self::KeyX => 80,
            Self::KeyY => 81,
            Self::KeyZ => 82,
            Self::Unknown(code) => 100 + code as usize,
        }
    }

    /// Returns the Mechvibes V1 numeric scancode string key, if mapped.
    #[must_use]
    pub const fn v1_scancode(self) -> Option<u32> {
        Some(match self {
            Self::Escape => 1,
            Self::Digit1 => 2,
            Self::Digit2 => 3,
            Self::Digit3 => 4,
            Self::Digit4 => 5,
            Self::Digit5 => 6,
            Self::Digit6 => 7,
            Self::Digit7 => 8,
            Self::Digit8 => 9,
            Self::Digit9 => 10,
            Self::Digit0 => 11,
            Self::Minus => 12,
            Self::Equal => 13,
            Self::Backspace => 14,
            Self::Tab => 15,
            Self::KeyQ => 16,
            Self::KeyW => 17,
            Self::KeyE => 18,
            Self::KeyR => 19,
            Self::KeyT => 20,
            Self::KeyY => 21,
            Self::KeyU => 22,
            Self::KeyI => 23,
            Self::KeyO => 24,
            Self::KeyP => 25,
            Self::BracketLeft => 26,
            Self::BracketRight => 27,
            Self::Enter => 28,
            Self::ControlLeft => 29,
            Self::KeyA => 30,
            Self::KeyS => 31,
            Self::KeyD => 32,
            Self::KeyF => 33,
            Self::KeyG => 34,
            Self::KeyH => 35,
            Self::KeyJ => 36,
            Self::KeyK => 37,
            Self::KeyL => 38,
            Self::Semicolon => 39,
            Self::Quote => 40,
            Self::Backquote => 41,
            Self::ShiftLeft => 42,
            Self::Backslash => 43,
            Self::KeyZ => 44,
            Self::KeyX => 45,
            Self::KeyC => 46,
            Self::KeyV => 47,
            Self::KeyB => 48,
            Self::KeyN => 49,
            Self::KeyM => 50,
            Self::Comma => 51,
            Self::Period => 52,
            Self::Slash => 53,
            Self::ShiftRight => 54,
            Self::AltLeft => 56,
            Self::Space => 57,
            Self::CapsLock => 58,
            Self::F1 => 59,
            Self::F2 => 60,
            Self::F3 => 61,
            Self::F4 => 62,
            Self::F5 => 63,
            Self::F6 => 64,
            Self::F7 => 65,
            Self::F8 => 66,
            Self::F9 => 67,
            Self::F10 => 68,
            Self::F11 => 87,
            Self::F12 => 88,
            Self::ControlRight => 3613,
            Self::AltRight => 3640,
            Self::MetaLeft => 3675,
            Self::MetaRight => 3676,
            Self::ArrowUp => 57416,
            Self::ArrowLeft => 57419,
            Self::ArrowRight => 57421,
            Self::ArrowDown => 57424,
            Self::Delete => 57427,
            _ => return None,
        })
    }

    /// Returns the Mechvibes V2 key name, if mapped.
    #[must_use]
    pub const fn v2_key_name(self) -> Option<&'static str> {
        Some(match self {
            Self::Escape => "Escape",
            Self::Backquote => "Backquote",
            Self::Tab => "Tab",
            Self::CapsLock => "CapsLock",
            Self::ShiftLeft => "ShiftLeft",
            Self::ShiftRight => "ShiftRight",
            Self::ControlLeft => "ControlLeft",
            Self::ControlRight => "ControlRight",
            Self::AltLeft => "AltLeft",
            Self::AltRight => "AltRight",
            Self::MetaLeft => "MetaLeft",
            Self::MetaRight => "MetaRight",
            Self::Space => "Space",
            Self::Enter => "Enter",
            Self::Backspace => "Backspace",
            Self::Delete => "Delete",
            Self::ArrowUp => "ArrowUp",
            Self::ArrowDown => "ArrowDown",
            Self::ArrowLeft => "ArrowLeft",
            Self::ArrowRight => "ArrowRight",
            Self::Home => "Home",
            Self::End => "End",
            Self::PageUp => "PageUp",
            Self::PageDown => "PageDown",
            Self::F1 => "F1",
            Self::F2 => "F2",
            Self::F3 => "F3",
            Self::F4 => "F4",
            Self::F5 => "F5",
            Self::F6 => "F6",
            Self::F7 => "F7",
            Self::F8 => "F8",
            Self::F9 => "F9",
            Self::F10 => "F10",
            Self::F11 => "F11",
            Self::F12 => "F12",
            Self::Digit0 => "Digit0",
            Self::Digit1 => "Digit1",
            Self::Digit2 => "Digit2",
            Self::Digit3 => "Digit3",
            Self::Digit4 => "Digit4",
            Self::Digit5 => "Digit5",
            Self::Digit6 => "Digit6",
            Self::Digit7 => "Digit7",
            Self::Digit8 => "Digit8",
            Self::Digit9 => "Digit9",
            Self::Minus => "Minus",
            Self::Equal => "Equal",
            Self::BracketLeft => "BracketLeft",
            Self::BracketRight => "BracketRight",
            Self::Backslash => "Backslash",
            Self::Semicolon => "Semicolon",
            Self::Quote => "Quote",
            Self::Comma => "Comma",
            Self::Period => "Period",
            Self::Slash => "Slash",
            Self::KeyA => "KeyA",
            Self::KeyB => "KeyB",
            Self::KeyC => "KeyC",
            Self::KeyD => "KeyD",
            Self::KeyE => "KeyE",
            Self::KeyF => "KeyF",
            Self::KeyG => "KeyG",
            Self::KeyH => "KeyH",
            Self::KeyI => "KeyI",
            Self::KeyJ => "KeyJ",
            Self::KeyK => "KeyK",
            Self::KeyL => "KeyL",
            Self::KeyM => "KeyM",
            Self::KeyN => "KeyN",
            Self::KeyO => "KeyO",
            Self::KeyP => "KeyP",
            Self::KeyQ => "KeyQ",
            Self::KeyR => "KeyR",
            Self::KeyS => "KeyS",
            Self::KeyT => "KeyT",
            Self::KeyU => "KeyU",
            Self::KeyV => "KeyV",
            Self::KeyW => "KeyW",
            Self::KeyX => "KeyX",
            Self::KeyY => "KeyY",
            Self::KeyZ => "KeyZ",
            Self::Unknown(_) => return None,
        })
    }

    /// Maps a DOM `KeyboardEvent.code` string into a unified [`PhysicalKey`].
    #[must_use]
    pub fn from_web_code(code: &str) -> Option<Self> {
        Some(match code {
            "Escape" => Self::Escape,
            "Backquote" => Self::Backquote,
            "Tab" => Self::Tab,
            "CapsLock" => Self::CapsLock,
            "ShiftLeft" => Self::ShiftLeft,
            "ShiftRight" => Self::ShiftRight,
            "ControlLeft" => Self::ControlLeft,
            "ControlRight" => Self::ControlRight,
            "AltLeft" => Self::AltLeft,
            "AltRight" => Self::AltRight,
            "MetaLeft" => Self::MetaLeft,
            "MetaRight" => Self::MetaRight,
            "Space" => Self::Space,
            "Enter" | "NumpadEnter" => Self::Enter,
            "Backspace" => Self::Backspace,
            "Delete" => Self::Delete,
            "ArrowUp" => Self::ArrowUp,
            "ArrowDown" => Self::ArrowDown,
            "ArrowLeft" => Self::ArrowLeft,
            "ArrowRight" => Self::ArrowRight,
            "Home" => Self::Home,
            "End" => Self::End,
            "PageUp" => Self::PageUp,
            "PageDown" => Self::PageDown,
            "F1" => Self::F1,
            "F2" => Self::F2,
            "F3" => Self::F3,
            "F4" => Self::F4,
            "F5" => Self::F5,
            "F6" => Self::F6,
            "F7" => Self::F7,
            "F8" => Self::F8,
            "F9" => Self::F9,
            "F10" => Self::F10,
            "F11" => Self::F11,
            "F12" => Self::F12,
            "Digit0" => Self::Digit0,
            "Digit1" => Self::Digit1,
            "Digit2" => Self::Digit2,
            "Digit3" => Self::Digit3,
            "Digit4" => Self::Digit4,
            "Digit5" => Self::Digit5,
            "Digit6" => Self::Digit6,
            "Digit7" => Self::Digit7,
            "Digit8" => Self::Digit8,
            "Digit9" => Self::Digit9,
            "Minus" => Self::Minus,
            "Equal" => Self::Equal,
            "BracketLeft" => Self::BracketLeft,
            "BracketRight" => Self::BracketRight,
            "Backslash" => Self::Backslash,
            "Semicolon" => Self::Semicolon,
            "Quote" => Self::Quote,
            "Comma" => Self::Comma,
            "Period" => Self::Period,
            "Slash" => Self::Slash,
            "KeyA" => Self::KeyA,
            "KeyB" => Self::KeyB,
            "KeyC" => Self::KeyC,
            "KeyD" => Self::KeyD,
            "KeyE" => Self::KeyE,
            "KeyF" => Self::KeyF,
            "KeyG" => Self::KeyG,
            "KeyH" => Self::KeyH,
            "KeyI" => Self::KeyI,
            "KeyJ" => Self::KeyJ,
            "KeyK" => Self::KeyK,
            "KeyL" => Self::KeyL,
            "KeyM" => Self::KeyM,
            "KeyN" => Self::KeyN,
            "KeyO" => Self::KeyO,
            "KeyP" => Self::KeyP,
            "KeyQ" => Self::KeyQ,
            "KeyR" => Self::KeyR,
            "KeyS" => Self::KeyS,
            "KeyT" => Self::KeyT,
            "KeyU" => Self::KeyU,
            "KeyV" => Self::KeyV,
            "KeyW" => Self::KeyW,
            "KeyX" => Self::KeyX,
            "KeyY" => Self::KeyY,
            "KeyZ" => Self::KeyZ,
            _ => return None,
        })
    }

    /// Returns the DOM `KeyboardEvent.code` string for this [`PhysicalKey`].
    #[must_use]
    pub const fn web_code(self) -> &'static str {
        match self.v2_key_name() {
            Some(name) => name,
            None => "Unknown",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panning_orders_left_center_right() {
        let left = PhysicalKey::KeyQ.panning();
        let center = PhysicalKey::Space.panning();
        let right = PhysicalKey::KeyP.panning();
        assert!(left < center);
        assert!(center < right);
        assert!((-0.25..=0.25).contains(&left));
        assert!((-0.25..=0.25).contains(&right));
    }

    #[test]
    fn mechvibes_codes_cover_common_keys() {
        assert_eq!(PhysicalKey::KeyA.v1_scancode(), Some(30));
        assert_eq!(PhysicalKey::Space.v1_scancode(), Some(57));
        assert_eq!(PhysicalKey::Space.v2_key_name(), Some("Space"));
        assert_eq!(PhysicalKey::Unknown(999).v2_key_name(), None);
    }

    #[test]
    fn web_code_round_trips() {
        for key in [
            PhysicalKey::Escape,
            PhysicalKey::KeyA,
            PhysicalKey::KeyZ,
            PhysicalKey::Digit5,
            PhysicalKey::Space,
            PhysicalKey::Enter,
            PhysicalKey::ShiftLeft,
            PhysicalKey::ArrowRight,
        ] {
            let code = key.web_code();
            assert_eq!(PhysicalKey::from_web_code(code), Some(key));
        }
        assert_eq!(
            PhysicalKey::from_web_code("NumpadEnter"),
            Some(PhysicalKey::Enter)
        );
        assert_eq!(PhysicalKey::Unknown(42).web_code(), "Unknown");
        assert_eq!(PhysicalKey::from_web_code("NonExistentKey"), None);
    }
}
