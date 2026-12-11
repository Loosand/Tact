#![deny(unsafe_code)]
//! Pure-CPU `cpui` menu bar popover & control panel UI for Tact.

pub mod i18n;
pub mod keyboard;
pub mod popover;
pub mod web_view;

#[cfg(not(target_arch = "wasm32"))]
use std::path::{Path, PathBuf};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::mpsc::{self, Receiver};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::{Arc, Mutex};
#[cfg(not(target_arch = "wasm32"))]
use std::thread::{self, JoinHandle};
#[cfg(not(target_arch = "wasm32"))]
use std::time::Duration;

#[cfg(not(target_arch = "wasm32"))]
use cpui::{
    App, AppControl, Appearance, FileDialog, FileDialogOutcome, Key, Options, Waker, Window,
};
use cpui::{Color, CursorIcon, IconName, Sizing, Theme, Ui};
#[cfg(not(target_arch = "wasm32"))]
use cpui_desktop::SingleInstance;
#[cfg(not(target_arch = "wasm32"))]
use tact_audio::{
    AudioEngine, DownloadPackCandidate, InstalledPack, import_sound_pack, remove_installed_pack,
    resolve_bundled_packs_dir, scan_bundled_packs, scan_downloads_for_packs, scan_installed_packs,
};
#[cfg(not(target_arch = "wasm32"))]
use tact_core::{
    AppConfig, ConfigStore, DEFAULT_BUNDLED_PACK_ID, EventDispatcher, Instant, KeyAction,
    KeyListener, Language, ListenerEvent, PermissionState, PhysicalKey, SoundSelection,
    SoundTrigger, ThemePreference, TrayAnchor, TrayEvent, TrayHost,
};
#[cfg(not(target_arch = "wasm32"))]
use tact_platform::{
    AudioDeviceChangeGuard, LoginItemStatus, PlatformKeyListener, PlatformTrayHost,
    WorkspaceResetGuard, activate_app, check_input_permission, configure_popover_window,
    is_secure_input_enabled, login_item_status, open_accessibility_settings, open_external_url,
    open_input_monitoring_settings, request_accessibility_permission, request_input_permission,
    reveal_current_app_in_finder, set_accessory_activation_policy, set_login_item_enabled,
    system_prefers_chinese,
};

#[cfg(not(target_arch = "wasm32"))]
use crate::i18n::{Strings, resolve_language};
#[cfg(not(target_arch = "wasm32"))]
use crate::keyboard::{KeyVisualState, render_mini_keyboard};
#[cfg(not(target_arch = "wasm32"))]
use crate::popover::{
    POPOVER_HEIGHT, POPOVER_WIDTH, PopoverVisibility, clamp_popover_position,
    initial_anchor_position,
};

#[cfg(not(target_arch = "wasm32"))]
const POPOVER_WINDOW_KEY: &str = "popover";
#[cfg(not(target_arch = "wasm32"))]
const PANEL_WINDOW_KEY: &str = "panel";
#[cfg(not(target_arch = "wasm32"))]
const DIALOG_IMPORT_FOLDER: &str = "import_folder";
#[cfg(not(target_arch = "wasm32"))]
const DIALOG_IMPORT_ZIP: &str = "import_zip";
#[cfg(not(target_arch = "wasm32"))]
const DIALOG_REMOVE_PACK: &str = "confirm_remove_pack";
#[cfg(not(target_arch = "wasm32"))]
const CONFIG_DEBOUNCE: Duration = Duration::from_millis(220);
pub(crate) const MECHVIBES_HUB_URL: &str = "https://mechvibes.com/sound-packs";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum ActiveTab {
    #[default]
    Sounds,
    Library,
    Settings,
}

pub(crate) struct CommunityPackPlaceholder {
    pub(crate) name: &'static str,
    pub(crate) author: &'static str,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub(crate) match_token: &'static str,
}

pub(crate) const COMMUNITY_PICKS: &[CommunityPackPlaceholder] = &[
    CommunityPackPlaceholder {
        name: "WOB Rainy 75 PRO",
        author: "Laika/Raika",
        match_token: "rainy",
    },
    CommunityPackPlaceholder {
        name: "MCHOSE K99",
        author: "c☆rti",
        match_token: "k99",
    },
    CommunityPackPlaceholder {
        name: "Creamy Keyboard",
        author: "c☆rti",
        match_token: "creamy",
    },
    CommunityPackPlaceholder {
        name: "Wallhack K-001",
        author: "enxircy",
        match_token: "wallhack",
    },
    CommunityPackPlaceholder {
        name: "Aula F75 Max",
        author: "SL4RZX",
        match_token: "f75",
    },
];

pub(crate) fn tact_light_theme() -> Theme {
    Theme::light().with_accent(Color::hex(0xD97706))
}

pub(crate) fn tact_dark_theme() -> Theme {
    Theme::dark().with_accent(Color::hex(0xF59E0B))
}

/// Launches the Tact menu bar application using `cpui::run_in_background`.
///
/// When `open_panel_on_start` is `true`, opens the independent control panel window on startup
/// while still keeping Tact resident in the macOS menu bar after the window is closed.
///
/// # Errors
///
/// Returns an error string if the `cpui` event loop fails to initialize.
#[cfg(not(target_arch = "wasm32"))]
pub fn run_app(
    store: ConfigStore,
    instance: SingleInstance,
    open_panel_on_start: bool,
) -> Result<(), String> {
    let config = store.load().unwrap_or_default();
    let app = TactApp::new(store, config, instance, open_panel_on_start);
    cpui::run_in_background(Options::new("Tact"), app).map_err(|e| e.to_string())
}

#[cfg(not(target_arch = "wasm32"))]
struct TactApp {
    store: ConfigStore,
    config: AppConfig,
    dispatcher: Arc<Mutex<EventDispatcher>>,
    engine: Arc<AudioEngine>,
    bundled_dir: Option<PathBuf>,
    bundled_packs: Vec<InstalledPack>,
    installed_packs: Vec<InstalledPack>,
    download_candidates: Vec<DownloadPackCandidate>,
    pending_remove_pack: Option<(String, String)>,
    active_tab: ActiveTab,
    system_zh: bool,
    permission: PermissionState,
    login_status: LoginItemStatus,
    volume_pct: f32,
    release_volume_pct: f32,
    pan_width_pct: f32,
    theme_applied: Option<ThemePreference>,
    key_visual: Arc<Mutex<KeyVisualState>>,
    ui_visible: Arc<AtomicBool>,
    visibility: PopoverVisibility,
    pending_anchor: Option<TrayAnchor>,
    needs_window_config: bool,
    status_notice: Option<(String, bool)>,
    config_dirty_at: Option<Instant>,
    instance: SingleInstance,
    tray: Option<PlatformTrayHost>,
    tray_rx: Option<Receiver<TrayEvent>>,
    listener: Option<PlatformKeyListener>,
    perm_rx: Option<Receiver<PermissionState>>,
    pump_handle: Option<JoinHandle<()>>,
    _reset_guard: Option<WorkspaceResetGuard>,
    _audio_device_guard: Option<AudioDeviceChangeGuard>,
    initialized: bool,
    open_panel_on_start: bool,
    open_panel_requested: bool,
    popover_opened: bool,
    quit_requested: bool,
    waker: Option<Waker>,
}

#[cfg(not(target_arch = "wasm32"))]
impl TactApp {
    fn new(
        store: ConfigStore,
        config: AppConfig,
        instance: SingleInstance,
        open_panel_on_start: bool,
    ) -> Self {
        let bundled_dir = resolve_bundled_packs_dir();
        let bundled_packs = bundled_dir
            .as_deref()
            .map_or_else(Vec::new, scan_bundled_packs);
        let sounds_dir = store.sounds_dir();
        let installed_packs = scan_installed_packs(&sounds_dir);
        let validated_config = sanitize_selection(config, &bundled_packs, &installed_packs);

        let mut disp = EventDispatcher::new(
            validated_config.enabled,
            validated_config.spatial_panning,
            validated_config.volume,
        );
        disp.set_release_volume(validated_config.release_volume);
        disp.set_pan_width(validated_config.pan_width);
        disp.set_dynamic_softening(validated_config.dynamic_softening);
        let dispatcher = Arc::new(Mutex::new(disp));

        let engine = Arc::new(AudioEngine::start(
            bundled_dir.clone(),
            Some(sounds_dir),
            validated_config.active_sound.clone(),
        ));
        let volume_pct = (validated_config.volume * 100.0).round();
        let release_volume_pct = (validated_config.release_volume * 100.0).round();
        let pan_width_pct = (validated_config.pan_width * 100.0).round();
        let permission = check_input_permission();
        let login_status = login_item_status();
        let system_zh = system_prefers_chinese();

        let mut app = Self {
            store,
            config: validated_config,
            dispatcher,
            engine,
            bundled_dir,
            bundled_packs,
            installed_packs,
            download_candidates: Vec::new(),
            pending_remove_pack: None,
            active_tab: ActiveTab::Sounds,
            system_zh,
            permission,
            login_status,
            volume_pct,
            release_volume_pct,
            pan_width_pct,
            theme_applied: None,
            key_visual: Arc::new(Mutex::new(KeyVisualState::default())),
            ui_visible: Arc::new(AtomicBool::new(open_panel_on_start)),
            visibility: PopoverVisibility::default(),
            pending_anchor: None,
            needs_window_config: false,
            status_notice: None,
            config_dirty_at: None,
            instance,
            tray: None,
            tray_rx: None,
            listener: None,
            perm_rx: None,
            pump_handle: None,
            _reset_guard: None,
            _audio_device_guard: None,
            initialized: false,
            open_panel_on_start,
            open_panel_requested: false,
            popover_opened: false,
            quit_requested: false,
            waker: None,
        };
        app.refresh_downloads();
        app
    }

    fn strings(&self) -> &'static Strings {
        Strings::for_lang(resolve_language(self.config.language, self.system_zh))
    }

    fn init_runtime(&mut self, waker: Waker) {
        if self.initialized {
            return;
        }
        self.initialized = true;
        self.waker = Some(waker.clone());
        set_accessory_activation_policy();
        self.instance.wake_with(waker.clone());

        let (tray_tx, tray_rx) = mpsc::channel();
        let tray_waker = waker.clone();
        let labels = self.strings().tray_labels();
        self.tray = PlatformTrayHost::install(tray_tx, move || tray_waker.wake());
        if let Some(tray) = &mut self.tray {
            tray.set_active(self.config.enabled);
            tray.set_menu_labels(labels);
        }
        self.tray_rx = Some(tray_rx);

        let device_engine = Arc::clone(&self.engine);
        self._audio_device_guard = Some(AudioDeviceChangeGuard::install(move || {
            device_engine.reset_output_device();
        }));

        let (listener_tx, listener_rx) = mpsc::channel();
        self._reset_guard = Some(WorkspaceResetGuard::install(listener_tx.clone()));
        let listener = PlatformKeyListener::start(listener_tx);
        self.permission = listener.permission_state();
        self.listener = Some(listener);

        let (perm_tx, perm_rx) = mpsc::channel();
        self.perm_rx = Some(perm_rx);

        let dispatcher = Arc::clone(&self.dispatcher);
        let engine = Arc::clone(&self.engine);
        let key_visual = Arc::clone(&self.key_visual);
        let ui_visible = Arc::clone(&self.ui_visible);
        let ui_waker = waker;
        self.pump_handle = thread::Builder::new()
            .name("tact-event-pump".to_string())
            .spawn(move || {
                for ev in listener_rx {
                    match ev {
                        ListenerEvent::Key(key_ev) => {
                            let now = Instant::now();
                            if let Ok(mut vis) = key_visual.lock() {
                                vis.on_event(key_ev.key, key_ev.action, now);
                            }
                            let trigger = dispatcher
                                .lock()
                                .ok()
                                .and_then(|mut d| d.handle_event(key_ev, now));
                            if let Some(trigger) = trigger {
                                engine.play(trigger);
                            }
                            if ui_visible.load(Ordering::Relaxed) {
                                ui_waker.wake();
                            }
                        }
                        ListenerEvent::ResetPressed => {
                            if let Ok(mut d) = dispatcher.lock() {
                                d.reset_pressed();
                            }
                            if let Ok(mut vis) = key_visual.lock() {
                                vis.reset();
                            }
                            if ui_visible.load(Ordering::Relaxed) {
                                ui_waker.wake();
                            }
                        }
                        ListenerEvent::PermissionChanged(perm) => {
                            let _ = perm_tx.send(perm);
                            ui_waker.wake();
                        }
                    }
                }
            })
            .ok();
    }

    fn sync_audio_and_dispatcher(&self) {
        if let Ok(mut d) = self.dispatcher.lock() {
            d.set_enabled(self.config.enabled);
            d.set_spatial_panning(self.config.spatial_panning);
            d.set_volume(self.config.volume);
            d.set_release_volume(self.config.release_volume);
            d.set_pan_width(self.config.pan_width);
            d.set_dynamic_softening(self.config.dynamic_softening);
        }
        self.engine.set_source(self.config.active_sound.clone());
    }

    fn save_config_now(&mut self) {
        self.config_dirty_at = None;
        let _ = self.store.save(&self.config);
    }

    fn flush_debounced_config(&mut self) {
        if let Some(dirty_at) = self.config_dirty_at
            && dirty_at.elapsed() >= CONFIG_DEBOUNCE
        {
            self.save_config_now();
        }
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.config.enabled = enabled;
        if !enabled {
            self.engine.suspend_now();
        }
        if let Some(tray) = &mut self.tray {
            tray.set_active(enabled);
        }
        self.sync_audio_and_dispatcher();
        self.save_config_now();
    }

    fn set_language(&mut self, language: Language) {
        if self.config.language == language {
            return;
        }
        self.config.language = language;
        let labels = self.strings().tray_labels();
        if let Some(tray) = &mut self.tray {
            tray.set_menu_labels(labels);
        }
        self.save_config_now();
    }

    fn set_theme_preference(&mut self, theme: ThemePreference) {
        if self.config.theme == theme {
            return;
        }
        self.config.theme = theme;
        self.theme_applied = None;
        self.save_config_now();
    }

    fn select_sound(&mut self, selection: SoundSelection) {
        self.config.active_sound = selection;
        self.sync_audio_and_dispatcher();
        self.save_config_now();
        if self.config.enabled {
            self.audition_key(PhysicalKey::KeyK);
        }
    }

    fn audition_key(&self, key: PhysicalKey) {
        let pan = if self.config.spatial_panning {
            key.panning() * self.config.pan_width
        } else {
            0.0
        };
        if let Ok(mut vis) = self.key_visual.lock() {
            vis.pulse_click(key, Instant::now());
        }
        self.engine.play(SoundTrigger {
            key,
            action: KeyAction::Down,
            is_repeat: false,
            pan,
            volume: self.config.volume.max(0.25),
        });
    }

    fn audition_sound(&self, selection: SoundSelection) {
        self.engine.play_cadence_preview(
            selection,
            self.config.volume.max(0.25),
            self.config.spatial_panning,
        );
    }

    fn refresh_downloads(&mut self) {
        let Some(downloads_dir) =
            std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Downloads"))
        else {
            self.download_candidates.clear();
            return;
        };
        self.download_candidates = scan_downloads_for_packs(&downloads_dir)
            .into_iter()
            .filter(|cand| {
                let cand_name = cand.display_name.to_lowercase();
                !self
                    .installed_packs
                    .iter()
                    .any(|p| p.name.to_lowercase() == cand_name)
            })
            .collect();
    }

    fn handle_import_path(&mut self, path: &Path) {
        let sounds_dir = self.store.sounds_dir();
        match import_sound_pack(path, &sounds_dir) {
            Ok(id) => {
                self.installed_packs = scan_installed_packs(&sounds_dir);
                self.refresh_downloads();
                self.select_sound(SoundSelection::CustomPack(id.clone()));
                let notice = self.strings().imported_notice(&id);
                self.status_notice = Some((notice, false));
                self.active_tab = ActiveTab::Sounds;
            }
            Err(err) => {
                self.status_notice = Some((err, true));
            }
        }
    }

    fn handle_remove_pack(&mut self, id: &str) {
        let sounds_dir = self.store.sounds_dir();
        match remove_installed_pack(id, &sounds_dir) {
            Ok(()) => {
                self.installed_packs = scan_installed_packs(&sounds_dir);
                self.refresh_downloads();
                if self.config.active_sound == SoundSelection::CustomPack(id.to_string()) {
                    let fallback = self
                        .bundled_packs
                        .first()
                        .map_or_else(|| DEFAULT_BUNDLED_PACK_ID.to_string(), |p| p.id.clone());
                    self.select_sound(SoundSelection::Bundled(fallback));
                }
                let notice = self.strings().removed_notice(id);
                self.status_notice = Some((notice, false));
            }
            Err(err) => {
                self.status_notice = Some((err, true));
            }
        }
    }

    fn refresh_system_state(&mut self) {
        self.system_zh = system_prefers_chinese();
        self.login_status = login_item_status();
        self.bundled_packs = self
            .bundled_dir
            .as_deref()
            .map_or_else(Vec::new, scan_bundled_packs);
        self.installed_packs = scan_installed_packs(&self.store.sounds_dir());
        self.refresh_downloads();
        let labels = self.strings().tray_labels();
        if let Some(tray) = &mut self.tray {
            tray.set_menu_labels(labels);
        }
        if let Some(listener) = &mut self.listener {
            listener.recheck_permission();
            self.permission = listener.permission_state();
        }
    }

    fn show_popover_at(&mut self, app: &mut AppControl<'_>, anchor: Option<TrayAnchor>) {
        set_accessory_activation_policy();
        self.refresh_system_state();
        self.pending_anchor = anchor;
        self.needs_window_config = true;

        let win = Window::named(POPOVER_WINDOW_KEY);
        if !self.popover_opened {
            let (x, y) = anchor.map_or((980.0, 28.0), initial_anchor_position);
            app.open_window(
                win,
                Options::new("Tact Popover")
                    .size(POPOVER_WIDTH, POPOVER_HEIGHT)
                    .position(x, y)
                    .decorations(false)
                    .transparent(true)
                    .always_on_top(true)
                    .resizable(false)
                    .visible(true),
            );
            self.popover_opened = true;
        } else {
            app.show_window(win);
            app.focus_window(win);
        }
        activate_app();
    }

    fn hide_popover(&mut self, app: &mut AppControl<'_>) {
        self.flush_debounced_config();
        app.hide_window(Window::named(POPOVER_WINDOW_KEY));
    }

    fn open_panel(&mut self, app: &mut AppControl<'_>) {
        set_accessory_activation_policy();
        self.refresh_system_state();
        if self.visibility.is_visible() {
            self.visibility.hide();
            self.hide_popover(app);
        }

        let panel = Window::named(PANEL_WINDOW_KEY);
        if app.windows().contains(&panel) {
            app.show_window(panel);
            app.focus_window(panel);
        } else {
            app.open_window(
                panel,
                Options::new("Tact")
                    .size(400, 600)
                    .min_size(360, 500)
                    .resizable(true)
                    .centered(),
            );
        }
        activate_app();
    }

    fn render_header(&mut self, ui: &mut Ui<'_>, show_popout: bool) {
        let s = self.strings();
        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .children(|ui| {
                ui.row().gap(8).items_center().children(|ui| {
                    ui.icon(IconName::Keyboard);
                    ui.heading("Tact");
                    let (badge_text, tone_muted, tone_warn) =
                        if self.permission != PermissionState::Granted {
                            (s.badge_needs_access, false, true)
                        } else if is_secure_input_enabled() {
                            (s.badge_secure_input, false, true)
                        } else if self.config.enabled {
                            (s.badge_active, false, false)
                        } else {
                            (s.badge_muted, true, false)
                        };
                    let badge = ui.badge(badge_text);
                    if tone_warn {
                        badge.warning();
                    } else if !tone_muted {
                        badge.success();
                    }
                });

                ui.row().gap(6).items_center().children(|ui| {
                    if show_popout
                        && ui
                            .button(s.tip_popout)
                            .ghost()
                            .small()
                            .icon(IconName::ExternalLink)
                            .icon_only()
                            .tooltip(s.tip_popout)
                            .clicked()
                    {
                        self.open_panel_requested = true;
                    }
                    let mut enabled = self.config.enabled;
                    if ui.switch(&mut enabled, "").changed() {
                        self.set_enabled(enabled);
                    }
                });
            });
    }

    fn render_permission_banner(&mut self, ui: &mut Ui<'_>) {
        if self.permission == PermissionState::Granted {
            return;
        }
        let s = self.strings();
        ui.column()
            .w_fill()
            .p(10)
            .gap(8)
            .bg_muted()
            .rounded_md()
            .bordered()
            .children(|ui| {
                ui.row().gap(6).items_center().children(|ui| {
                    ui.icon(IconName::Shield);
                    ui.text(s.perm_title).text_sm();
                });
                ui.text(s.perm_body).text_sm().muted();
                ui.row().gap(6).children(|ui| {
                    if ui
                        .button(s.btn_input_monitoring)
                        .primary()
                        .small()
                        .clicked()
                    {
                        let state = request_input_permission();
                        self.permission = state;
                        if state != PermissionState::Granted {
                            open_input_monitoring_settings();
                        }
                        if let Some(listener) = &mut self.listener {
                            listener.recheck_permission();
                            self.permission = listener.permission_state();
                        }
                    }
                    if ui.button(s.btn_accessibility).outline().small().clicked() {
                        let state = request_accessibility_permission();
                        self.permission = state;
                        if state != PermissionState::Granted {
                            open_accessibility_settings();
                        }
                        if let Some(listener) = &mut self.listener {
                            listener.recheck_permission();
                            self.permission = listener.permission_state();
                        }
                    }
                });
                ui.row().gap(6).children(|ui| {
                    if ui
                        .button(s.btn_reveal_app)
                        .outline()
                        .small()
                        .icon(IconName::FolderOpen)
                        .clicked()
                    {
                        reveal_current_app_in_finder();
                    }
                    if ui
                        .button(s.btn_recheck)
                        .outline()
                        .small()
                        .icon(IconName::Refresh)
                        .clicked()
                        && let Some(listener) = &mut self.listener
                    {
                        listener.recheck_permission();
                        self.permission = listener.permission_state();
                    }
                });
            });
    }

    fn render_sounds_tab(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        let show_heatmap = self.config.show_heatmap;
        let now = Instant::now();
        let (clicked_key, total_presses, wpm, peak_wpm) =
            if let Ok(mut vis) = self.key_visual.lock() {
                let clicked = render_mini_keyboard(ui, &mut vis, self.config.enabled, show_heatmap);
                (
                    clicked,
                    vis.total_presses(),
                    vis.current_wpm(now),
                    vis.peak_wpm(),
                )
            } else {
                (None, 0, 0, 0)
            };
        if let Some(key) = clicked_key {
            self.audition_key(key);
        }

        if total_presses > 0 {
            ui.row().w_fill().items_center().px(2).children(|ui| {
                ui.text(format_args!(
                    "{}: {} · {}: {} · {}: {}",
                    s.stat_keys, total_presses, s.stat_wpm, wpm, s.stat_peak, peak_wpm
                ))
                .text_sm()
                .muted()
                .tabular_nums(true);
            });
        }

        let icon = if !self.config.enabled || self.volume_pct <= 0.5 {
            IconName::VolumeOff
        } else if self.volume_pct >= 65.0 {
            IconName::VolumeHigh
        } else {
            IconName::Volume
        };
        let mut toggle_mute = false;
        ui.row()
            .w_fill()
            .px(8)
            .py(6)
            .gap(8)
            .bg_muted()
            .rounded_md()
            .bordered()
            .items_center()
            .children(|ui| {
                if ui
                    .button(s.tip_mute_toggle)
                    .ghost()
                    .small()
                    .icon(icon)
                    .icon_only()
                    .tooltip(s.tip_mute_toggle)
                    .clicked()
                {
                    toggle_mute = true;
                }
                if ui
                    .slider(&mut self.volume_pct, 0.0_f32..=100.0)
                    .step(1.0)
                    .changed()
                {
                    self.config.volume = (self.volume_pct / 100.0).clamp(0.0, 1.0);
                    self.sync_audio_and_dispatcher();
                    self.config_dirty_at = Some(Instant::now());
                }
                ui.text(format_args!("{:.0}%", self.volume_pct))
                    .text_sm()
                    .muted()
                    .tabular_nums(true)
                    .w(36);
            });
        if toggle_mute {
            self.set_enabled(!self.config.enabled);
        }

        let s = self.strings();
        let theme = ui.theme();
        let mut pending_action: Option<(SoundSelection, RowAction)> = None;

        ui.scroll().w_fill().h_fill().children(|ui| {
            ui.column().w_fill().gap(5).children(|ui| {
                ui.text(s.group_bundled).text_sm().muted();
                for pack in &self.bundled_packs {
                    let sel = SoundSelection::Bundled(pack.id.clone());
                    let is_selected = self.config.active_sound == sel;
                    if let Some(act) = render_profile_row(
                        ui,
                        &theme,
                        &pack.name,
                        s.bundled_feel(&pack.id),
                        is_selected,
                        false,
                        s.tip_preview,
                        s.tip_remove,
                    ) {
                        pending_action = Some((sel, act));
                    }
                }

                if !self.installed_packs.is_empty() {
                    ui.row().pt(6).w_fill().children(|ui| {
                        ui.text(s.group_custom).text_sm().muted();
                    });
                    for pack in &self.installed_packs {
                        let sel = SoundSelection::CustomPack(pack.id.clone());
                        let is_selected = self.config.active_sound == sel;
                        let subtitle =
                            s.author_subtitle(pack.author.as_deref(), s.custom_pack_fallback);
                        if let Some(act) = render_profile_row(
                            ui,
                            &theme,
                            &pack.name,
                            &subtitle,
                            is_selected,
                            true,
                            s.tip_preview,
                            s.tip_remove,
                        ) {
                            pending_action = Some((sel, act));
                        }
                    }
                }
            });
        });

        if let Some((sel, act)) = pending_action {
            match act {
                RowAction::Select => self.select_sound(sel),
                RowAction::Preview => self.audition_sound(sel),
                RowAction::Remove => {
                    if let SoundSelection::CustomPack(id) = sel {
                        let name = self
                            .installed_packs
                            .iter()
                            .find(|p| p.id == id)
                            .map_or_else(|| id.clone(), |p| p.name.clone());
                        self.pending_remove_pack = Some((id, name));
                        ui.open_dialog(DIALOG_REMOVE_PACK);
                    }
                }
            }
        }
    }

    fn render_library_tab(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        let accent = ui.theme().accent;
        let hovering_files = ui.files_hovering();
        let drop_border = if hovering_files {
            accent
        } else {
            ui.theme().border
        };

        let mut scan_clicked = false;
        let mut pending_import: Option<PathBuf> = None;

        ui.scroll().w_fill().h_fill().children(|ui| {
            ui.column().w_fill().gap(8).children(|ui| {
                ui.column()
                    .w_fill()
                    .p(10)
                    .gap(8)
                    .bg_muted()
                    .rounded_md()
                    .border(1, drop_border)
                    .children(|ui| {
                        ui.row()
                            .w_fill()
                            .items_center()
                            .justify_between()
                            .children(|ui| {
                                ui.text(if hovering_files {
                                    s.drop_hint
                                } else {
                                    s.library_import_title
                                })
                                .text_sm();
                                if ui
                                    .button(s.btn_scan_downloads)
                                    .ghost()
                                    .small()
                                    .icon(IconName::Refresh)
                                    .clicked()
                                {
                                    scan_clicked = true;
                                }
                            });
                        ui.row().w_fill().gap(8).children(|ui| {
                            if ui
                                .button(s.btn_import_folder)
                                .outline()
                                .small()
                                .w(Sizing::FILL)
                                .icon(IconName::FolderOpen)
                                .clicked()
                            {
                                self.visibility.set_file_dialog_open(true);
                                ui.show_file_dialog(
                                    DIALOG_IMPORT_FOLDER,
                                    FileDialog::open_folder().title(s.dialog_folder_title),
                                );
                            }
                            if ui
                                .button(s.btn_import_zip)
                                .outline()
                                .small()
                                .w(Sizing::FILL)
                                .icon(IconName::FileArchive)
                                .clicked()
                            {
                                self.visibility.set_file_dialog_open(true);
                                ui.show_file_dialog(
                                    DIALOG_IMPORT_ZIP,
                                    FileDialog::open_file()
                                        .title(s.dialog_zip_title)
                                        .filter("Mechvibes Pack", &["zip"]),
                                );
                            }
                        });
                    });

                if !self.download_candidates.is_empty() {
                    ui.column()
                        .w_fill()
                        .p(10)
                        .gap(6)
                        .bg_muted()
                        .rounded_md()
                        .bordered()
                        .children(|ui| {
                            ui.text(s.ready_in_downloads).text_sm();
                            for cand in self.download_candidates.iter().take(4) {
                                ui.row()
                                    .w_fill()
                                    .items_center()
                                    .justify_between()
                                    .gap(6)
                                    .children(|ui| {
                                        ui.column().w(Sizing::FILL).gap(1).children(|ui| {
                                            ui.text(&cand.display_name).text_sm();
                                            let fallback = if cand.is_zip {
                                                s.archive_sub
                                            } else {
                                                s.folder_sub
                                            };
                                            let sub =
                                                s.author_subtitle(cand.author.as_deref(), fallback);
                                            ui.text(sub).text_sm().muted();
                                        });
                                        if ui.button(s.btn_import).primary().small().clicked() {
                                            pending_import = Some(cand.path.clone());
                                        }
                                    });
                            }
                        });
                }

                ui.column()
                    .w_fill()
                    .p(10)
                    .gap(5)
                    .bg_muted()
                    .rounded_md()
                    .bordered()
                    .children(|ui| {
                        ui.row()
                            .w_fill()
                            .items_center()
                            .justify_between()
                            .children(|ui| {
                                ui.text(s.hub_title).text_sm();
                                if ui
                                    .button(s.btn_browse_all)
                                    .ghost()
                                    .small()
                                    .icon(IconName::ExternalLink)
                                    .clicked()
                                {
                                    open_external_url(MECHVIBES_HUB_URL);
                                }
                            });

                        for item in COMMUNITY_PICKS {
                            let installed = self.installed_packs.iter().any(|p| {
                                p.id.contains(item.match_token)
                                    || p.name.to_lowercase().contains(item.match_token)
                            });
                            let sub = s.author_subtitle(Some(item.author), "");
                            ui.row()
                                .w_fill()
                                .py(3)
                                .items_center()
                                .justify_between()
                                .children(|ui| {
                                    ui.column().w(Sizing::FILL).gap(1).children(|ui| {
                                        ui.text(item.name).text_sm();
                                        ui.text(&sub).text_sm().muted();
                                    });
                                    if installed {
                                        ui.badge(s.badge_installed).success();
                                    } else if ui
                                        .button(s.btn_get)
                                        .outline()
                                        .small()
                                        .icon(IconName::ExternalLink)
                                        .clicked()
                                    {
                                        open_external_url(MECHVIBES_HUB_URL);
                                    }
                                });
                        }
                    });
            });
        });

        if scan_clicked {
            self.refresh_downloads();
            let s = self.strings();
            if self.download_candidates.is_empty() {
                self.status_notice = Some((s.no_downloads_found.to_string(), false));
            } else {
                let notice = s.found_downloads_notice(self.download_candidates.len());
                self.status_notice = Some((notice, false));
            }
        }
        if let Some(path) = pending_import {
            self.handle_import_path(&path);
        }
    }

    fn render_settings_tab(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        let mut theme_pref = self.config.theme;
        let mut theme_changed = false;
        let mut lang_pref = self.config.language;
        let mut lang_changed = false;
        let mut reset_stats_clicked = false;
        let total_presses = self.key_visual.lock().map_or(0, |vis| vis.total_presses());

        let lang_options = [
            (Language::System, s.lang_auto),
            (Language::ZhCn, s.lang_zh),
            (Language::En, s.lang_en),
        ];

        ui.scroll().w_fill().h_fill().children(|ui| {
            ui.column().w_fill().gap(8).children(|ui| {
                // General card
                ui.column()
                    .w_fill()
                    .p(10)
                    .gap(7)
                    .bg_muted()
                    .rounded_md()
                    .bordered()
                    .children(|ui| {
                        ui.text(s.section_general).text_sm();

                        ui.row()
                            .w_fill()
                            .items_center()
                            .justify_between()
                            .children(|ui| {
                                ui.text(s.appearance_label).text_sm().muted();
                                theme_changed =
                                    ui.segmented(&mut theme_pref).small().children(|group| {
                                        group.item(ThemePreference::System, s.theme_system);
                                        group.item(ThemePreference::Light, s.theme_light);
                                        group.item(ThemePreference::Dark, s.theme_dark);
                                    });
                            });

                        ui.separator();

                        ui.row()
                            .w_fill()
                            .items_center()
                            .justify_between()
                            .children(|ui| {
                                ui.text(s.language_label).text_sm().muted();
                                if ui
                                    .select(&mut lang_pref, &lang_options)
                                    .small()
                                    .w(116)
                                    .changed()
                                {
                                    lang_changed = true;
                                }
                            });

                        ui.separator();

                        ui.row()
                            .w_fill()
                            .items_center()
                            .justify_between()
                            .children(|ui| {
                                ui.text(s.launch_at_login).text_sm().muted();
                                if self.login_status == LoginItemStatus::Unavailable {
                                    ui.text(s.login_app_only).text_sm().muted();
                                } else {
                                    let mut login_enabled =
                                        self.login_status == LoginItemStatus::Enabled;
                                    if ui.switch(&mut login_enabled, "").changed() {
                                        match set_login_item_enabled(login_enabled) {
                                            Ok(status) => {
                                                self.login_status = status;
                                                if status == LoginItemStatus::RequiresApproval {
                                                    self.status_notice = Some((
                                                        s.login_approve_notice.to_string(),
                                                        false,
                                                    ));
                                                }
                                            }
                                            Err(err) => {
                                                self.status_notice = Some((err, true));
                                            }
                                        }
                                    }
                                }
                            });
                    });

                // Audio & Feel card
                ui.column()
                    .w_fill()
                    .p(10)
                    .gap(7)
                    .bg_muted()
                    .rounded_md()
                    .bordered()
                    .children(|ui| {
                        ui.text(s.section_audio).text_sm();

                        ui.row()
                            .w_fill()
                            .items_center()
                            .justify_between()
                            .children(|ui| {
                                ui.row().gap(6).items_center().children(|ui| {
                                    ui.icon(IconName::Headphones);
                                    ui.text(s.spatial_panning).text_sm().muted();
                                });
                                let mut pan = self.config.spatial_panning;
                                if ui.switch(&mut pan, "").changed() {
                                    self.config.spatial_panning = pan;
                                    self.sync_audio_and_dispatcher();
                                    self.save_config_now();
                                }
                            });

                        if self.config.spatial_panning {
                            ui.row().w_fill().gap(8).items_center().children(|ui| {
                                ui.text(s.stereo_width).text_sm().muted().w(84);
                                if ui
                                    .slider(&mut self.pan_width_pct, 0.0_f32..=100.0)
                                    .step(5.0)
                                    .changed()
                                {
                                    self.config.pan_width =
                                        (self.pan_width_pct / 100.0).clamp(0.0, 1.0);
                                    self.sync_audio_and_dispatcher();
                                    self.config_dirty_at = Some(Instant::now());
                                }
                                ui.text(format_args!("{:.0}%", self.pan_width_pct))
                                    .text_sm()
                                    .muted()
                                    .tabular_nums(true)
                                    .w(36);
                            });
                        }

                        ui.separator();

                        ui.row().w_fill().gap(8).items_center().children(|ui| {
                            ui.text(s.release_volume).text_sm().muted().w(84);
                            if ui
                                .slider(&mut self.release_volume_pct, 0.0_f32..=100.0)
                                .step(5.0)
                                .changed()
                            {
                                self.config.release_volume =
                                    (self.release_volume_pct / 100.0).clamp(0.0, 1.0);
                                self.sync_audio_and_dispatcher();
                                self.config_dirty_at = Some(Instant::now());
                            }
                            if self.release_volume_pct <= 1.0 {
                                ui.text(s.release_off).text_sm().muted().w(36);
                            } else {
                                ui.text(format_args!("{:.0}%", self.release_volume_pct))
                                    .text_sm()
                                    .muted()
                                    .tabular_nums(true)
                                    .w(36);
                            }
                        });

                        ui.separator();

                        ui.row()
                            .w_fill()
                            .items_center()
                            .justify_between()
                            .children(|ui| {
                                ui.text(s.dynamic_softening).text_sm().muted();
                                let mut soft = self.config.dynamic_softening;
                                if ui.switch(&mut soft, "").changed() {
                                    self.config.dynamic_softening = soft;
                                    self.sync_audio_and_dispatcher();
                                    self.save_config_now();
                                }
                            });
                    });

                // Keyboard & Stats card
                ui.column()
                    .w_fill()
                    .p(10)
                    .gap(7)
                    .bg_muted()
                    .rounded_md()
                    .bordered()
                    .children(|ui| {
                        ui.row()
                            .w_fill()
                            .items_center()
                            .justify_between()
                            .children(|ui| {
                                ui.text(s.section_visuals).text_sm();
                                if ui
                                    .button(s.btn_reset_stats)
                                    .ghost()
                                    .small()
                                    .icon(IconName::Refresh)
                                    .clicked()
                                {
                                    reset_stats_clicked = true;
                                }
                            });

                        ui.row()
                            .w_fill()
                            .items_center()
                            .justify_between()
                            .children(|ui| {
                                ui.text(s.key_heatmap).text_sm().muted();
                                let mut heatmap = self.config.show_heatmap;
                                if ui.switch(&mut heatmap, "").changed() {
                                    self.config.show_heatmap = heatmap;
                                    self.save_config_now();
                                }
                            });

                        ui.text(format_args!("{}: {total_presses}", s.stat_keys))
                            .text_sm()
                            .muted()
                            .tabular_nums(true);
                    });

                // About card
                ui.column()
                    .w_fill()
                    .p(10)
                    .gap(4)
                    .bg_muted()
                    .rounded_md()
                    .bordered()
                    .children(|ui| {
                        ui.text(s.section_about).text_sm();
                        ui.text("Tact 0.1.0").text_sm().muted();
                        ui.text(s.about_credits).text_sm().muted();
                    });
            });
        });

        if reset_stats_clicked && let Ok(mut vis) = self.key_visual.lock() {
            vis.reset_stats();
        }
        if theme_changed {
            self.set_theme_preference(theme_pref);
        }
        if lang_changed {
            self.set_language(lang_pref);
        }
    }

    fn handle_file_dialogs_and_drops(&mut self, ui: &mut Ui<'_>) {
        for key in [DIALOG_IMPORT_FOLDER, DIALOG_IMPORT_ZIP] {
            if let Some(outcome) = ui.file_dialog_outcome(key) {
                let chosen = match outcome {
                    FileDialogOutcome::Chosen(paths) => paths.first().cloned(),
                    FileDialogOutcome::Cancelled | FileDialogOutcome::Unavailable | _ => None,
                };
                self.visibility.set_file_dialog_open(false);
                if let Some(path) = chosen {
                    self.handle_import_path(&path);
                }
            }
        }
        if let Some(dropped) = ui.dropped_files().first().cloned() {
            self.handle_import_path(&dropped);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RowAction {
    Select,
    Preview,
    Remove,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_profile_row(
    ui: &mut Ui<'_>,
    theme: &Theme,
    title: &str,
    subtitle: &str,
    selected: bool,
    removable: bool,
    tip_preview: &str,
    tip_remove: &str,
) -> Option<RowAction> {
    let mut row = ui
        .row()
        .w_fill()
        .px(10)
        .py(6)
        .gap(6)
        .items_center()
        .justify_between()
        .rounded_md();
    if selected {
        row = row.bg_muted().border(1, theme.accent);
    } else {
        row = row.border(1, theme.border).hover(|s| s.bg(theme.muted));
    }

    let ((preview_clicked, remove_clicked), row_resp) = row.children_with_response(|ui| {
        ui.column().w(Sizing::FILL).gap(1).children(|ui| {
            ui.text(title).text_sm();
            ui.text(subtitle).text_sm().muted();
        });
        let mut p_clicked = false;
        let mut r_clicked = false;
        ui.row().gap(2).items_center().children(|ui| {
            if ui
                .button(tip_preview)
                .ghost()
                .small()
                .icon(IconName::Play)
                .icon_only()
                .tooltip(tip_preview)
                .clicked()
            {
                p_clicked = true;
            }
            if removable
                && ui
                    .button(tip_remove)
                    .ghost()
                    .small()
                    .icon(IconName::Trash)
                    .icon_only()
                    .tooltip(tip_remove)
                    .clicked()
            {
                r_clicked = true;
            }
        });
        (p_clicked, r_clicked)
    });

    if row_resp.hovered() {
        ui.set_cursor(CursorIcon::Pointer);
    }
    if preview_clicked {
        Some(RowAction::Preview)
    } else if remove_clicked {
        Some(RowAction::Remove)
    } else if row_resp.clicked() {
        Some(RowAction::Select)
    } else {
        None
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl TactApp {
    fn render_controls(&mut self, ui: &mut Ui<'_>, is_popover: bool, quit_requested: &mut bool) {
        self.render_header(ui, is_popover);
        self.render_permission_banner(ui);

        let s = self.strings();
        let tab_items = [
            (ActiveTab::Sounds, s.tab_sounds),
            (ActiveTab::Library, s.tab_library),
            (ActiveTab::Settings, s.tab_settings),
        ];
        ui.tabs(&mut self.active_tab, &tab_items);

        match self.active_tab {
            ActiveTab::Sounds => self.render_sounds_tab(ui),
            ActiveTab::Library => self.render_library_tab(ui),
            ActiveTab::Settings => self.render_settings_tab(ui),
        }

        if let Some((msg, is_err)) = &self.status_notice {
            let danger = ui.theme().danger;
            if *is_err {
                ui.text(msg).text_sm().text_color(danger);
            } else {
                ui.text(msg).text_sm().muted();
            }
        }

        ui.separator();
        let s = self.strings();
        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .children(|ui| {
                ui.text("v0.1.0").text_sm().muted();
                if ui
                    .button(s.btn_quit)
                    .ghost()
                    .small()
                    .icon(IconName::Power)
                    .clicked()
                {
                    *quit_requested = true;
                }
            });

        if let Some((pack_id, pack_name)) = self.pending_remove_pack.clone() {
            let s = self.strings();
            let confirmed = ui
                .alert_dialog(DIALOG_REMOVE_PACK, s.remove_dialog_title(&pack_name))
                .description(s.remove_dialog_desc)
                .cancel(s.btn_cancel)
                .confirm(s.btn_delete)
                .danger()
                .confirmed();
            if confirmed {
                self.pending_remove_pack = None;
                self.handle_remove_pack(&pack_id);
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl App for TactApp {
    fn update(&mut self, app: &mut AppControl<'_>) {
        let first_init = !self.initialized;
        self.init_runtime(app.waker());
        self.flush_debounced_config();

        if first_init && self.open_panel_on_start {
            self.open_panel(app);
        }

        if self.quit_requested {
            self.save_config_now();
            self.engine.suspend_now();
            app.quit();
            return;
        }

        if self.open_panel_requested {
            self.open_panel_requested = false;
            self.open_panel(app);
        }

        while let Some(perm) = self.perm_rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.permission = perm;
        }

        if app.reopened() || self.instance.activations().next().is_some() {
            self.open_panel(app);
        }

        let events: Vec<TrayEvent> = self
            .tray_rx
            .as_ref()
            .map(|rx| rx.try_iter().collect())
            .unwrap_or_default();

        for event in events {
            match event {
                TrayEvent::TogglePopover(anchor) => {
                    if self.visibility.on_tray_toggle(Instant::now()) {
                        self.show_popover_at(app, Some(anchor));
                    } else {
                        self.hide_popover(app);
                    }
                }
                TrayEvent::OpenPanel => {
                    self.open_panel(app);
                }
                TrayEvent::ToggleEnabled => {
                    self.set_enabled(!self.config.enabled);
                }
                TrayEvent::Quit => {
                    self.save_config_now();
                    self.engine.suspend_now();
                    app.quit();
                    return;
                }
            }
        }

        let panel_open = app.windows().contains(&Window::named(PANEL_WINDOW_KEY));
        self.ui_visible.store(
            self.visibility.is_visible() || panel_open,
            Ordering::Relaxed,
        );
    }

    fn ui(&mut self, ui: &mut Ui<'_>) {
        if self.theme_applied != Some(self.config.theme) {
            self.theme_applied = Some(self.config.theme);
            ui.set_themes(tact_light_theme(), tact_dark_theme());
            let appearance = match self.config.theme {
                ThemePreference::System => Appearance::System,
                ThemePreference::Light => Appearance::Light,
                ThemePreference::Dark => Appearance::Dark,
            };
            ui.set_appearance(appearance);
        }

        let is_popover = ui.window() == Window::named(POPOVER_WINDOW_KEY);

        if is_popover {
            if self.needs_window_config {
                self.needs_window_config = false;
                configure_popover_window();
                set_accessory_activation_policy();
                activate_app();
                ui.focus_window();
            }
            if let Some(anchor) = self.pending_anchor.take()
                && let Some(monitor) = ui.window_monitor()
            {
                let (x, y) = clamp_popover_position(
                    anchor,
                    (POPOVER_WIDTH, POPOVER_HEIGHT),
                    monitor.work_area,
                );
                ui.set_window_position(x, y);
            }
        }

        self.handle_file_dialogs_and_drops(ui);
        self.flush_debounced_config();

        if is_popover {
            let should_hide = ui.key_pressed(Key::Escape)
                || (!ui.window_focused() && self.visibility.on_focus_lost(Instant::now()));
            if should_hide {
                if ui.key_pressed(Key::Escape) {
                    self.visibility.hide();
                }
                self.save_config_now();
                ui.hide_window();
                return;
            }
        }

        let mut quit_requested = false;
        if is_popover {
            ui.column()
                .size(Sizing::FILL, Sizing::FILL)
                .p(8)
                .children(|ui| {
                    ui.column()
                        .size(Sizing::FILL, Sizing::FILL)
                        .bg_surface()
                        .rounded_lg()
                        .bordered()
                        .shadow_lg()
                        .p(12)
                        .gap(10)
                        .children(|ui| {
                            self.render_controls(ui, true, &mut quit_requested);
                        });
                });
        } else {
            ui.column()
                .size(Sizing::FILL, Sizing::FILL)
                .bg_surface()
                .p(16)
                .gap(10)
                .children(|ui| {
                    self.render_controls(ui, false, &mut quit_requested);
                });
        }

        if self.open_panel_requested
            && let Some(waker) = &self.waker
        {
            waker.wake();
        }

        if quit_requested {
            self.quit_requested = true;
            self.ui_visible.store(false, Ordering::Relaxed);
            self.save_config_now();
            self.engine.suspend_now();
            ui.close_window();
            if let Some(waker) = &self.waker {
                waker.wake();
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn sanitize_selection(
    mut config: AppConfig,
    bundled: &[InstalledPack],
    installed: &[InstalledPack],
) -> AppConfig {
    let fallback = || {
        let id = bundled
            .first()
            .map_or_else(|| DEFAULT_BUNDLED_PACK_ID.to_string(), |p| p.id.clone());
        SoundSelection::Bundled(id)
    };

    match &config.active_sound {
        SoundSelection::Bundled(id) => {
            if !bundled.iter().any(|p| p.id == *id) {
                config.active_sound = fallback();
            }
        }
        SoundSelection::CustomPack(id) => {
            if !installed.iter().any(|p| p.id == *id) {
                config.active_sound = fallback();
            }
        }
    }
    config.sanitized()
}
