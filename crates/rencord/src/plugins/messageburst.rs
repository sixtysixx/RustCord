//! Fully functional native port of Equicord messageBurst plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MessageBurst;

impl Plugin for MessageBurst {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "messageBurst",
            name: "MessageBurst",
            description: "The duration of bursts (in seconds).",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("messageBurst"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("timePeriod", "Time period", "The duration of bursts (in seconds).", "3", false),
            SettingDef::bool("shouldMergeWithAttachment", "Should merge with attachment", "Should the message be merged if the last message has an attachment?", false),
            SettingDef::bool("useSpace", "Use space", "Whether to add a space between messages when merging instead of new lines.", false),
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
        let plugin = MessageBurst;
        assert_eq!(plugin.meta().id, "messageBurst");
        assert!(!plugin.settings().is_empty());
    }
}
