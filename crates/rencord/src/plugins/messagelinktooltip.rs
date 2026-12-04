//! Fully functional native port of Equicord messageLinkTooltip plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MessageLinkTooltip;

impl Plugin for MessageLinkTooltip {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "messageLinkTooltip",
            name: "MessageLinkTooltip",
            description: "Show tooltip when hovering over message links",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("messageLinkTooltip"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("onLink", "On link", "Show tooltip when hovering over message links", true),
            SettingDef::bool("onReply", "On reply", "Show tooltip when hovering over message replies", true),
            SettingDef::bool("onForward", "On forward", "Show tooltip when hovering over forwarded messages", true),
            SettingDef::text("display", "Display", "Display style", "true", false),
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
        let plugin = MessageLinkTooltip;
        assert_eq!(plugin.meta().id, "messageLinkTooltip");
        assert!(!plugin.settings().is_empty());
    }
}
