#![deny(unsafe_code)]
//! Pure-CPU `cpui` menu bar popover UI for Tact.

pub mod keyboard;
pub mod popover;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use cpui::{
    App, AppControl, CursorIcon, FileDialog, FileDialogOutcome, IconName, Key, Options, Sizing,
    Theme, Ui, Waker, Window,
};
use cpui_desktop::SingleInstance;
use tact_audio::{
    AudioEngine, DownloadPackCandidate, InstalledPack, import_sound_pack, remove_installed_pack,
    scan_downloads_for_packs, scan_installed_packs,
};
use tact_core::{
    AppConfig, BuiltinProfile, ConfigStore, EventDispatcher, KeyAction, KeyListener, ListenerEvent,
    PermissionState, PhysicalKey, SoundSelection, SoundTrigger, TrayAnchor, TrayEvent, TrayHost,
};
use tact_platform::{
    LoginItemStatus, PlatformKeyListener, PlatformTrayHost, WorkspaceResetGuard, activate_app,
    check_input_permission, configure_popover_window, is_secure_input_enabled, login_item_status,
    open_accessibility_settings, open_external_url, open_input_monitoring_settings,
    request_accessibility_permission, request_input_permission, reveal_current_app_in_finder,
    set_accessory_activation_policy, set_login_item_enabled,
};

use crate::keyboard::{KeyVisualState, render_mini_keyboard};

use crate::popover::{
    POPOVER_HEIGHT, POPOVER_WIDTH, PopoverVisibility, clamp_popover_position,
    initial_anchor_position,
};

const POPOVER_WINDOW_KEY: &str = "popover";
const PANEL_WINDOW_KEY: &str = "panel";
const DIALOG_IMPORT_FOLDER: &str = "import_folder";
const DIALOG_IMPORT_ZIP: &str = "import_zip";
const CONFIG_DEBOUNCE: Duration = Duration::from_millis(220);
const MECHVIBES_HUB_URL: &str = "https://mechvibes.com/sound-packs";

struct CommunityPackPlaceholder {
    name: &'static str,
    author: &'static str,
    match_token: &'static str,
}

const COMMUNITY_PICKS: &[CommunityPackPlaceholder] = &[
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

/// Launches the Tact menu bar application using `cpui::run_in_background`.
///
/// When `open_panel_on_start` is `true`, opens the independent control panel window on startup
/// while still keeping Tact resident in the macOS menu bar after the window is closed.
///
/// # Errors
///
/// Returns an error string if the `cpui` event loop fails to initialize.
pub fn run_app(
    store: ConfigStore,
    instance: SingleInstance,
    open_panel_on_start: bool,
) -> Result<(), String> {
    let config = store.load().unwrap_or_default();
    let app = TactApp::new(store, config, instance, open_panel_on_start);
    cpui::run_in_background(Options::new("Tact"), app).map_err(|e| e.to_string())
}

struct TactApp {
    store: ConfigStore,
    config: AppConfig,
    dispatcher: Arc<Mutex<EventDispatcher>>,
    engine: Arc<AudioEngine>,
    installed_packs: Vec<InstalledPack>,
    download_candidates: Vec<DownloadPackCandidate>,
    show_community_hub: bool,
    permission: PermissionState,
    login_status: LoginItemStatus,
    volume_pct: f32,
    tuner_click_pct: f32,
    tuner_thock_pct: f32,
    tuner_release_pct: f32,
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
    initialized: bool,
    open_panel_on_start: bool,
    open_panel_requested: bool,
    popover_opened: bool,
    quit_requested: bool,
    waker: Option<Waker>,
}

impl TactApp {
    fn new(
        store: ConfigStore,
        config: AppConfig,
        instance: SingleInstance,
        open_panel_on_start: bool,
    ) -> Self {
        let sounds_dir = store.sounds_dir();
        let installed_packs = scan_installed_packs(&sounds_dir);
        let validated_config = sanitize_selection(config, &installed_packs);

        let dispatcher = Arc::new(Mutex::new(EventDispatcher::new(
            validated_config.enabled,
            validated_config.spatial_panning,
            validated_config.volume,
            validated_config.acoustic_params,
        )));
        let engine = Arc::new(AudioEngine::start(
            Some(sounds_dir),
            validated_config.active_sound.clone(),
            validated_config.acoustic_params,
        ));
        let volume_pct = (validated_config.volume * 100.0).round();
        let params = validated_config.acoustic_params;
        let permission = check_input_permission();
        let login_status = login_item_status();

        let mut app = Self {
            store,
            config: validated_config,
            dispatcher,
            engine,
            installed_packs,
            download_candidates: Vec::new(),
            show_community_hub: false,
            permission,
            login_status,
            volume_pct,
            tuner_click_pct: (params.click * 100.0).round(),
            tuner_thock_pct: (params.thock * 100.0).round(),
            tuner_release_pct: (params.release * 100.0).round(),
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
        self.tray = PlatformTrayHost::install(tray_tx, move || tray_waker.wake());
        if let Some(tray) = &mut self.tray {
            tray.set_active(self.config.enabled);
        }
        self.tray_rx = Some(tray_rx);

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
            d.set_params(self.config.acoustic_params);
        }
        self.engine.set_source(
            self.config.active_sound.clone(),
            self.config.acoustic_params,
        );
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

    fn select_sound(&mut self, selection: SoundSelection) {
        let params = match &selection {
            SoundSelection::Builtin(p) => self.config.params_for(*p),
            SoundSelection::CustomPack(_) => self.config.acoustic_params,
        };
        self.config.active_sound = selection;
        self.config.acoustic_params = params;
        self.sync_tuner_sliders(params);
        self.sync_audio_and_dispatcher();
        self.save_config_now();
    }

    fn sync_tuner_sliders(&mut self, params: tact_core::AcousticParams) {
        self.tuner_click_pct = (params.click * 100.0).round();
        self.tuner_thock_pct = (params.thock * 100.0).round();
        self.tuner_release_pct = (params.release * 100.0).round();
    }

    fn audition_key(&self, key: PhysicalKey) {
        let pan = if self.config.spatial_panning {
            key.panning()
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
            params: self.config.acoustic_params,
        });
    }

    fn audition_sound(&self, selection: SoundSelection) {
        let params = match &selection {
            SoundSelection::Builtin(p) => self.config.params_for(*p),
            SoundSelection::CustomPack(_) => self.config.acoustic_params,
        };
        self.engine.play_cadence_preview(
            selection,
            params,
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
                self.status_notice = Some((format!("Imported \"{id}\""), false));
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
                    self.select_sound(SoundSelection::Builtin(BuiltinProfile::Thock));
                }
                self.status_notice = Some((format!("Removed \"{id}\""), false));
            }
            Err(err) => {
                self.status_notice = Some((err, true));
            }
        }
    }

    fn refresh_system_state(&mut self) {
        self.login_status = login_item_status();
        self.installed_packs = scan_installed_packs(&self.store.sounds_dir());
        self.refresh_downloads();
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
                    .size(380, 670)
                    .min_size(340, 560)
                    .resizable(true)
                    .centered(),
            );
        }
        activate_app();
    }

    fn render_header(&mut self, ui: &mut Ui<'_>, show_popout: bool) {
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
                            ("Needs Access", false, true)
                        } else if is_secure_input_enabled() {
                            ("Secure Input", false, true)
                        } else if self.config.enabled {
                            ("Active", false, false)
                        } else {
                            ("Muted", true, false)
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
                            .button("Open Panel")
                            .ghost()
                            .small()
                            .icon(IconName::ExternalLink)
                            .icon_only()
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
                    ui.text("Input Monitoring required").text_sm();
                });
                ui.text(
                    "Grant Input Monitoring (or Accessibility) so Tact can hear global keystrokes. Tact only reads physical keycodes, never typed text or passwords.",
                )
                .text_sm()
                .muted();
                ui.row().gap(6).children(|ui| {
                    if ui.button("Input Monitoring").primary().small().clicked() {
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
                    if ui.button("Accessibility").outline().small().clicked() {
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
                        .button("Reveal App")
                        .outline()
                        .small()
                        .icon(IconName::FolderOpen)
                        .clicked()
                    {
                        reveal_current_app_in_finder();
                    }
                    if ui
                        .button("Re-check")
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

    fn render_keyboard_section(&mut self, ui: &mut Ui<'_>) {
        let clicked_key = if let Ok(mut vis) = self.key_visual.lock() {
            render_mini_keyboard(ui, &mut vis, self.config.enabled)
        } else {
            None
        };
        if let Some(key) = clicked_key {
            self.audition_key(key);
        }
    }

    fn render_volume_section(&mut self, ui: &mut Ui<'_>) {
        let icon = if !self.config.enabled || self.volume_pct <= 0.5 {
            IconName::VolumeOff
        } else if self.volume_pct >= 65.0 {
            IconName::VolumeHigh
        } else {
            IconName::Volume
        };

        ui.column().w_fill().gap(6).children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.row().gap(6).items_center().children(|ui| {
                        ui.icon(icon);
                        ui.text("Volume").text_sm();
                    });
                    ui.text(format_args!("{:.0}%", self.volume_pct))
                        .text_sm()
                        .muted()
                        .tabular_nums(true);
                });
            if ui
                .slider(&mut self.volume_pct, 0.0_f32..=100.0)
                .step(1.0)
                .changed()
            {
                self.config.volume = (self.volume_pct / 100.0).clamp(0.0, 1.0);
                self.sync_audio_and_dispatcher();
                self.config_dirty_at = Some(Instant::now());
            }
        });
    }

    fn render_sound_profiles(&mut self, ui: &mut Ui<'_>, is_popover: bool) {
        let theme = ui.theme();
        let mut pending_action: Option<(SoundSelection, RowAction)> = None;
        let list_h = if is_popover { 140.0 } else { 190.0 };

        ui.column().w_fill().gap(6).children(|ui| {
            ui.text("Sound Profile").text_sm().muted();

            ui.scroll().w_fill().h(list_h).children(|ui| {
                ui.column().w_fill().gap(5).children(|ui| {
                    for profile in BuiltinProfile::ALL {
                        let sel = SoundSelection::Builtin(profile);
                        let is_selected = self.config.active_sound == sel;
                        if let Some(act) = render_profile_row(
                            ui,
                            &theme,
                            profile.display_name(),
                            profile.subtitle(),
                            is_selected,
                            false,
                        ) {
                            pending_action = Some((sel, act));
                        }
                    }

                    for pack in &self.installed_packs {
                        let sel = SoundSelection::CustomPack(pack.id.clone());
                        let is_selected = self.config.active_sound == sel;
                        let subtitle = pack
                            .author
                            .as_deref()
                            .map_or_else(|| "Mechvibes pack".to_string(), |a| format!("by {a}"));
                        if let Some(act) =
                            render_profile_row(ui, &theme, &pack.name, &subtitle, is_selected, true)
                        {
                            pending_action = Some((sel, act));
                        }
                    }
                });
            });
        });

        if let Some((sel, act)) = pending_action {
            match act {
                RowAction::Select => self.select_sound(sel),
                RowAction::Preview => self.audition_sound(sel),
                RowAction::Remove => {
                    if let SoundSelection::CustomPack(id) = sel {
                        self.handle_remove_pack(&id);
                    }
                }
            }
        }
    }

    fn render_switch_tuner(&mut self, ui: &mut Ui<'_>) {
        let SoundSelection::Builtin(profile) = self.config.active_sound else {
            return;
        };

        ui.column()
            .w_fill()
            .p(8)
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
                        ui.text("Switch Tuner").text_sm();
                        if ui
                            .button("Reset")
                            .ghost()
                            .small()
                            .icon(IconName::Refresh)
                            .clicked()
                        {
                            self.config.reset_params_for(profile);
                            let defaults = self.config.params_for(profile);
                            self.sync_tuner_sliders(defaults);
                            self.sync_audio_and_dispatcher();
                            self.save_config_now();
                        }
                    });

                let mut changed = false;
                changed |= render_tuner_row(ui, "Click", &mut self.tuner_click_pct);
                changed |= render_tuner_row(ui, "Thock", &mut self.tuner_thock_pct);
                changed |= render_tuner_row(ui, "Release", &mut self.tuner_release_pct);

                if changed {
                    let params = tact_core::AcousticParams {
                        click: (self.tuner_click_pct / 100.0).clamp(0.0, 1.0),
                        thock: (self.tuner_thock_pct / 100.0).clamp(0.0, 1.0),
                        release: (self.tuner_release_pct / 100.0).clamp(0.0, 1.0),
                    };
                    self.config.set_params_for(profile, params);
                    self.sync_audio_and_dispatcher();
                    self.config_dirty_at = Some(Instant::now());
                }
            });
    }

    fn render_spatial_and_import(&mut self, ui: &mut Ui<'_>) {
        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .children(|ui| {
                ui.row().gap(6).items_center().children(|ui| {
                    ui.icon(IconName::Headphones);
                    ui.text("Spatial Panning").text_sm();
                });
                let mut pan = self.config.spatial_panning;
                if ui.switch(&mut pan, "").changed() {
                    self.config.spatial_panning = pan;
                    self.sync_audio_and_dispatcher();
                    self.save_config_now();
                }
            });

        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .children(|ui| {
                ui.text("Launch at Login").text_sm();
                if self.login_status == LoginItemStatus::Unavailable {
                    ui.text("Tact.app only").text_sm().muted();
                } else {
                    let mut login_enabled = self.login_status == LoginItemStatus::Enabled;
                    if ui.switch(&mut login_enabled, "").changed() {
                        match set_login_item_enabled(login_enabled) {
                            Ok(status) => {
                                self.login_status = status;
                                if status == LoginItemStatus::RequiresApproval {
                                    self.status_notice = Some((
                                        "Approve Tact in System Settings -> Login Items"
                                            .to_string(),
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

        if ui.files_hovering() {
            let accent = ui.theme().accent;
            ui.row()
                .w_fill()
                .p(8)
                .bg_muted()
                .rounded_md()
                .border(1, accent)
                .children(|ui| {
                    ui.text("Drop Mechvibes folder or .zip to import").text_sm();
                });
        }

        ui.column().w_fill().gap(6).children(|ui| {
            ui.row().w_fill().gap(8).children(|ui| {
                if ui
                    .button("Import Folder")
                    .outline()
                    .small()
                    .w(Sizing::FILL)
                    .icon(IconName::FolderOpen)
                    .clicked()
                {
                    self.visibility.set_file_dialog_open(true);
                    ui.show_file_dialog(
                        DIALOG_IMPORT_FOLDER,
                        FileDialog::open_folder().title("Select Mechvibes Pack Folder"),
                    );
                }
                if ui
                    .button("Import .zip")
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
                            .title("Select Mechvibes .zip Archive")
                            .filter("Mechvibes Pack", &["zip"]),
                    );
                }
            });

            ui.row().w_fill().gap(8).children(|ui| {
                if ui
                    .button("Sound Hub")
                    .outline()
                    .small()
                    .w(Sizing::FILL)
                    .icon(IconName::ExternalLink)
                    .clicked()
                {
                    self.show_community_hub = !self.show_community_hub;
                }
                if ui
                    .button("Scan Downloads")
                    .outline()
                    .small()
                    .w(Sizing::FILL)
                    .icon(IconName::Refresh)
                    .clicked()
                {
                    self.refresh_downloads();
                    if self.download_candidates.is_empty() {
                        self.status_notice =
                            Some(("No Mechvibes packs found in ~/Downloads".to_string(), false));
                    } else {
                        let count = self.download_candidates.len();
                        self.status_notice = Some((
                            format!("Found {count} pack(s) ready in ~/Downloads"),
                            false,
                        ));
                    }
                }
            });

            if self.show_community_hub {
                ui.column()
                    .w_fill()
                    .p(8)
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
                                ui.text("Mechvibes Community Packs").text_sm();
                                if ui
                                    .button("Browse All")
                                    .ghost()
                                    .small()
                                    .icon(IconName::ExternalLink)
                                    .clicked()
                                {
                                    open_external_url(MECHVIBES_HUB_URL);
                                }
                            });
                        ui.text("Opens official Mechvibes Hub in browser. Download a .zip, then click Scan Downloads or drop it here.")
                            .text_sm()
                            .muted();

                        for item in COMMUNITY_PICKS {
                            let installed = self.installed_packs.iter().any(|p| {
                                p.id.contains(item.match_token)
                                    || p.name.to_lowercase().contains(item.match_token)
                            });
                            ui.row()
                                .w_fill()
                                .py(2)
                                .items_center()
                                .justify_between()
                                .children(|ui| {
                                    ui.column().w(Sizing::FILL).gap(1).children(|ui| {
                                        ui.text(item.name).text_sm();
                                        ui.text(format_args!("by {}", item.author))
                                            .text_sm()
                                            .muted();
                                    });
                                    if installed {
                                        ui.badge("Installed").success();
                                    } else if ui
                                        .button("Get")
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
            }

            let mut pending_import: Option<PathBuf> = None;
            if !self.download_candidates.is_empty() {
                ui.column()
                    .w_fill()
                    .p(8)
                    .gap(4)
                    .bg_muted()
                    .rounded_md()
                    .bordered()
                    .children(|ui| {
                        ui.text("Ready in ~/Downloads").text_sm();
                        for cand in self.download_candidates.iter().take(3) {
                            ui.row()
                                .w_fill()
                                .items_center()
                                .justify_between()
                                .gap(6)
                                .children(|ui| {
                                    ui.column().w(Sizing::FILL).gap(1).children(|ui| {
                                        ui.text(&cand.display_name).text_sm();
                                        let sub = cand.author.as_deref().map_or_else(
                                            || {
                                                if cand.is_zip {
                                                    ".zip archive".to_string()
                                                } else {
                                                    "Pack folder".to_string()
                                                }
                                            },
                                            |a| format!("by {a}"),
                                        );
                                        ui.text(sub).text_sm().muted();
                                    });
                                    if ui.button("Import").primary().small().clicked() {
                                        pending_import = Some(cand.path.clone());
                                    }
                                });
                        }
                    });
            }
            if let Some(path) = pending_import {
                self.handle_import_path(&path);
            }

            if let Some((msg, is_err)) = &self.status_notice {
                let danger = ui.theme().danger;
                if *is_err {
                    ui.text(msg).text_sm().text_color(danger);
                } else {
                    ui.text(msg).text_sm().muted();
                }
            }
        });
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

fn render_tuner_row(ui: &mut Ui<'_>, label: &str, value_pct: &mut f32) -> bool {
    let mut changed = false;
    ui.row().w_fill().gap(8).items_center().children(|ui| {
        ui.text(label).text_sm().muted().w(52);
        if ui.slider(value_pct, 0.0_f32..=100.0).step(1.0).changed() {
            changed = true;
        }
        ui.text(format_args!("{:.0}%", *value_pct))
            .text_sm()
            .muted()
            .tabular_nums(true)
            .w(34);
    });
    changed
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RowAction {
    Select,
    Preview,
    Remove,
}

fn render_profile_row(
    ui: &mut Ui<'_>,
    theme: &Theme,
    title: &str,
    subtitle: &str,
    selected: bool,
    removable: bool,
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
                .button("Preview")
                .ghost()
                .small()
                .icon(IconName::Play)
                .icon_only()
                .clicked()
            {
                p_clicked = true;
            }
            if removable
                && ui
                    .button("Remove")
                    .ghost()
                    .small()
                    .icon(IconName::Trash)
                    .icon_only()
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

impl TactApp {
    fn render_controls(&mut self, ui: &mut Ui<'_>, show_popout: bool, quit_requested: &mut bool) {
        self.render_header(ui, show_popout);
        self.render_permission_banner(ui);
        self.render_keyboard_section(ui);
        self.render_volume_section(ui);
        ui.separator();
        self.render_sound_profiles(ui, show_popout);
        self.render_switch_tuner(ui);
        ui.separator();
        self.render_spatial_and_import(ui);
        ui.spacer();
        ui.separator();
        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .children(|ui| {
                ui.text("Local only · Zero telemetry").text_sm().muted();
                if ui
                    .button("Quit")
                    .ghost()
                    .small()
                    .icon(IconName::Power)
                    .clicked()
                {
                    *quit_requested = true;
                }
            });
    }
}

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
                    ui.scroll()
                        .w_fill()
                        .h_fill()
                        .bg_surface()
                        .rounded_lg()
                        .bordered()
                        .shadow_lg()
                        .p(12)
                        .children(|ui| {
                            ui.column().w_fill().gap(8).children(|ui| {
                                self.render_controls(ui, true, &mut quit_requested);
                            });
                        });
                });
        } else {
            ui.scroll()
                .size(Sizing::FILL, Sizing::FILL)
                .bg_surface()
                .p(16)
                .children(|ui| {
                    ui.column().w_fill().gap(10).children(|ui| {
                        self.render_controls(ui, false, &mut quit_requested);
                    });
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

fn sanitize_selection(mut config: AppConfig, installed: &[InstalledPack]) -> AppConfig {
    if let SoundSelection::CustomPack(id) = &config.active_sound
        && !installed.iter().any(|p| p.id == *id)
    {
        config.active_sound = SoundSelection::Builtin(BuiltinProfile::Thock);
    }
    config.sanitized()
}
