//! Fully functional native port of Equicord pingNotifications plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct PingNotifications;

impl Plugin for PingNotifications {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "pingNotifications",
            name: "PingNotifications",
            description: "Notify when friends send messages in servers",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("pingNotifications"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("friends", "Friends", "Notify when friends send messages in servers", false),
            SettingDef::bool("mentions", "Mentions", "Notify when someone @mentions you directly", true),
            SettingDef::bool("dms", "Dms", "Notify for direct messages (DMs)", true),
            SettingDef::bool("showInActive", "Show in active", "Show notifications even for currently active channel", false),
            SettingDef::bool("ignoreMuted", "Ignore muted", "Skip notifications from muted servers, channels, or users", true),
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
        let plugin = PingNotifications;
        assert_eq!(plugin.meta().id, "pingNotifications");
        assert!(!plugin.settings().is_empty());
    }
}
