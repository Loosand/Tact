//! Popover positioning math and blur/toggle race state machine.

use std::time::{Duration, Instant};

use cpui::Rect;
use tact_core::TrayAnchor;

/// Logical width of the Tact popover window (including 8px outer shadow margin per side).
pub const POPOVER_WIDTH: f32 = 332.0;
/// Logical height of the Tact popover window (including 8px outer shadow margin per side).
pub const POPOVER_HEIGHT: f32 = 520.0;

const EDGE_MARGIN: f32 = 8.0;
const BLUR_GRACE: Duration = Duration::from_millis(160);
const REOPEN_DEBOUNCE: Duration = Duration::from_millis(240);

/// Computes top-left logical coordinates anchoring the popover centered below `anchor`,
/// clamped inside `work_area`.
#[must_use]
pub fn clamp_popover_position(
    anchor: TrayAnchor,
    window_size: (f32, f32),
    work_area: Rect,
) -> (f32, f32) {
    let (w, h) = window_size;
    let min_x = work_area.x + EDGE_MARGIN;
    let max_x = (work_area.right() - w - EDGE_MARGIN).max(min_x);
    let desired_x = anchor.x + anchor.width * 0.5 - w * 0.5;
    let x = desired_x.clamp(min_x, max_x);

    let min_y = work_area.y + 4.0;
    let max_y = (work_area.bottom() - h - EDGE_MARGIN).max(min_y);
    let desired_y = (anchor.y + anchor.height + 4.0).max(min_y);
    let y = desired_y.clamp(min_y, max_y);

    (x.round(), y.round())
}

/// Computes an initial fallback coordinate before a monitor `work_area` is queried.
#[must_use]
pub fn initial_anchor_position(anchor: TrayAnchor) -> (f32, f32) {
    let x = (anchor.x + anchor.width * 0.5 - POPOVER_WIDTH * 0.5).max(EDGE_MARGIN);
    let y = (anchor.y + anchor.height + 4.0).max(26.0);
    (x.round(), y.round())
}

/// Manages popover visibility, blur-auto-hide grace, and tray-click toggle debouncing.
#[derive(Debug, Default)]
pub struct PopoverVisibility {
    visible: bool,
    shown_at: Option<Instant>,
    hidden_by_blur_at: Option<Instant>,
    file_dialog_open: bool,
}

impl PopoverVisibility {
    /// Returns whether the popover is currently visible.
    #[must_use]
    pub const fn is_visible(&self) -> bool {
        self.visible
    }

    /// Updates whether a modal OS file dialog is currently open.
    pub const fn set_file_dialog_open(&mut self, open: bool) {
        self.file_dialog_open = open;
    }

    /// Handles a left-click toggle from the menu bar icon.
    ///
    /// Returns `true` if the popover should now be shown, `false` if it should hide/stay hidden.
    pub fn on_tray_toggle(&mut self, now: Instant) -> bool {
        if self.visible {
            self.visible = false;
            self.shown_at = None;
            return false;
        }
        // Clicking the status item blurs the popover right before `onStatusClick:` runs;
        // suppress immediate reopen so clicking the menu bar icon reliably closes it.
        if let Some(blur_at) = self.hidden_by_blur_at.take()
            && now.saturating_duration_since(blur_at) <= REOPEN_DEBOUNCE
        {
            return false;
        }
        self.mark_shown(now);
        true
    }

    /// Forces the popover visible (for example when a second instance activates Tact).
    pub fn show(&mut self, now: Instant) {
        self.hidden_by_blur_at = None;
        self.mark_shown(now);
    }

    /// Explicitly hides the popover (for example on `Escape`).
    pub fn hide(&mut self) {
        self.visible = false;
        self.shown_at = None;
        self.hidden_by_blur_at = None;
    }

    /// Checks whether losing focus should auto-hide the popover at `now`.
    pub fn on_focus_lost(&mut self, now: Instant) -> bool {
        if !self.visible || self.file_dialog_open {
            return false;
        }
        if let Some(shown_at) = self.shown_at
            && now.saturating_duration_since(shown_at) < BLUR_GRACE
        {
            return false;
        }
        self.visible = false;
        self.shown_at = None;
        self.hidden_by_blur_at = Some(now);
        true
    }

    fn mark_shown(&mut self, now: Instant) {
        self.visible = true;
        self.shown_at = Some(now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_keeps_popover_inside_work_area() {
        let work_area = Rect::new(0.0, 25.0, 1440.0, 875.0);
        let right_edge_anchor = TrayAnchor {
            x: 1410.0,
            y: 0.0,
            width: 28.0,
            height: 24.0,
        };
        let (x, y) = clamp_popover_position(
            right_edge_anchor,
            (POPOVER_WIDTH, POPOVER_HEIGHT),
            work_area,
        );
        assert!(x + POPOVER_WIDTH <= work_area.right() - EDGE_MARGIN + 0.5);
        assert!(y >= work_area.y);

        let left_edge_anchor = TrayAnchor {
            x: 2.0,
            y: 0.0,
            width: 28.0,
            height: 24.0,
        };
        let (lx, _) =
            clamp_popover_position(left_edge_anchor, (POPOVER_WIDTH, POPOVER_HEIGHT), work_area);
        assert!(lx >= work_area.x + EDGE_MARGIN - 0.5);
    }

    #[test]
    fn blur_then_tray_click_stays_hidden_instead_of_flickering() {
        let mut state = PopoverVisibility::default();
        let t0 = Instant::now();

        assert!(state.on_tray_toggle(t0));
        assert!(state.is_visible());

        // Within grace period: blur ignored.
        assert!(!state.on_focus_lost(t0 + Duration::from_millis(50)));
        assert!(state.is_visible());

        // After grace period: blur hides popover.
        let t_blur = t0 + Duration::from_millis(300);
        assert!(state.on_focus_lost(t_blur));
        assert!(!state.is_visible());

        // Tray click 40ms later (caused by the same user click) must NOT reopen.
        assert!(!state.on_tray_toggle(t_blur + Duration::from_millis(40)));
        assert!(!state.is_visible());

        // Subsequent click after debounce opens normally.
        assert!(state.on_tray_toggle(t_blur + Duration::from_millis(300)));
        assert!(state.is_visible());
    }

    #[test]
    fn file_dialog_suppresses_blur_auto_hide() {
        let mut state = PopoverVisibility::default();
        let t0 = Instant::now();
        assert!(state.on_tray_toggle(t0));
        state.set_file_dialog_open(true);
        assert!(!state.on_focus_lost(t0 + Duration::from_millis(400)));
        assert!(state.is_visible());
    }
}
