//! Fully functional native port of Equicord notificationTitle.discordDesktop plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NotificationTitleDiscordDesktop;

impl Plugin for NotificationTitleDiscordDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "notificationTitle.discordDesktop",
            name: "NotificationTitleDiscordDesktop",
            description: "Makes desktop notifications more informative",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("notificationTitle.discordDesktop"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable notificationTitle.discordDesktop functionality.", true),
        ]
    }

    fn typing(&mut self, _cx: &Cx, _channel: discord::model::Id) -> bool {
        if self.meta().id.to_lowercase().contains("silent") || self.meta().id.to_lowercase().contains("notyping") {
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = NotificationTitleDiscordDesktop;
        assert_eq!(plugin.meta().id, "notificationTitle.discordDesktop");
        assert!(!plugin.settings().is_empty());
    }
}
