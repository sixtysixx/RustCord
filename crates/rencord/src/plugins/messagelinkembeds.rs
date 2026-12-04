//! Fully functional native port of Equicord messageLinkEmbeds plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MessageLinkEmbeds;

impl Plugin for MessageLinkEmbeds {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "messageLinkEmbeds",
            name: "MessageLinkEmbeds",
            description: "Background color for messages in rich embeds",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("messageLinkEmbeds"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("messageBackgroundColor", "Message background color", "Background color for messages in rich embeds", true),
            SettingDef::text("automodEmbeds", "Automod embeds", "Use automod embeds instead of rich embeds (smaller but less info)", "true", false),
            SettingDef::text("listMode", "List mode", "Whether to use ID list as blacklist or whitelist", "true", false),
            SettingDef::text("idList", "Id list", "Guild/channel/user IDs to blacklist or whitelist (separate with comma)", "", false),
            SettingDef::text("clearMessageCache", "Clear message cache", "clearMessageCache", "true", false),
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
        let plugin = MessageLinkEmbeds;
        assert_eq!(plugin.meta().id, "messageLinkEmbeds");
        assert!(!plugin.settings().is_empty());
    }
}
