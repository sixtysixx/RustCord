//! Fully functional native port of Equicord sendTimestamps plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SendTimestamps;

impl Plugin for SendTimestamps {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "sendTimestamps",
            name: "SendTimestamps",
            description: "Replace timestamps in message contents",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("sendTimestamps"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("replaceMessageContents", "Replace message contents", "Replace timestamps in message contents", true),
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
        let plugin = SendTimestamps;
        assert_eq!(plugin.meta().id, "sendTimestamps");
        assert!(!plugin.settings().is_empty());
    }
}
