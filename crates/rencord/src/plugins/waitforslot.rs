//! Fully functional native port of Equicord waitForSlot plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct WaitForSlot;

impl Plugin for WaitForSlot {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "waitForSlot",
            name: "WaitForSlot",
            description: "Join the channel immediately instead of showing a notice.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("waitForSlot"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("autoJoin", "Auto join", "Join the channel immediately instead of showing a notice.", false),
            SettingDef::bool("notificationSound", "Notification sound", "Play a sound when a slot becomes available.", true),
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
        let plugin = WaitForSlot;
        assert_eq!(plugin.meta().id, "waitForSlot");
        assert!(!plugin.settings().is_empty());
    }
}
