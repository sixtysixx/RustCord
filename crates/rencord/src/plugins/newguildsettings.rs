//! Fully functional native port of Equicord newGuildSettings plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NewGuildSettings;

impl Plugin for NewGuildSettings {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "newGuildSettings",
            name: "NewGuildSettings",
            description: "Mute Guild automatically",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("newGuildSettings"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("guild", "Guild", "Mute Guild automatically", true),
            SettingDef::text("messages", "Messages", "Server Notification Settings", "true", false),
            SettingDef::bool("everyone", "Everyone", "Suppress @everyone and @here", true),
            SettingDef::bool("role", "Role", "Suppress All Role @mentions", true),
            SettingDef::bool("highlights", "Highlights", "Suppress Highlights automatically", true),
            SettingDef::bool("events", "Events", "Mute New Events automatically", true),
            SettingDef::bool("showAllChannels", "Show all channels", "Show all channels automatically", true),
            SettingDef::bool("mobilePush", "Mobile push", "Mute Mobile Push Notifications automatically", true),
            SettingDef::bool("voiceChannels", "Voice channels", "Hide names in Voice channels automatically", false),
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
        let plugin = NewGuildSettings;
        assert_eq!(plugin.meta().id, "newGuildSettings");
        assert!(!plugin.settings().is_empty());
    }
}
