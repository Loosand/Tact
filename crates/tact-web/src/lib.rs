#![deny(unsafe_code)]
//! WebAssembly entry point compiling Tact's `cpui` control panel for the browser.

#[cfg(target_arch = "wasm32")]
mod wasm_host {
    use std::sync::OnceLock;

    use cpui::{Context, CursorIcon, FontSet, FontSpec, Offscreen, Theme};
    use tact_core::{Instant, PhysicalKey};
    use tact_ui::web_view::TactWebApp;
    use wasm_bindgen::prelude::*;

    static FONT_UI: OnceLock<&'static [u8]> = OnceLock::new();
    static FONT_UI_BOLD: OnceLock<&'static [u8]> = OnceLock::new();
    static FONT_CJK: OnceLock<&'static [u8]> = OnceLock::new();

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = console, js_name = error)]
        fn console_error(s: &str);
    }

    fn install_panic_hook() {
        static HOOK: std::sync::Once = std::sync::Once::new();
        HOOK.call_once(|| {
            std::panic::set_hook(Box::new(|info| {
                console_error(&format!("tact-web panic: {info}"));
            }));
        });
    }

    /// Registers a browser-loaded TTF/OTF font buffer before instantiating [`TactWasm`].
    ///
    /// Supported roles: `"ui"`, `"ui-bold"`, `"cjk"`.
    ///
    /// # Errors
    ///
    /// Returns a `JsValue` error when `role` is unknown or `bytes` is empty.
    #[wasm_bindgen]
    pub fn register_font(role: &str, bytes: &[u8]) -> Result<(), JsValue> {
        if bytes.is_empty() {
            return Err(JsValue::from_str("empty font buffer"));
        }
        let leaked: &'static [u8] = Box::leak(bytes.to_vec().into_boxed_slice());
        match role {
            "ui" => {
                let _ = FONT_UI.set(leaked);
            }
            "ui-bold" => {
                let _ = FONT_UI_BOLD.set(leaked);
            }
            "cjk" => {
                let _ = FONT_CJK.set(leaked);
            }
            _ => return Err(JsValue::from_str("unknown web font role")),
        }
        Ok(())
    }

    fn build_font_set(zh: bool) -> FontSet {
        let mut fonts = FontSet::default();
        if let Some(&bytes) = FONT_UI.get() {
            fonts.ui.push(FontSpec::Bytes(bytes));
        }
        if let Some(&bytes) = FONT_UI_BOLD.get() {
            fonts.ui.push(FontSpec::Bytes(bytes));
        }
        if let Some(&bytes) = FONT_CJK.get() {
            fonts.ui.push(FontSpec::Bytes(bytes));
        }
        fonts.cjk_language = Some(if zh { "zh-CN" } else { "en-US" }.to_string());
        fonts
    }

    fn is_zh_locale(locale: &str) -> bool {
        locale.to_ascii_lowercase().starts_with("zh")
    }

    /// Interactive WebAssembly handle driving Tact's real [`TactWebApp`] on an offscreen `cpui` canvas.
    #[wasm_bindgen]
    pub struct TactWasm {
        ctx: Context,
        target: Offscreen,
        app: TactWebApp,
        rgba: Vec<u8>,
        pixel_width: u32,
        pixel_height: u32,
        needs_redraw: bool,
        dirty: bool,
        wake_ms: i32,
        cursor: CursorIcon,
    }

    #[wasm_bindgen]
    impl TactWasm {
        /// Instantiates a new offscreen Tact `cpui` host of `width × height` logical pixels at `scale`.
        ///
        /// # Errors
        ///
        /// Returns a `JsValue` error when `cpui::Offscreen` cannot initialize fonts.
        #[wasm_bindgen(constructor)]
        pub fn new(
            width: u32,
            height: u32,
            scale: f32,
            dark: bool,
            locale: &str,
        ) -> Result<TactWasm, JsValue> {
            install_panic_hook();
            let zh = is_zh_locale(locale);
            let fonts = build_font_set(zh);
            let target = Offscreen::with_fonts(width as f32, height as f32, scale, &fonts)
                .map_err(|e| JsValue::from_str(&e.to_string()))?;

            let mut ctx = Context::new(if dark { Theme::dark() } else { Theme::light() });
            ctx.set_system_dark(dark);

            Ok(Self {
                ctx,
                target,
                app: TactWebApp::new(dark, zh),
                rgba: Vec::new(),
                pixel_width: 0,
                pixel_height: 0,
                needs_redraw: true,
                dirty: true,
                wake_ms: 0,
                cursor: CursorIcon::Default,
            })
        }

        /// Runs one `cpui` frame when dirty or scheduled, returning `true` when pixels updated.
        pub fn render_if_dirty(&mut self) -> bool {
            if !self.dirty && !self.needs_redraw && self.pixel_width > 0 {
                return false;
            }
            self.dirty = false;
            let out = self.ctx.frame(&mut self.target, &mut self.app);
            self.cursor = out.cursor;
            self.needs_redraw = out.repaint;
            self.wake_ms = out.wake.map_or(-1, |deadline| {
                let ms = deadline
                    .saturating_duration_since(Instant::now())
                    .as_millis();
                i32::try_from(ms).unwrap_or(i32::MAX)
            });

            if !out.drawn && self.pixel_width > 0 {
                return false;
            }

            let snap = self.target.snapshot();
            self.pixel_width = snap.width;
            self.pixel_height = snap.height;
            self.rgba.resize(snap.pixels.len() * 4, 255);
            for (&px, dst) in snap.pixels.iter().zip(self.rgba.chunks_exact_mut(4)) {
                dst[0] = ((px >> 16) & 0xff) as u8;
                dst[1] = ((px >> 8) & 0xff) as u8;
                dst[2] = (px & 0xff) as u8;
                dst[3] = 0xff;
            }
            true
        }

        /// Returns the linear memory pointer to the RGBA8 buffer for zero-copy `ImageData`.
        #[must_use]
        pub fn rgba_ptr(&self) -> *const u8 {
            self.rgba.as_ptr()
        }

        /// Returns the byte length of the RGBA8 buffer.
        #[must_use]
        pub fn rgba_len(&self) -> usize {
            self.rgba.len()
        }

        /// Returns the physical pixel width of the latest rendered frame.
        #[must_use]
        pub fn pixel_width(&self) -> u32 {
            self.pixel_width
        }

        /// Returns the physical pixel height of the latest rendered frame.
        #[must_use]
        pub fn pixel_height(&self) -> u32 {
            self.pixel_height
        }

        /// Reports whether the UI wants an immediate animation frame (`repaint`) or timed wakeup (`wake_ms >= 0`).
        #[must_use]
        pub fn next_wake_ms(&self) -> i32 {
            if self.needs_redraw || self.dirty {
                0
            } else {
                self.wake_ms
            }
        }

        /// Moves the pointer to logical coordinates `(x, y)` inside the canvas.
        pub fn pointer_move(&mut self, x: f32, y: f32) {
            self.ctx.input.pointer = Some((x, y));
            self.dirty = true;
        }

        /// Clears the pointer hover state when leaving the canvas.
        pub fn pointer_leave(&mut self) {
            self.ctx.input.pointer = None;
            self.dirty = true;
        }

        /// Presses the primary pointer button at `(x, y)`.
        pub fn pointer_down(&mut self, x: f32, y: f32) {
            self.ctx.input.pointer = Some((x, y));
            self.ctx.input.pressed = true;
            self.ctx.input.down = true;
            self.dirty = true;
        }

        /// Releases the primary pointer button at `(x, y)`.
        pub fn pointer_up(&mut self, x: f32, y: f32) {
            self.ctx.input.pointer = Some((x, y));
            self.ctx.input.released = true;
            self.ctx.input.down = false;
            self.dirty = true;
        }

        /// Applies a wheel scroll delta in logical pixels.
        pub fn wheel(&mut self, dx: f32, dy: f32) {
            self.ctx.input.scroll_x += dx;
            self.ctx.input.scroll += dy;
            self.dirty = true;
        }

        /// Dispatches a physical key-down event from browser `KeyboardEvent.code`.
        pub fn physical_key_down(&mut self, code: &str, is_repeat: bool) {
            if let Some(key) = PhysicalKey::from_web_code(code) {
                self.app.handle_key_down(key, is_repeat);
                self.dirty = true;
            }
        }

        /// Dispatches a physical key-up event from browser `KeyboardEvent.code`.
        pub fn physical_key_up(&mut self, code: &str) {
            if let Some(key) = PhysicalKey::from_web_code(code) {
                self.app.handle_key_up(key);
                self.dirty = true;
            }
        }

        /// Clears held physical key state on blur or visibility loss.
        pub fn reset_pressed(&mut self) {
            self.app.reset_pressed();
            self.dirty = true;
        }

        /// Updates interface language (`"zh-CN"` / `"en"`).
        pub fn set_locale(&mut self, locale: &str) {
            self.app.set_locale(is_zh_locale(locale));
            self.dirty = true;
        }

        /// Updates the host page dark-mode hint used by `ThemePreference::System`.
        pub fn set_system_dark(&mut self, dark: bool) {
            self.ctx.set_system_dark(dark);
            self.app.set_system_dark(dark);
            self.dirty = true;
        }

        /// Maps the current `cpui` cursor shape to a CSS cursor string.
        #[must_use]
        pub fn cursor_css(&self) -> String {
            match self.cursor {
                CursorIcon::Pointer => "pointer",
                CursorIcon::Text => "text",
                CursorIcon::Grab => "grab",
                CursorIcon::Grabbing => "grabbing",
                CursorIcon::ResizeHorizontal | CursorIcon::ResizeColumn => "ew-resize",
                CursorIcon::ResizeVertical | CursorIcon::ResizeRow => "ns-resize",
                CursorIcon::NotAllowed => "not-allowed",
                _ => "default",
            }
            .to_string()
        }

        /// Drains pending audio events generated by Rust `EventDispatcher` as a JSON array string.
        pub fn take_audio_events_json(&mut self) -> String {
            let events = self.app.drain_audio_events();
            if events.is_empty() {
                return "[]".to_string();
            }
            serde_json::to_string(&events).unwrap_or_else(|_| "[]".to_string())
        }

        /// Takes an external URL opened from the Library tab, if any.
        pub fn take_open_url(&mut self) -> Option<String> {
            self.app.take_open_url()
        }

        /// Serializes the live state snapshot as JSON for syncing the desk keyboard.
        #[must_use]
        pub fn state_json(&mut self) -> String {
            serde_json::to_string(&self.app.state_snapshot()).unwrap_or_else(|_| "{}".to_string())
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub use wasm_host::*;

/// Logical canvas dimensions `(width, height)` exported for native workspace tests.
#[must_use]
pub const fn logical_canvas_size() -> (f32, f32) {
    (
        tact_ui::web_view::WEB_PANEL_WIDTH,
        tact_ui::web_view::WEB_PANEL_HEIGHT,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logical_canvas_matches_tact_ui_panel() {
        let (w, h) = logical_canvas_size();
        assert_eq!((w, h), (332.0, 514.0));
    }
}
