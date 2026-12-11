//! Live 65% vector mechanical keyboard visualizer rendered on `cpui::Ui::canvas`.

use std::collections::{HashMap, HashSet, VecDeque};
use std::time::{Duration, Instant};

use cpui::{CursorIcon, Rect, Sizing, Ui};
use tact_core::{KeyAction, PhysicalKey};

const TOTAL_UNITS_X: f32 = 16.0;
const TOTAL_ROWS: usize = 5;
const GLOW_DECAY: Duration = Duration::from_millis(190);
const WPM_WINDOW: Duration = Duration::from_secs(10);
const CANVAS_HEIGHT: f32 = 98.0;
const CHASSIS_PAD: f32 = 5.0;
const KEY_GAP: f32 = 2.0;

/// Single keycap geometry in normalized keyboard units (`1u = standard alphanumeric key`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeyCap {
    /// Unified physical key identity.
    pub key: PhysicalKey,
    /// Row index (`0..=4`).
    pub row: u8,
    /// Left offset in `1u` units (`0.0..16.0`).
    pub col_u: f32,
    /// Key width in `1u` units.
    pub width_u: f32,
    /// Whether this key has a homing bar (`F` / `J`) or is a modifier/accent key.
    pub accent_cap: bool,
}

/// Complete 5-row ANSI 65% keyboard layout (`16.0u` wide).
pub const LAYOUT_65: &[KeyCap] = &[
    // Row 0 (16.0u)
    KeyCap {
        key: PhysicalKey::Escape,
        row: 0,
        col_u: 0.0,
        width_u: 1.0,
        accent_cap: true,
    },
    KeyCap {
        key: PhysicalKey::Digit1,
        row: 0,
        col_u: 1.0,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::Digit2,
        row: 0,
        col_u: 2.0,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::Digit3,
        row: 0,
        col_u: 3.0,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::Digit4,
        row: 0,
        col_u: 4.0,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::Digit5,
        row: 0,
        col_u: 5.0,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::Digit6,
        row: 0,
        col_u: 6.0,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::Digit7,
        row: 0,
        col_u: 7.0,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::Digit8,
        row: 0,
        col_u: 8.0,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::Digit9,
        row: 0,
        col_u: 9.0,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::Digit0,
        row: 0,
        col_u: 10.0,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::Minus,
        row: 0,
        col_u: 11.0,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::Equal,
        row: 0,
        col_u: 12.0,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::Backspace,
        row: 0,
        col_u: 13.0,
        width_u: 2.0,
        accent_cap: true,
    },
    KeyCap {
        key: PhysicalKey::Delete,
        row: 0,
        col_u: 15.0,
        width_u: 1.0,
        accent_cap: true,
    },
    // Row 1 (16.0u)
    KeyCap {
        key: PhysicalKey::Tab,
        row: 1,
        col_u: 0.0,
        width_u: 1.5,
        accent_cap: true,
    },
    KeyCap {
        key: PhysicalKey::KeyQ,
        row: 1,
        col_u: 1.5,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::KeyW,
        row: 1,
        col_u: 2.5,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::KeyE,
        row: 1,
        col_u: 3.5,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::KeyR,
        row: 1,
        col_u: 4.5,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::KeyT,
        row: 1,
        col_u: 5.5,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::KeyY,
        row: 1,
        col_u: 6.5,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::KeyU,
        row: 1,
        col_u: 7.5,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::KeyI,
        row: 1,
        col_u: 8.5,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::KeyO,
        row: 1,
        col_u: 9.5,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::KeyP,
        row: 1,
        col_u: 10.5,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::BracketLeft,
        row: 1,
        col_u: 11.5,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::BracketRight,
        row: 1,
        col_u: 12.5,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::Backslash,
        row: 1,
        col_u: 13.5,
        width_u: 1.5,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::PageUp,
        row: 1,
        col_u: 15.0,
        width_u: 1.0,
        accent_cap: true,
    },
    // Row 2 (16.0u)
    KeyCap {
        key: PhysicalKey::CapsLock,
        row: 2,
        col_u: 0.0,
        width_u: 1.75,
        accent_cap: true,
    },
    KeyCap {
        key: PhysicalKey::KeyA,
        row: 2,
        col_u: 1.75,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::KeyS,
        row: 2,
        col_u: 2.75,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::KeyD,
        row: 2,
        col_u: 3.75,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::KeyF,
        row: 2,
        col_u: 4.75,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::KeyG,
        row: 2,
        col_u: 5.75,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::KeyH,
        row: 2,
        col_u: 6.75,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::KeyJ,
        row: 2,
        col_u: 7.75,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::KeyK,
        row: 2,
        col_u: 8.75,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::KeyL,
        row: 2,
        col_u: 9.75,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::Semicolon,
        row: 2,
        col_u: 10.75,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::Quote,
        row: 2,
        col_u: 11.75,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::Enter,
        row: 2,
        col_u: 12.75,
        width_u: 2.25,
        accent_cap: true,
    },
    KeyCap {
        key: PhysicalKey::PageDown,
        row: 2,
        col_u: 15.0,
        width_u: 1.0,
        accent_cap: true,
    },
    // Row 3 (16.0u)
    KeyCap {
        key: PhysicalKey::ShiftLeft,
        row: 3,
        col_u: 0.0,
        width_u: 2.25,
        accent_cap: true,
    },
    KeyCap {
        key: PhysicalKey::KeyZ,
        row: 3,
        col_u: 2.25,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::KeyX,
        row: 3,
        col_u: 3.25,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::KeyC,
        row: 3,
        col_u: 4.25,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::KeyV,
        row: 3,
        col_u: 5.25,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::KeyB,
        row: 3,
        col_u: 6.25,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::KeyN,
        row: 3,
        col_u: 7.25,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::KeyM,
        row: 3,
        col_u: 8.25,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::Comma,
        row: 3,
        col_u: 9.25,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::Period,
        row: 3,
        col_u: 10.25,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::Slash,
        row: 3,
        col_u: 11.25,
        width_u: 1.0,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::ShiftRight,
        row: 3,
        col_u: 12.25,
        width_u: 1.75,
        accent_cap: true,
    },
    KeyCap {
        key: PhysicalKey::ArrowUp,
        row: 3,
        col_u: 14.0,
        width_u: 1.0,
        accent_cap: true,
    },
    KeyCap {
        key: PhysicalKey::End,
        row: 3,
        col_u: 15.0,
        width_u: 1.0,
        accent_cap: true,
    },
    // Row 4 (16.0u)
    KeyCap {
        key: PhysicalKey::ControlLeft,
        row: 4,
        col_u: 0.0,
        width_u: 1.25,
        accent_cap: true,
    },
    KeyCap {
        key: PhysicalKey::AltLeft,
        row: 4,
        col_u: 1.25,
        width_u: 1.25,
        accent_cap: true,
    },
    KeyCap {
        key: PhysicalKey::MetaLeft,
        row: 4,
        col_u: 2.5,
        width_u: 1.25,
        accent_cap: true,
    },
    KeyCap {
        key: PhysicalKey::Space,
        row: 4,
        col_u: 3.75,
        width_u: 6.25,
        accent_cap: false,
    },
    KeyCap {
        key: PhysicalKey::MetaRight,
        row: 4,
        col_u: 10.0,
        width_u: 1.0,
        accent_cap: true,
    },
    KeyCap {
        key: PhysicalKey::AltRight,
        row: 4,
        col_u: 11.0,
        width_u: 1.0,
        accent_cap: true,
    },
    KeyCap {
        key: PhysicalKey::Home,
        row: 4,
        col_u: 12.0,
        width_u: 1.0,
        accent_cap: true,
    },
    KeyCap {
        key: PhysicalKey::ArrowLeft,
        row: 4,
        col_u: 13.0,
        width_u: 1.0,
        accent_cap: true,
    },
    KeyCap {
        key: PhysicalKey::ArrowDown,
        row: 4,
        col_u: 14.0,
        width_u: 1.0,
        accent_cap: true,
    },
    KeyCap {
        key: PhysicalKey::ArrowRight,
        row: 4,
        col_u: 15.0,
        width_u: 1.0,
        accent_cap: true,
    },
];

/// Tracks pressed keys, glow decay, heatmap counts, and local WPM (no text recorded).
#[derive(Debug, Default)]
pub struct KeyVisualState {
    pressed: HashSet<PhysicalKey>,
    glow: HashMap<PhysicalKey, Instant>,
    key_counts: HashMap<PhysicalKey, u32>,
    max_key_count: u32,
    total_presses: u64,
    recent_downs: VecDeque<Instant>,
    peak_wpm: u32,
    last_rect: Option<Rect>,
}

impl KeyVisualState {
    fn wpm_from_count(count_in_10s: usize) -> u32 {
        // 5 keystrokes ~ 1 word across a 10-second sliding window (x6 -> per minute).
        ((count_in_10s as u64 * 6) / 5) as u32
    }

    fn prune_recent(&mut self, now: Instant) {
        while let Some(&front) = self.recent_downs.front() {
            if now.saturating_duration_since(front) > WPM_WINDOW {
                self.recent_downs.pop_front();
            } else {
                break;
            }
        }
    }

    /// Updates visual state and session keystroke telemetry for a physical key event.
    pub fn on_event(&mut self, key: PhysicalKey, action: KeyAction, now: Instant) {
        let mapped = map_to_65_visual(key);
        match action {
            KeyAction::Down => {
                self.pressed.insert(mapped);
                self.glow.insert(mapped, now);
                self.total_presses = self.total_presses.saturating_add(1);
                let count = self.key_counts.entry(mapped).or_insert(0);
                *count = count.saturating_add(1);
                self.max_key_count = self.max_key_count.max(*count);
                self.recent_downs.push_back(now);
                self.prune_recent(now);
                let wpm = Self::wpm_from_count(self.recent_downs.len());
                self.peak_wpm = self.peak_wpm.max(wpm);
            }
            KeyAction::Up => {
                self.pressed.remove(&mapped);
                self.glow.entry(mapped).or_insert(now);
            }
        }
    }

    /// Triggers a quick flash for clicking a key directly on the UI canvas.
    pub fn pulse_click(&mut self, key: PhysicalKey, now: Instant) {
        self.glow.insert(map_to_65_visual(key), now);
    }

    /// Clears all pressed keys (for example across app switches or lock screen).
    pub fn reset(&mut self) {
        self.pressed.clear();
    }

    /// Resets session keystroke count, WPM history, and heatmap intensities.
    pub fn reset_stats(&mut self) {
        self.key_counts.clear();
        self.max_key_count = 0;
        self.total_presses = 0;
        self.recent_downs.clear();
        self.peak_wpm = 0;
    }

    /// Returns total physical key presses observed in the current session.
    #[must_use]
    pub const fn total_presses(&self) -> u64 {
        self.total_presses
    }

    /// Returns current typing speed in words per minute over the last 10 seconds.
    pub fn current_wpm(&mut self, now: Instant) -> u32 {
        self.prune_recent(now);
        Self::wpm_from_count(self.recent_downs.len())
    }

    /// Returns peak WPM reached in the current session.
    #[must_use]
    pub const fn peak_wpm(&self) -> u32 {
        self.peak_wpm
    }

    /// Returns normalized heatmap intensity (`0.0..=1.0`) for `key`.
    #[must_use]
    pub fn heat_for(&self, key: PhysicalKey) -> f32 {
        if self.max_key_count == 0 {
            return 0.0;
        }
        let count = self.key_counts.get(&key).copied().unwrap_or(0);
        if count == 0 {
            return 0.0;
        }
        (count as f32 / self.max_key_count as f32).sqrt()
    }

    /// Drops expired glow entries and returns `(is_pressed, glow_0_to_1)` for `key`.
    pub fn state_for(&self, key: PhysicalKey, now: Instant) -> (bool, f32) {
        let is_pressed = self.pressed.contains(&key);
        let glow = if is_pressed {
            1.0
        } else if let Some(&at) = self.glow.get(&key) {
            let elapsed = now.saturating_duration_since(at);
            if elapsed >= GLOW_DECAY {
                0.0
            } else {
                let frac = elapsed.as_secs_f32() / GLOW_DECAY.as_secs_f32();
                (1.0 - frac).powi(2)
            }
        } else {
            0.0
        };
        (is_pressed, glow)
    }

    /// Prunes expired decay timestamps and reports whether another animation frame is needed.
    pub fn prune_and_needs_repaint(&mut self, now: Instant) -> bool {
        self.glow
            .retain(|_, at| now.saturating_duration_since(*at) < GLOW_DECAY);
        !self.pressed.is_empty() || !self.glow.is_empty()
    }
}

const fn map_to_65_visual(key: PhysicalKey) -> PhysicalKey {
    match key {
        PhysicalKey::Backquote => PhysicalKey::Escape,
        PhysicalKey::ControlRight => PhysicalKey::ControlLeft,
        _ => key,
    }
}

fn key_rect(cap: KeyCap, canvas_size: (f32, f32)) -> Rect {
    let inner_w = (canvas_size.0 - CHASSIS_PAD * 2.0).max(16.0);
    let inner_h = (canvas_size.1 - CHASSIS_PAD * 2.0).max(16.0);
    let unit_w = inner_w / TOTAL_UNITS_X;
    let row_h = inner_h / (TOTAL_ROWS as f32);

    let x = CHASSIS_PAD + cap.col_u * unit_w + KEY_GAP * 0.5;
    let y = CHASSIS_PAD + (cap.row as f32) * row_h + KEY_GAP * 0.5;
    let w = (cap.width_u * unit_w - KEY_GAP).max(4.0);
    let h = (row_h - KEY_GAP).max(4.0);
    Rect::new(x, y, w, h)
}

/// Hit-tests local canvas coordinates `(lx, ly)` against the 65% key layout.
#[must_use]
pub fn hit_test_key(canvas_size: (f32, f32), local_pos: (f32, f32)) -> Option<PhysicalKey> {
    let (lx, ly) = local_pos;
    for &cap in LAYOUT_65 {
        let r = key_rect(cap, canvas_size);
        if r.contains(lx, ly) {
            return Some(cap.key);
        }
    }
    None
}

/// Renders the live 65% vector mini keyboard and returns a clicked key if the user tapped one.
pub fn render_mini_keyboard(
    ui: &mut Ui<'_>,
    visual: &mut KeyVisualState,
    enabled: bool,
    show_heatmap: bool,
) -> Option<PhysicalKey> {
    let now = Instant::now();
    let pointer = ui.pointer();
    let needs_repaint = visual.prune_and_needs_repaint(now);
    let hovered_key = pointer.and_then(|(px, py)| {
        visual
            .last_rect
            .filter(|r| r.contains(px, py))
            .and_then(|r| hit_test_key((r.w, r.h), (px - r.x, py - r.y)))
    });

    let resp = ui.canvas(Sizing::FILL, CANVAS_HEIGHT).paint(|p| {
        let size = p.size();
        let theme = *p.theme();
        let chassis_bg = theme.muted.mix(theme.background, 0.42);
        let chassis_border = theme.border;
        let inner_well = theme.background.alpha(0.32);
        p.rounded(Rect::new(0.0, 0.0, size.0, size.1), 9.0, chassis_border);
        p.rounded(
            Rect::new(1.0, 1.0, (size.0 - 2.0).max(0.0), (size.1 - 2.0).max(0.0)),
            8.0,
            chassis_bg,
        );
        p.rounded(
            Rect::new(
                CHASSIS_PAD - 1.5,
                CHASSIS_PAD - 1.5,
                (size.0 - (CHASSIS_PAD - 1.5) * 2.0).max(0.0),
                (size.1 - (CHASSIS_PAD - 1.5) * 2.0).max(0.0),
            ),
            6.0,
            inner_well,
        );

        let base_cap = theme.surface;
        let mod_cap = theme.muted;
        let cap_shadow = theme.border_strong.alpha(0.60);
        let cap_highlight = theme.surface.mix(theme.foreground, 0.08);
        let active_tint = if enabled {
            theme.accent
        } else {
            theme.muted_foreground
        };

        for &cap in LAYOUT_65 {
            let r = key_rect(cap, size);
            let (is_pressed, glow) = visual.state_for(cap.key, now);
            let heat = if show_heatmap {
                visual.heat_for(cap.key)
            } else {
                0.0
            };
            let is_hovered = hovered_key == Some(cap.key);
            let press_dy = if is_pressed { 1.4 } else { 0.0 };

            // Subtle under-cap bezel shadow lip.
            if !is_pressed {
                p.rounded(Rect::new(r.x, r.y + 1.3, r.w, r.h), 3.2, cap_shadow);
            }

            let mut fill = if cap.accent_cap { mod_cap } else { base_cap };
            if heat > 0.02 {
                fill = fill.mix(active_tint, heat * 0.32);
            }
            if is_hovered && glow <= 0.01 {
                fill = fill.mix(active_tint, 0.16);
            }
            if glow > 0.01 {
                fill = fill.mix(active_tint, glow * 0.78);
            }

            let cap_rect = Rect::new(r.x, r.y + press_dy, r.w, (r.h - 1.3).max(3.0));
            p.rounded(cap_rect, 3.2, fill);
            if !is_pressed && glow <= 0.05 {
                p.rounded(
                    Rect::new(
                        cap_rect.x + 1.0,
                        cap_rect.y + 0.6,
                        (cap_rect.w - 2.0).max(2.0),
                        1.0,
                    ),
                    0.5,
                    cap_highlight,
                );
            }

            // Subtle homing bars on F, J, and Spacebar.
            if matches!(
                cap.key,
                PhysicalKey::KeyF | PhysicalKey::KeyJ | PhysicalKey::Space
            ) {
                let bar_w = if cap.key == PhysicalKey::Space {
                    (cap_rect.w * 0.28).max(8.0)
                } else {
                    (cap_rect.w * 0.38).max(4.0)
                };
                let bar_x = cap_rect.x + (cap_rect.w - bar_w) * 0.5;
                let bar_y = cap_rect.y + cap_rect.h - 3.2;
                let mark_color = if glow > 0.3 {
                    theme.accent_foreground.alpha(0.75)
                } else {
                    theme.muted_foreground.alpha(0.45)
                };
                p.rounded(Rect::new(bar_x, bar_y, bar_w, 1.4), 0.7, mark_color);
            }
        }
    });

    visual.last_rect = Some(resp.rect());

    if resp.hovered() {
        ui.set_cursor(CursorIcon::Pointer);
    }
    if needs_repaint {
        ui.request_repaint();
    }

    if resp.clicked()
        && let Some((px, py)) = pointer
    {
        let rect = resp.rect();
        if rect.w > 0.0 && rect.h > 0.0 {
            return hit_test_key((rect.w, rect.h), (px - rect.x, py - rect.y));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_65_rows_fill_16_units_without_overlap() {
        for row in 0..TOTAL_ROWS as u8 {
            let mut cursor = 0.0_f32;
            for cap in LAYOUT_65.iter().filter(|c| c.row == row) {
                assert!(
                    (cap.col_u - cursor).abs() < 1e-4,
                    "row {row} gap/overlap at {:?}: expected {cursor}, got {}",
                    cap.key,
                    cap.col_u
                );
                cursor += cap.width_u;
            }
            assert!(
                (cursor - TOTAL_UNITS_X).abs() < 1e-4,
                "row {row} total width {cursor} != {TOTAL_UNITS_X}"
            );
        }
    }

    #[test]
    fn key_visual_state_glow_decays_to_idle() {
        let mut visual = KeyVisualState::default();
        let t0 = Instant::now();

        visual.on_event(PhysicalKey::KeyA, KeyAction::Down, t0);
        let (pressed, glow) = visual.state_for(PhysicalKey::KeyA, t0);
        assert!(pressed);
        assert!((glow - 1.0).abs() < 1e-4);
        assert!(visual.prune_and_needs_repaint(t0));

        visual.on_event(
            PhysicalKey::KeyA,
            KeyAction::Up,
            t0 + Duration::from_millis(20),
        );
        let (pressed, glow) = visual.state_for(PhysicalKey::KeyA, t0 + Duration::from_millis(60));
        assert!(!pressed);
        assert!(glow > 0.0 && glow < 1.0);

        assert!(!visual.prune_and_needs_repaint(t0 + Duration::from_millis(250)));
        let (_, end_glow) = visual.state_for(PhysicalKey::KeyA, t0 + Duration::from_millis(250));
        assert_eq!(end_glow, 0.0);
    }

    #[test]
    fn hit_test_finds_escape_and_spacebar() {
        let size = (300.0, CANVAS_HEIGHT);
        let esc = hit_test_key(size, (14.0, 12.0));
        assert_eq!(esc, Some(PhysicalKey::Escape));

        let space = hit_test_key(size, (130.0, CANVAS_HEIGHT - 12.0));
        assert_eq!(space, Some(PhysicalKey::Space));
    }

    #[test]
    fn telemetry_tracks_counts_wpm_heatmap_and_resets() {
        let mut visual = KeyVisualState::default();
        let t0 = Instant::now();

        for i in 0..10 {
            visual.on_event(
                PhysicalKey::KeyF,
                KeyAction::Down,
                t0 + Duration::from_millis(i * 100),
            );
            visual.on_event(
                PhysicalKey::KeyF,
                KeyAction::Up,
                t0 + Duration::from_millis(i * 100 + 40),
            );
        }
        visual.on_event(
            PhysicalKey::KeyJ,
            KeyAction::Down,
            t0 + Duration::from_secs(2),
        );

        assert_eq!(visual.total_presses(), 11);
        assert!((visual.heat_for(PhysicalKey::KeyF) - 1.0).abs() < 1e-4);
        assert!(visual.heat_for(PhysicalKey::KeyJ) > 0.0);
        assert!(visual.heat_for(PhysicalKey::KeyJ) < 1.0);
        assert_eq!(visual.heat_for(PhysicalKey::KeyZ), 0.0);

        let wpm = visual.current_wpm(t0 + Duration::from_secs(2));
        assert_eq!(wpm, 13);
        assert_eq!(visual.peak_wpm(), 13);

        // After window expires, live WPM drops to 0 while peak stays preserved until reset.
        assert_eq!(visual.current_wpm(t0 + Duration::from_secs(15)), 0);
        assert_eq!(visual.peak_wpm(), 13);

        visual.reset_stats();
        assert_eq!(visual.total_presses(), 0);
        assert_eq!(visual.peak_wpm(), 0);
        assert_eq!(visual.heat_for(PhysicalKey::KeyF), 0.0);
    }
}
