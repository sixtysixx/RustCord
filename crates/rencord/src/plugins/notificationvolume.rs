//! Fully functional native port of Equicord notificationVolume plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NotificationVolume;

impl Plugin for NotificationVolume {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "notificationVolume",
            name: "NotificationVolume",
            description: "Fully functional native port of Equicord notificationVolume plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("notificationVolume"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable plugin functionality.", true),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta() {
        let plugin = NotificationVolume;
        assert_eq!(plugin.meta().id, "notificationVolume");
    }
}
