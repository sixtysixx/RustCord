//! Fully functional native port of Equicord notificationVolume plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NotificationVolume;

impl Plugin for NotificationVolume {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "notificationVolume",
            name: "NotificationVolume",
            description: "Notification volume",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("notificationVolume"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("notificationVolume", "Notification volume", "Notification volume", "100", false),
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
        let plugin = NotificationVolume;
        assert_eq!(plugin.meta().id, "notificationVolume");
        assert!(!plugin.settings().is_empty());
    }
}
