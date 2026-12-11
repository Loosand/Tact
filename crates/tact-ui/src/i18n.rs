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
    /// Volume section label.
    pub volume_label: &'static str,
    /// Sound profile list heading.
    pub sound_profiles_label: &'static str,
    /// Subtitle shown for built-in CC BY 4.0 real recordings.
    pub bundled_pack_subtitle: &'static str,
    /// Fallback subtitle for custom packs without an author field.
    pub custom_pack_fallback: &'static str,
    /// Spatial stereo panning switch label.
    pub spatial_panning: &'static str,
    /// Launch at login switch label.
    pub launch_at_login: &'static str,
    /// Note shown when Launch at Login is unavailable outside `.app`.
    pub login_app_only: &'static str,
    /// Notice asking the user to approve Tact under Login Items.
    pub login_approve_notice: &'static str,
    /// Language switcher label.
    pub language_label: &'static str,
    /// Option to follow OS language.
    pub lang_auto: &'static str,
    /// Option for Simplified Chinese.
    pub lang_zh: &'static str,
    /// Option for English.
    pub lang_en: &'static str,
    /// Drop-zone overlay hint.
    pub drop_hint: &'static str,
    /// Import folder button.
    pub btn_import_folder: &'static str,
    /// Import `.zip` button.
    pub btn_import_zip: &'static str,
    /// Folder picker dialog title.
    pub dialog_folder_title: &'static str,
    /// Zip picker dialog title.
    pub dialog_zip_title: &'static str,
    /// Sound Hub toggle button.
    pub btn_sound_hub: &'static str,
    /// Scan `~/Downloads` button.
    pub btn_scan_downloads: &'static str,
    /// Notice when no Mechvibes pack was found in `~/Downloads`.
    pub no_downloads_found: &'static str,
    /// Sound Hub card title.
    pub hub_title: &'static str,
    /// Browse all button in Sound Hub card.
    pub btn_browse_all: &'static str,
    /// Sound Hub card description.
    pub hub_desc: &'static str,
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
    /// Footer privacy & CC BY 4.0 attribution line.
    pub footer_note: &'static str,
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
            format!("已移除「{id}」")
        } else {
            format!("Removed \"{id}\"")
        }
    }

    /// Formats notice showing how many Mechvibes packs were detected in `~/Downloads`.
    #[must_use]
    pub fn found_downloads_notice(&self, count: usize) -> String {
        if self.is_zh {
            format!("在 ~/Downloads 发现 {count} 个可导入音效包")
        } else {
            format!("Found {count} pack(s) ready in ~/Downloads")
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
    badge_needs_access: "Needs Access",
    badge_secure_input: "Secure Input",
    badge_active: "Active",
    badge_muted: "Muted",
    perm_title: "Input Monitoring required",
    perm_body: "Grant Input Monitoring (or Accessibility) so Tact can hear global keystrokes. Tact only reads physical keycodes, never typed text or passwords.",
    btn_input_monitoring: "Input Monitoring",
    btn_accessibility: "Accessibility",
    btn_reveal_app: "Reveal App",
    btn_recheck: "Re-check",
    volume_label: "Volume",
    sound_profiles_label: "Sound Profile",
    bundled_pack_subtitle: "Real recording · CC BY 4.0",
    custom_pack_fallback: "Mechvibes pack",
    spatial_panning: "Spatial Panning",
    launch_at_login: "Launch at Login",
    login_app_only: "Tact.app only",
    login_approve_notice: "Approve Tact in System Settings -> Login Items",
    language_label: "Language",
    lang_auto: "Auto",
    lang_zh: "中文",
    lang_en: "EN",
    drop_hint: "Drop Mechvibes folder or .zip to import",
    btn_import_folder: "Import Folder",
    btn_import_zip: "Import .zip",
    dialog_folder_title: "Select Mechvibes Pack Folder",
    dialog_zip_title: "Select Mechvibes .zip Archive",
    btn_sound_hub: "Sound Hub",
    btn_scan_downloads: "Scan Downloads",
    no_downloads_found: "No Mechvibes packs found in ~/Downloads",
    hub_title: "Mechvibes Community Packs",
    btn_browse_all: "Browse All",
    hub_desc: "Opens official Mechvibes Hub in browser. Download a .zip, then click Scan Downloads or drop it here.",
    badge_installed: "Installed",
    btn_get: "Get",
    ready_in_downloads: "Ready in ~/Downloads",
    archive_sub: ".zip archive",
    folder_sub: "Pack folder",
    btn_import: "Import",
    footer_note: "Local only · Sounds: Mechvibes (CC BY 4.0)",
    btn_quit: "Quit",
    tray_open_panel: "Open Control Panel",
    tray_toggle_mute: "Toggle Mute",
    tray_quit: "Quit Tact",
    is_zh: false,
};

/// Simplified Chinese string table.
pub const ZH: Strings = Strings {
    badge_needs_access: "需要权限",
    badge_secure_input: "安全输入",
    badge_active: "运行中",
    badge_muted: "已静音",
    perm_title: "需要输入监控权限",
    perm_body: "请授予「输入监控」（或「辅助功能」）权限以便全局监听击键。Tact 仅读取物理键码，绝不读取或记录任何输入字符与密码。",
    btn_input_monitoring: "输入监控",
    btn_accessibility: "辅助功能",
    btn_reveal_app: "在访达中显示",
    btn_recheck: "重新检测",
    volume_label: "主音量",
    sound_profiles_label: "轴体音色",
    bundled_pack_subtitle: "开源实录 · CC BY 4.0",
    custom_pack_fallback: "Mechvibes 音效包",
    spatial_panning: "空间左右声像",
    launch_at_login: "开机自启动",
    login_app_only: "仅 Tact.app 可用",
    login_approve_notice: "请在系统设置 -> 登录项中批准 Tact",
    language_label: "界面语言",
    lang_auto: "自动",
    lang_zh: "中文",
    lang_en: "EN",
    drop_hint: "松开即可导入 Mechvibes 文件夹或 .zip",
    btn_import_folder: "导入文件夹",
    btn_import_zip: "导入 .zip",
    dialog_folder_title: "选择 Mechvibes 音效包文件夹",
    dialog_zip_title: "选择 Mechvibes .zip 压缩包",
    btn_sound_hub: "音效社区",
    btn_scan_downloads: "扫描下载目录",
    no_downloads_found: "在 ~/Downloads 中未发现 Mechvibes 音效包",
    hub_title: "Mechvibes 社区推荐音效",
    btn_browse_all: "浏览全部",
    hub_desc: "将在浏览器打开 Mechvibes 官方社区页。下载 .zip 后点「扫描下载目录」或直接拖入窗口即可。",
    badge_installed: "已安装",
    btn_get: "获取",
    ready_in_downloads: "在 ~/Downloads 检测到",
    archive_sub: ".zip 压缩包",
    folder_sub: "音效包文件夹",
    btn_import: "一键导入",
    footer_note: "纯本地运行 · 内置实录: Mechvibes (CC BY 4.0)",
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
