//! Bilingual English / Simplified Chinese localization for Tact UI and tray menu.

use tact_core::{Language, TrayMenuLabels};

/// Resolved active UI language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiLang {
    /// English.
    En,
    /// Simplified Chinese.
    Zh,
}

/// Resolves the effective UI language from user preference and OS locale hint.
#[must_use]
pub const fn resolve_language(pref: Language, system_zh: bool) -> UiLang {
    match pref {
        Language::System => {
            if system_zh {
                UiLang::Zh
            } else {
                UiLang::En
            }
        }
        Language::En => UiLang::En,
        Language::ZhCn => UiLang::Zh,
    }
}

/// All localized UI strings for a single [`UiLang`].
pub struct Strings {
    /// Tab: Sounds.
    pub tab_sounds: &'static str,
    /// Tab: Library.
    pub tab_library: &'static str,
    /// Tab: Settings.
    pub tab_settings: &'static str,
    /// Status badge when Accessibility / Input Monitoring is missing.
    pub badge_needs_access: &'static str,
    /// Status badge when macOS Secure Input is active.
    pub badge_secure_input: &'static str,
    /// Status badge when Tact is active and unmuted.
    pub badge_active: &'static str,
    /// Status badge when Tact is muted.
    pub badge_muted: &'static str,
    /// Permission banner title.
    pub perm_title: &'static str,
    /// Permission banner body.
    pub perm_body: &'static str,
    /// Button to prompt/open Input Monitoring settings.
    pub btn_input_monitoring: &'static str,
    /// Button to prompt/open Accessibility settings.
    pub btn_accessibility: &'static str,
    /// Button to reveal running app bundle/executable in Finder.
    pub btn_reveal_app: &'static str,
    /// Button to re-check OS permissions.
    pub btn_recheck: &'static str,
    /// Keyboard telemetry: keystrokes label.
    pub stat_keys: &'static str,
    /// Keyboard telemetry: live WPM label.
    pub stat_wpm: &'static str,
    /// Keyboard telemetry: peak WPM label.
    pub stat_peak: &'static str,
    /// Tooltip for mute/unmute speaker toggle.
    pub tip_mute_toggle: &'static str,
    /// Sound profile group heading: built-in packs.
    pub group_bundled: &'static str,
    /// Sound profile group heading: user imported packs.
    pub group_custom: &'static str,
    /// Fallback subtitle for custom packs without an author field.
    pub custom_pack_fallback: &'static str,
    /// Tooltip for row preview button.
    pub tip_preview: &'static str,
    /// Tooltip for row remove button.
    pub tip_remove: &'static str,
    /// Tooltip for pop-out button.
    pub tip_popout: &'static str,
    /// Delete confirmation dialog body.
    pub remove_dialog_desc: &'static str,
    /// Dialog cancel button.
    pub btn_cancel: &'static str,
    /// Dialog delete confirmation button.
    pub btn_delete: &'static str,
    /// Library tab import card title.
    pub library_import_title: &'static str,
    /// Drop-zone overlay hint during active drag hover.
    pub drop_hint: &'static str,
    /// Import folder button.
    pub btn_import_folder: &'static str,
    /// Import `.zip` button.
    pub btn_import_zip: &'static str,
    /// Folder picker dialog title.
    pub dialog_folder_title: &'static str,
    /// Zip picker dialog title.
    pub dialog_zip_title: &'static str,
    /// Scan `~/Downloads` button.
    pub btn_scan_downloads: &'static str,
    /// Notice when no packs were detected in `~/Downloads`.
    pub no_downloads_found: &'static str,
    /// Sound Hub card title.
    pub hub_title: &'static str,
    /// Browse all button in Sound Hub card.
    pub btn_browse_all: &'static str,
    /// Badge shown when a community pick is already installed.
    pub badge_installed: &'static str,
    /// Button to open official Mechvibes page for a pack.
    pub btn_get: &'static str,
    /// Ready-in-downloads card heading.
    pub ready_in_downloads: &'static str,
    /// Archive subtitle when author is absent.
    pub archive_sub: &'static str,
    /// Folder subtitle when author is absent.
    pub folder_sub: &'static str,
    /// One-click import button label.
    pub btn_import: &'static str,
    /// Settings section: General.
    pub section_general: &'static str,
    /// Settings section: Audio & Feel.
    pub section_audio: &'static str,
    /// Spatial stereo panning switch label.
    pub spatial_panning: &'static str,
    /// Stereo width slider label.
    pub stereo_width: &'static str,
    /// Key-up release volume slider label.
    pub release_volume: &'static str,
    /// Value shown when Key-Up Volume is 0%.
    pub release_off: &'static str,
    /// Rapid burst softening switch label.
    pub dynamic_softening: &'static str,
    /// Settings section: Keyboard & Stats.
    pub section_visuals: &'static str,
    /// Key heatmap switch label.
    pub key_heatmap: &'static str,
    /// Button to reset session stats and heatmap.
    pub btn_reset_stats: &'static str,
    /// Appearance selector label.
    pub appearance_label: &'static str,
    /// Appearance option: Follow system.
    pub theme_system: &'static str,
    /// Appearance option: Light.
    pub theme_light: &'static str,
    /// Appearance option: Dark.
    pub theme_dark: &'static str,
    /// Language switcher label.
    pub language_label: &'static str,
    /// Option to follow OS language.
    pub lang_auto: &'static str,
    /// Option for Simplified Chinese.
    pub lang_zh: &'static str,
    /// Option for English.
    pub lang_en: &'static str,
    /// Launch at login switch label.
    pub launch_at_login: &'static str,
    /// Note shown when Launch at Login is unavailable outside `.app`.
    pub login_app_only: &'static str,
    /// Notice asking the user to approve Tact under Login Items.
    pub login_approve_notice: &'static str,
    /// Settings section: About.
    pub section_about: &'static str,
    /// Audio attribution note in About card.
    pub about_credits: &'static str,
    /// Quit button label.
    pub btn_quit: &'static str,
    /// Tray menu: Open Control Panel.
    pub tray_open_panel: &'static str,
    /// Tray menu: Toggle Mute.
    pub tray_toggle_mute: &'static str,
    /// Tray menu: Quit Tact.
    pub tray_quit: &'static str,
    /// Whether this string table is Chinese (`true`) or English (`false`).
    pub is_zh: bool,
}

impl Strings {
    /// Returns the string table for `lang`.
    #[must_use]
    pub const fn for_lang(lang: UiLang) -> &'static Self {
        match lang {
            UiLang::En => &EN,
            UiLang::Zh => &ZH,
        }
    }

    /// Concise tactile feel tag for a built-in pack.
    #[must_use]
    pub fn bundled_feel(&self, pack_id: &str) -> &'static str {
        match pack_id {
            "eg-oreo" => {
                if self.is_zh {
                    "清脆段落"
                } else {
                    "Crisp tactile"
                }
            }
            "eg-crystal-purple" => {
                if self.is_zh {
                    "柔润段落"
                } else {
                    "Smooth tactile"
                }
            }
            "topre-purple-hybrid-pbt" => {
                if self.is_zh {
                    "静电容闷响"
                } else {
                    "Deep capacitive"
                }
            }
            "cherrymx-brown-pbt" => {
                if self.is_zh {
                    "经典茶轴"
                } else {
                    "Classic tactile"
                }
            }
            "cherrymx-blue-pbt" => {
                if self.is_zh {
                    "清脆青轴"
                } else {
                    "Crisp clicky"
                }
            }
            _ => {
                if self.is_zh {
                    "机械轴"
                } else {
                    "Mechanical"
                }
            }
        }
    }

    /// Title for the delete confirmation modal dialog.
    #[must_use]
    pub fn remove_dialog_title(&self, name: &str) -> String {
        if self.is_zh {
            format!("删除「{name}」？")
        } else {
            format!("Remove \"{name}\"?")
        }
    }

    /// Formats a custom/community pack author subtitle.
    #[must_use]
    pub fn author_subtitle(&self, author: Option<&str>, fallback: &str) -> String {
        match author {
            Some(a) if self.is_zh => format!("作者：{a}"),
            Some(a) => format!("by {a}"),
            None => fallback.to_string(),
        }
    }

    /// Formats notice after importing a pack.
    #[must_use]
    pub fn imported_notice(&self, id: &str) -> String {
        if self.is_zh {
            format!("已导入「{id}」")
        } else {
            format!("Imported \"{id}\"")
        }
    }

    /// Formats notice after removing a custom pack.
    #[must_use]
    pub fn removed_notice(&self, id: &str) -> String {
        if self.is_zh {
            format!("已删除「{id}」")
        } else {
            format!("Removed \"{id}\"")
        }
    }

    /// Formats notice showing how many Mechvibes packs were detected in `~/Downloads`.
    #[must_use]
    pub fn found_downloads_notice(&self, count: usize) -> String {
        if self.is_zh {
            format!("发现 {count} 个可导入音效包")
        } else {
            format!("Found {count} pack(s) ready to import")
        }
    }

    /// Builds localized macOS tray right-click menu labels.
    #[must_use]
    pub fn tray_labels(&self) -> TrayMenuLabels {
        TrayMenuLabels {
            open_panel: self.tray_open_panel.to_string(),
            toggle_mute: self.tray_toggle_mute.to_string(),
            quit: self.tray_quit.to_string(),
        }
    }
}

/// English string table.
pub const EN: Strings = Strings {
    tab_sounds: "Sounds",
    tab_library: "Library",
    tab_settings: "Settings",
    badge_needs_access: "Needs Access",
    badge_secure_input: "Secure Input",
    badge_active: "Active",
    badge_muted: "Muted",
    perm_title: "Input Monitoring required",
    perm_body: "Grant Input Monitoring or Accessibility access to hear global keystrokes.",
    btn_input_monitoring: "Input Monitoring",
    btn_accessibility: "Accessibility",
    btn_reveal_app: "Reveal App",
    btn_recheck: "Re-check",
    stat_keys: "Keys",
    stat_wpm: "WPM",
    stat_peak: "Peak",
    tip_mute_toggle: "Toggle mute",
    group_bundled: "Built-in",
    group_custom: "Imported",
    custom_pack_fallback: "Mechvibes pack",
    tip_preview: "Preview sound",
    tip_remove: "Remove pack",
    tip_popout: "Open control panel",
    remove_dialog_desc: "This deletes the imported sound pack from Tact. You can import it again anytime.",
    btn_cancel: "Cancel",
    btn_delete: "Remove",
    library_import_title: "Import Local Pack",
    drop_hint: "Release to import Mechvibes pack",
    btn_import_folder: "Import Folder",
    btn_import_zip: "Import .zip",
    dialog_folder_title: "Select Mechvibes Pack Folder",
    dialog_zip_title: "Select Mechvibes .zip Archive",
    btn_scan_downloads: "Scan Downloads",
    no_downloads_found: "No Mechvibes packs found in ~/Downloads",
    hub_title: "Mechvibes Community",
    btn_browse_all: "Browse All",
    badge_installed: "Installed",
    btn_get: "Get",
    ready_in_downloads: "Ready in ~/Downloads",
    archive_sub: ".zip archive",
    folder_sub: "Pack folder",
    btn_import: "Import",
    section_general: "General",
    section_audio: "Audio & Feel",
    spatial_panning: "Spatial Panning",
    stereo_width: "Stereo Width",
    release_volume: "Key-Up Volume",
    release_off: "Off",
    dynamic_softening: "Soften Fast Bursts",
    section_visuals: "Keyboard & Stats",
    key_heatmap: "Key Heatmap",
    btn_reset_stats: "Reset",
    appearance_label: "Appearance",
    theme_system: "System",
    theme_light: "Light",
    theme_dark: "Dark",
    language_label: "Language",
    lang_auto: "System",
    lang_zh: "简体中文",
    lang_en: "English",
    launch_at_login: "Launch at Login",
    login_app_only: "Tact.app only",
    login_approve_notice: "Approve Tact in System Settings -> Login Items",
    section_about: "About",
    about_credits: "Built-in sounds: Mechvibes (CC BY 4.0)",
    btn_quit: "Quit",
    tray_open_panel: "Open Control Panel",
    tray_toggle_mute: "Toggle Mute",
    tray_quit: "Quit Tact",
    is_zh: false,
};

/// Simplified Chinese string table.
pub const ZH: Strings = Strings {
    tab_sounds: "音色",
    tab_library: "音效库",
    tab_settings: "设置",
    badge_needs_access: "需要权限",
    badge_secure_input: "安全输入",
    badge_active: "运行中",
    badge_muted: "已静音",
    perm_title: "需要输入监控权限",
    perm_body: "请授予「输入监控」或「辅助功能」权限以监听全局按键。",
    btn_input_monitoring: "输入监控",
    btn_accessibility: "辅助功能",
    btn_reveal_app: "在访达中显示",
    btn_recheck: "重新检测",
    stat_keys: "击键",
    stat_wpm: "速度",
    stat_peak: "峰值",
    tip_mute_toggle: "点击静音 / 恢复",
    group_bundled: "内置音色",
    group_custom: "已导入",
    custom_pack_fallback: "Mechvibes 音效包",
    tip_preview: "试听节奏",
    tip_remove: "移除音效包",
    tip_popout: "打开独立窗口",
    remove_dialog_desc: "将从本地移除该音效包，之后可随时重新导入。",
    btn_cancel: "取消",
    btn_delete: "删除",
    library_import_title: "导入本地音效包",
    drop_hint: "松开即可导入 Mechvibes 音效包",
    btn_import_folder: "导入文件夹",
    btn_import_zip: "导入 .zip",
    dialog_folder_title: "选择 Mechvibes 音效包文件夹",
    dialog_zip_title: "选择 Mechvibes .zip 压缩包",
    btn_scan_downloads: "扫描下载",
    no_downloads_found: "在 ~/Downloads 中未发现 Mechvibes 音效包",
    hub_title: "Mechvibes 社区",
    btn_browse_all: "浏览全部",
    badge_installed: "已安装",
    btn_get: "获取",
    ready_in_downloads: "下载目录待导入",
    archive_sub: ".zip 压缩包",
    folder_sub: "音效包文件夹",
    btn_import: "导入",
    section_general: "通用",
    section_audio: "听感与声场",
    spatial_panning: "空间左右声像",
    stereo_width: "声场宽度",
    release_volume: "回弹音量",
    release_off: "关闭",
    dynamic_softening: "高速连打柔化",
    section_visuals: "键盘与统计",
    key_heatmap: "按键热力图",
    btn_reset_stats: "清零",
    appearance_label: "界面外观",
    theme_system: "自动",
    theme_light: "浅色",
    theme_dark: "深色",
    language_label: "界面语言",
    lang_auto: "跟随系统",
    lang_zh: "简体中文",
    lang_en: "English",
    launch_at_login: "开机自启动",
    login_app_only: "仅 Tact.app 可用",
    login_approve_notice: "请在系统设置 -> 登录项中批准 Tact",
    section_about: "关于",
    about_credits: "内置音色：Mechvibes (CC BY 4.0)",
    btn_quit: "退出",
    tray_open_panel: "打开控制面板",
    tray_toggle_mute: "切换静音",
    tray_quit: "退出 Tact",
    is_zh: true,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_resolution_respects_preference_and_system_fallback() {
        assert_eq!(resolve_language(Language::System, true), UiLang::Zh);
        assert_eq!(resolve_language(Language::System, false), UiLang::En);
        assert_eq!(resolve_language(Language::ZhCn, false), UiLang::Zh);
        assert_eq!(resolve_language(Language::En, true), UiLang::En);
    }
}
