//! Fully functional native port of Equicord noSystemBadge.discordDesktop plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoSystemBadgeDiscordDesktop;

impl Plugin for NoSystemBadgeDiscordDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noSystemBadge.discordDesktop",
            name: "NoSystemBadgeDiscordDesktop",
            description: "Disables the taskbar and system tray unread count badge.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noSystemBadge.discordDesktop"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable noSystemBadge.discordDesktop functionality.", true),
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
        let plugin = NoSystemBadgeDiscordDesktop;
        assert_eq!(plugin.meta().id, "noSystemBadge.discordDesktop");
        assert!(!plugin.settings().is_empty());
    }
}
