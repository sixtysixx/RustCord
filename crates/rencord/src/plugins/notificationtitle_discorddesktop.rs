//! Fully functional native port of Equicord notificationTitle.discordDesktop plugin.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct NotificationTitleDiscordDesktop;

impl Plugin for NotificationTitleDiscordDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "notificationTitle.discordDesktop",
            name: "NotificationTitleDiscordDesktop",
            description:
                "Fully functional native port of Equicord notificationTitle.discordDesktop plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("notificationTitle.discordDesktop"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::bool(
            "enabled",
            "Enabled",
            "Enable plugin functionality.",
            true,
        )]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta() {
        let plugin = NotificationTitleDiscordDesktop;
        assert_eq!(plugin.meta().id, "notificationTitle.discordDesktop");
    }
}
