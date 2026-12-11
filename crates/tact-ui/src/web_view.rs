//! In-memory WebAssembly / offscreen `cpui::App` running Tact's real UI and dispatcher.

use cpui::{App, Appearance, IconName, Sizing, Ui};
use serde::Serialize;
use tact_core::{
    AppConfig, EventDispatcher, Instant, KeyAction, KeyEvent, Language, PhysicalKey,
    SoundSelection, ThemePreference,
};

use crate::i18n::{Strings, resolve_language};
use crate::keyboard::{KeyVisualState, render_mini_keyboard};
use crate::{
    ActiveTab, COMMUNITY_PICKS, MECHVIBES_HUB_URL, RowAction, render_profile_row, tact_dark_theme,
    tact_light_theme,
};

/// Logical width of Tact's embedded WebAssembly popover canvas.
pub const WEB_PANEL_WIDTH: f32 = 332.0;
/// Logical height of Tact's embedded WebAssembly popover canvas.
pub const WEB_PANEL_HEIGHT: f32 = 514.0;

struct BundledMeta {
    id: &'static str,
    name: &'static str,
}

const BUNDLED_PACKS: &[BundledMeta] = &[
    BundledMeta {
        id: "eg-oreo",
        name: "Everglide Oreo",
    },
    BundledMeta {
        id: "eg-crystal-purple",
        name: "Everglide Crystal Purple",
    },
    BundledMeta {
        id: "topre-purple-hybrid-pbt",
        name: "Topre Purple Hybrid PBT",
    },
    BundledMeta {
        id: "cherrymx-brown-pbt",
        name: "Cherry MX Brown PBT",
    },
    BundledMeta {
        id: "cherrymx-blue-pbt",
        name: "Cherry MX Blue PBT",
    },
];

/// Audio trigger emitted by Tact's Rust [`EventDispatcher`] or UI audition buttons.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WebAudioEvent {
    /// Play a single physical key down/up sample using the Web Audio decoder.
    Key {
        /// DOM `KeyboardEvent.code` string.
        code: &'static str,
        /// `"down"` or `"up"`.
        action: &'static str,
        /// Active bundled pack id.
        pack_id: String,
        /// Final computed gain (`0.0..=1.0`) from `EventDispatcher`.
        gain: f32,
        /// Final stereo pan (`-1.0..=1.0`) scaled by `pan_width`.
        pan: f32,
        /// Whether this stroke came from OS key auto-repeat.
        is_repeat: bool,
    },
    /// Play a multi-keystroke preview cadence for `pack_id`.
    Cadence {
        /// Selected bundled pack id.
        pack_id: String,
        /// Master preview volume.
        volume: f32,
        /// Whether stereo panning is active.
        spatial_panning: bool,
    },
}

/// Live snapshot of [`TactWebApp`] state synchronized to the website playground.
#[derive(Debug, Clone, Serialize)]
pub struct WebStateSnapshot {
    /// Whether sound playback is enabled.
    pub enabled: bool,
    /// Active bundled sound pack id.
    pub pack_id: String,
    /// Master volume (`0.0..=1.0`).
    pub volume: f32,
    /// Whether spatial left-right panning is active.
    pub spatial_panning: bool,
    /// Key-up release volume (`0.0..=1.0`).
    pub release_volume: f32,
    /// Whether heatmap highlighting is enabled.
    pub show_heatmap: bool,
    /// Total non-repeat keystrokes observed in this session.
    pub keystroke_count: u64,
    /// Current 10-second rolling WPM.
    pub wpm: u32,
    /// Most recent DOM `KeyboardEvent.code`.
    pub last_code: String,
    /// Most recent stereo pan value (`-0.25..=0.25`).
    pub last_pan: f32,
    /// Effective dark appearance flag for the UI.
    pub dark_mode: bool,
}

/// Interactive Tact control-panel `cpui::App` compiled for browser `<canvas>` hosts.
pub struct TactWebApp {
    config: AppConfig,
    dispatcher: EventDispatcher,
    key_visual: KeyVisualState,
    active_tab: ActiveTab,
    system_dark: bool,
    system_zh: bool,
    volume_pct: f32,
    release_volume_pct: f32,
    pan_width_pct: f32,
    theme_applied: Option<ThemePreference>,
    status_notice: Option<String>,
    pending_audio: Vec<WebAudioEvent>,
    pending_open_url: Option<String>,
    last_code: String,
    last_pan: f32,
}

impl TactWebApp {
    /// Creates a new interactive web instance with initial OS dark-mode and language hints.
    #[must_use]
    pub fn new(system_dark: bool, system_zh: bool) -> Self {
        let mut config = AppConfig {
            theme: if system_dark {
                ThemePreference::System
            } else {
                ThemePreference::Dark
            },
            ..AppConfig::default()
        };
        if system_zh {
            config.language = Language::ZhCn;
        }
        let mut dispatcher =
            EventDispatcher::new(config.enabled, config.spatial_panning, config.volume);
        dispatcher.set_release_volume(config.release_volume);
        dispatcher.set_pan_width(config.pan_width);
        dispatcher.set_dynamic_softening(config.dynamic_softening);

        Self {
            volume_pct: (config.volume * 100.0).round(),
            release_volume_pct: (config.release_volume * 100.0).round(),
            pan_width_pct: (config.pan_width * 100.0).round(),
            config,
            dispatcher,
            key_visual: KeyVisualState::default(),
            active_tab: ActiveTab::Sounds,
            system_dark,
            system_zh,
            theme_applied: None,
            status_notice: None,
            pending_audio: Vec::new(),
            pending_open_url: None,
            last_code: "Space".to_string(),
            last_pan: 0.0,
        }
    }

    /// Updates the browser dark-mode preference hint used when appearance is set to `System`.
    pub fn set_system_dark(&mut self, dark: bool) {
        if self.system_dark != dark {
            self.system_dark = dark;
            if self.config.theme == ThemePreference::System {
                self.theme_applied = None;
            }
        }
    }

    /// Switches interface language from the outer page route (`"zh-CN"` vs `"en"`).
    pub fn set_locale(&mut self, zh: bool) {
        self.system_zh = zh;
        self.config.language = if zh { Language::ZhCn } else { Language::En };
    }

    /// Processes a physical key press coming from the browser DOM or demo sequence.
    pub fn handle_key_down(&mut self, key: PhysicalKey, is_repeat: bool) {
        let now = Instant::now();
        self.key_visual.on_event(key, KeyAction::Down, now);
        self.last_code = key.web_code().to_string();
        self.last_pan = if self.config.spatial_panning {
            key.panning() * self.config.pan_width
        } else {
            0.0
        };

        if let Some(trigger) = self.dispatcher.handle_event(
            KeyEvent {
                key,
                action: KeyAction::Down,
                is_repeat,
            },
            now,
        ) {
            self.pending_audio.push(WebAudioEvent::Key {
                code: trigger.key.web_code(),
                action: "down",
                pack_id: self.active_pack_id().to_string(),
                gain: trigger.volume,
                pan: trigger.pan,
                is_repeat: trigger.is_repeat,
            });
        }
    }

    /// Processes a physical key release coming from the browser DOM or demo sequence.
    pub fn handle_key_up(&mut self, key: PhysicalKey) {
        let now = Instant::now();
        self.key_visual.on_event(key, KeyAction::Up, now);
        if let Some(trigger) = self.dispatcher.handle_event(
            KeyEvent {
                key,
                action: KeyAction::Up,
                is_repeat: false,
            },
            now,
        ) {
            self.pending_audio.push(WebAudioEvent::Key {
                code: trigger.key.web_code(),
                action: "up",
                pack_id: self.active_pack_id().to_string(),
                gain: trigger.volume,
                pan: trigger.pan,
                is_repeat: false,
            });
        }
    }

    /// Clears pressed key tracking (call when the browser tab or window loses focus).
    pub fn reset_pressed(&mut self) {
        self.dispatcher.reset_pressed();
        self.key_visual.reset();
    }

    /// Takes all queued audio events produced since the previous drain.
    pub fn drain_audio_events(&mut self) -> Vec<WebAudioEvent> {
        std::mem::take(&mut self.pending_audio)
    }

    /// Takes a pending external URL open request triggered from inside the Library tab.
    pub fn take_open_url(&mut self) -> Option<String> {
        self.pending_open_url.take()
    }

    /// Returns the live state snapshot synced with the website hero keyboard.
    #[must_use]
    pub fn state_snapshot(&mut self) -> WebStateSnapshot {
        let now = Instant::now();
        let dark_mode = match self.config.theme {
            ThemePreference::System => self.system_dark,
            ThemePreference::Light => false,
            ThemePreference::Dark => true,
        };
        WebStateSnapshot {
            enabled: self.config.enabled,
            pack_id: self.active_pack_id().to_string(),
            volume: self.config.volume,
            spatial_panning: self.config.spatial_panning,
            release_volume: self.config.release_volume,
            show_heatmap: self.config.show_heatmap,
            keystroke_count: self.key_visual.total_presses(),
            wpm: self.key_visual.current_wpm(now),
            last_code: self.last_code.clone(),
            last_pan: self.last_pan,
            dark_mode,
        }
    }

    fn active_pack_id(&self) -> &str {
        match &self.config.active_sound {
            SoundSelection::Bundled(id) => id.as_str(),
            SoundSelection::CustomPack(_) => "eg-oreo",
        }
    }

    fn strings(&self) -> &'static Strings {
        Strings::for_lang(resolve_language(self.config.language, self.system_zh))
    }

    fn sync_dispatcher(&mut self) {
        self.dispatcher.set_enabled(self.config.enabled);
        self.dispatcher
            .set_spatial_panning(self.config.spatial_panning);
        self.dispatcher.set_volume(self.config.volume);
        self.dispatcher
            .set_release_volume(self.config.release_volume);
        self.dispatcher.set_pan_width(self.config.pan_width);
        self.dispatcher
            .set_dynamic_softening(self.config.dynamic_softening);
    }

    fn audition_key(&mut self, key: PhysicalKey) {
        let now = Instant::now();
        let pan = if self.config.spatial_panning {
            key.panning() * self.config.pan_width
        } else {
            0.0
        };
        self.last_code = key.web_code().to_string();
        self.last_pan = pan;
        self.key_visual.pulse_click(key, now);
        self.pending_audio.push(WebAudioEvent::Key {
            code: key.web_code(),
            action: "down",
            pack_id: self.active_pack_id().to_string(),
            gain: self.config.volume.max(0.25),
            pan,
            is_repeat: false,
        });
    }

    fn render_header(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .children(|ui| {
                ui.row().gap(8).items_center().children(|ui| {
                    ui.icon(IconName::Keyboard);
                    ui.heading("Tact");
                    let badge = ui.badge(if self.config.enabled {
                        s.badge_active
                    } else {
                        s.badge_muted
                    });
                    if self.config.enabled {
                        badge.success();
                    }
                });

                let mut enabled = self.config.enabled;
                if ui.switch(&mut enabled, "").changed() {
                    self.config.enabled = enabled;
                    self.sync_dispatcher();
                }
            });
    }

    fn render_sounds_tab(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        let show_heatmap = self.config.show_heatmap;
        let now = Instant::now();
        let clicked_key =
            render_mini_keyboard(ui, &mut self.key_visual, self.config.enabled, show_heatmap);
        let total_presses = self.key_visual.total_presses();
        let wpm = self.key_visual.current_wpm(now);
        let peak_wpm = self.key_visual.peak_wpm();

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
                    self.sync_dispatcher();
                }
                ui.text(format_args!("{:.0}%", self.volume_pct))
                    .text_sm()
                    .muted()
                    .tabular_nums(true)
                    .w(36);
            });
        if toggle_mute {
            self.config.enabled = !self.config.enabled;
            self.sync_dispatcher();
        }

        let s = self.strings();
        let theme = ui.theme();
        let mut pending_action: Option<(String, RowAction)> = None;

        ui.scroll().w_fill().h_fill().children(|ui| {
            ui.column().w_fill().gap(5).children(|ui| {
                ui.text(s.group_bundled).text_sm().muted();
                for pack in BUNDLED_PACKS {
                    let is_selected = self.active_pack_id() == pack.id;
                    if let Some(act) = render_profile_row(
                        ui,
                        &theme,
                        pack.name,
                        s.bundled_feel(pack.id),
                        is_selected,
                        false,
                        s.tip_preview,
                        s.tip_remove,
                    ) {
                        pending_action = Some((pack.id.to_string(), act));
                    }
                }
            });
        });

        if let Some((pack_id, act)) = pending_action {
            self.config.active_sound = SoundSelection::Bundled(pack_id.clone());
            self.sync_dispatcher();
            match act {
                RowAction::Select => {
                    if self.config.enabled {
                        self.audition_key(PhysicalKey::KeyK);
                    }
                }
                RowAction::Preview => {
                    self.pending_audio.push(WebAudioEvent::Cadence {
                        pack_id,
                        volume: self.config.volume.max(0.25),
                        spatial_panning: self.config.spatial_panning,
                    });
                }
                RowAction::Remove => {}
            }
        }
    }

    fn render_library_tab(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        let border = ui.theme().border;
        let desktop_only_notice = if s.is_zh {
            "本地 .zip / 文件夹导入可在 Tact macOS 桌面版中使用"
        } else {
            "Local .zip & folder import runs in the Tact macOS app"
        };
        let mut set_notice = false;

        ui.scroll().w_fill().h_fill().children(|ui| {
            ui.column().w_fill().gap(8).children(|ui| {
                ui.column()
                    .w_fill()
                    .p(10)
                    .gap(8)
                    .bg_muted()
                    .rounded_md()
                    .border(1, border)
                    .children(|ui| {
                        ui.row()
                            .w_fill()
                            .items_center()
                            .justify_between()
                            .children(|ui| {
                                ui.text(s.library_import_title).text_sm();
                                if ui
                                    .button(s.btn_scan_downloads)
                                    .ghost()
                                    .small()
                                    .icon(IconName::Refresh)
                                    .clicked()
                                {
                                    set_notice = true;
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
                                set_notice = true;
                            }
                            if ui
                                .button(s.btn_import_zip)
                                .outline()
                                .small()
                                .w(Sizing::FILL)
                                .icon(IconName::FileArchive)
                                .clicked()
                            {
                                set_notice = true;
                            }
                        });
                    });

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
                                    self.pending_open_url = Some(MECHVIBES_HUB_URL.to_string());
                                }
                            });

                        for item in COMMUNITY_PICKS {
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
                                    if ui
                                        .button(s.btn_get)
                                        .outline()
                                        .small()
                                        .icon(IconName::ExternalLink)
                                        .clicked()
                                    {
                                        self.pending_open_url = Some(MECHVIBES_HUB_URL.to_string());
                                    }
                                });
                        }
                    });
            });
        });

        if set_notice {
            self.status_notice = Some(desktop_only_notice.to_string());
        }
    }

    fn render_settings_tab(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        let mut theme_pref = self.config.theme;
        let mut theme_changed = false;
        let mut lang_pref = self.config.language;
        let mut lang_changed = false;
        let mut reset_stats_clicked = false;
        let total_presses = self.key_visual.total_presses();

        let lang_options = [
            (Language::System, s.lang_auto),
            (Language::ZhCn, s.lang_zh),
            (Language::En, s.lang_en),
        ];

        ui.scroll().w_fill().h_fill().children(|ui| {
            ui.column().w_fill().gap(8).children(|ui| {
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
                                ui.text(s.login_app_only).text_sm().muted();
                            });
                    });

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
                                    self.sync_dispatcher();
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
                                    self.sync_dispatcher();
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
                                self.sync_dispatcher();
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
                                    self.sync_dispatcher();
                                }
                            });
                    });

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
                                }
                            });

                        ui.text(format_args!("{}: {total_presses}", s.stat_keys))
                            .text_sm()
                            .muted()
                            .tabular_nums(true);
                    });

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

        if reset_stats_clicked {
            self.key_visual.reset_stats();
        }
        if theme_changed {
            self.config.theme = theme_pref;
            self.theme_applied = None;
        }
        if lang_changed {
            self.config.language = lang_pref;
        }
    }
}

impl App for TactWebApp {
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

        ui.column()
            .size(Sizing::FILL, Sizing::FILL)
            .bg_surface()
            .p(12)
            .gap(10)
            .children(|ui| {
                self.render_header(ui);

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

                if let Some(msg) = &self.status_notice {
                    ui.text(msg).text_sm().muted();
                }

                ui.separator();
                ui.row()
                    .w_fill()
                    .items_center()
                    .justify_between()
                    .children(|ui| {
                        ui.text("v0.1.0").text_sm().muted();
                        ui.text("WebAssembly · cpui").text_sm().muted();
                    });
            });
    }
}

#[cfg(test)]
mod tests {
    use cpui::{Context, Offscreen, Theme};

    use super::*;

    #[test]
    fn web_app_renders_offscreen_and_emits_audio() {
        let mut target = Offscreen::new(WEB_PANEL_WIDTH, WEB_PANEL_HEIGHT, 1.0).unwrap();
        let mut ctx = Context::new(Theme::dark());
        let mut app = TactWebApp::new(true, true);

        let out = ctx.frame(&mut target, &mut app);
        assert!(out.drawn);
        assert!(!target.snapshot().pixels.is_empty());

        app.handle_key_down(PhysicalKey::KeyK, false);
        app.handle_key_up(PhysicalKey::KeyK);
        let events = app.drain_audio_events();
        assert_eq!(events.len(), 2);

        let snap = app.state_snapshot();
        assert_eq!(snap.keystroke_count, 1);
        assert_eq!(snap.last_code, "KeyK");
    }
}
