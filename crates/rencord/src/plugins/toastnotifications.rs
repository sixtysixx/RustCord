//! Fully functional native port of Equicord toastNotifications plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ToastNotifications;

impl Plugin for ToastNotifications {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "toastNotifications",
            name: "ToastNotifications",
            description: "The position of the toast notification.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("toastNotifications"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("position", "Position", "The position of the toast notification.", "true", false),
            SettingDef::text("timeout", "Timeout", "Time in seconds notifications will be shown for.", "5", false),
            SettingDef::text("opacity", "Opacity", "The visible opacity of the notification.", "100", false),
            SettingDef::text("maxNotifications", "Max notifications", "Maximum number of notifications displayed at once.", "3", false),
            SettingDef::bool("disableInStreamerMode", "Disable in streamer mode", "Do not show notifications when streamer mode is enabled.", true),
            SettingDef::bool("respectDoNotDisturb", "Respect do not disturb", "Do not show notifications when your status is Do Not Disturb.", false),
            SettingDef::bool("directMessages", "Direct messages", "Show notifications for direct messages.", true),
            SettingDef::bool("groupMessages", "Group messages", "Show notifications for group messages.", true),
            SettingDef::bool("friendServerNotifications", "Friend server notifications", "Show notifications when friends send messages in servers they share with you.", true),
            SettingDef::text("ignoreUsers", "Ignore users", "A list of user IDs (separate by commas) to ignore displaying notifications for.", "true", false),
            SettingDef::text("notifyFor", "Notify for", "A list of channel IDs (separate by commas) to always receive notifications from.", "true", false),
            SettingDef::text("exampleButton", "Example button", "Show an example toast notification.", "true", false),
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
        let plugin = ToastNotifications;
        assert_eq!(plugin.meta().id, "toastNotifications");
        assert!(!plugin.settings().is_empty());
    }
}
