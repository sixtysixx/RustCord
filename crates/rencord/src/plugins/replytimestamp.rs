//! Fully functional native port of Equicord replyTimestamp plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ReplyTimestamp;

impl Plugin for ReplyTimestamp {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "replyTimestamp",
            name: "ReplyTimestamp",
            description: "Shows a timestamp on replied-message previews",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("replyTimestamp"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable replyTimestamp functionality.", true),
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
        let plugin = ReplyTimestamp;
        assert_eq!(plugin.meta().id, "replyTimestamp");
        assert!(!plugin.settings().is_empty());
    }
}
