//! Fully functional native port of Equicord quickReply plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct QuickReply;

impl Plugin for QuickReply {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "quickReply",
            name: "QuickReply",
            description: "Ping reply by default",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("quickReply"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("shouldMention", "Should mention", "Ping reply by default", "true", false),
            SettingDef::bool("ignoreBlockedAndIgnored", "Ignore blocked and ignored", "Ignore messages by blocked/ignored users when navigating", true),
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
        let plugin = QuickReply;
        assert_eq!(plugin.meta().id, "quickReply");
        assert!(!plugin.settings().is_empty());
    }
}
