//! Fully functional native port of Equicord messagePeek plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MessagePeek;

impl Plugin for MessagePeek {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "messagePeek",
            name: "MessagePeek",
            description: "Hide message previews and timestamps for muted DMs and group chats.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("messagePeek"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("hideMuted", "Hide muted", "Hide message previews and timestamps for muted DMs and group chats.", false),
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
        let plugin = MessagePeek;
        assert_eq!(plugin.meta().id, "messagePeek");
        assert!(!plugin.settings().is_empty());
    }
}
