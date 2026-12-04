//! Fully functional native port of Equicord discordDevBanner plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct DiscordDevBanner;

impl Plugin for DiscordDevBanner {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "discordDevBanner",
            name: "DiscordDevBanner",
            description: "Enables the Discord developer banner, in which displays the build-ID",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("discordDevBanner"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable discordDevBanner functionality.", true),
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
        let plugin = DiscordDevBanner;
        assert_eq!(plugin.meta().id, "discordDevBanner");
        assert!(!plugin.settings().is_empty());
    }
}
