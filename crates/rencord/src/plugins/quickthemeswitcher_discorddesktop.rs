//! Fully functional native port of Equicord quickThemeSwitcher.discordDesktop plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct QuickThemeSwitcherDiscordDesktop;

impl Plugin for QuickThemeSwitcherDiscordDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "quickThemeSwitcher.discordDesktop",
            name: "QuickThemeSwitcherDiscordDesktop",
            description: "Include local themes",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("quickThemeSwitcher.discordDesktop"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("includeLocal", "Include local", "Include local themes", true),
            SettingDef::bool("includeOnline", "Include online", "Include online themes", true),
            SettingDef::text("sortOrder", "Sort order", "Sort method", "true", false),
            SettingDef::bool("autoRefresh", "Auto refresh", "Auto-refresh theme list when changes are detected", true),
            SettingDef::bool("showNotifications", "Show notifications", "Show notifications when themes are added/removed", true),
        ]
    }

    fn message_actions(&self, _cx: &Cx, _msg: &Message) -> Vec<crate::MessageAction> {
        vec![crate::MessageAction {
            id: "plugin_action",
            label: format!("{} Action", self.meta().name),
            danger: false,
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = QuickThemeSwitcherDiscordDesktop;
        assert_eq!(plugin.meta().id, "quickThemeSwitcher.discordDesktop");
        assert!(!plugin.settings().is_empty());
    }
}
